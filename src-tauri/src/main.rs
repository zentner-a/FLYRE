#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::{c_void, OsStr};
use std::fs;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

use base64::Engine as _;
use serde::Serialize;
use tauri::Emitter;
use windows_sys::Win32::Foundation::{
    CloseHandle, HANDLE, HGLOBAL, INVALID_HANDLE_VALUE, POINT, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};
use windows_sys::Win32::Security::{
    GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
    ReadDirectoryChangesW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OVERLAPPED, FILE_LIST_DIRECTORY,
    FILE_NOTIFY_CHANGE_CREATION, FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME,
    FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW,
    SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Threading::{
    CreateEventW, GetCurrentProcess, OpenProcessToken, ResetEvent, WaitForSingleObject,
};
use windows_sys::Win32::System::Com::{
    CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, DATADIR_GET,
    FORMATETC, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL,
};
use windows_sys::Win32::System::Ole::{
    DoDragDrop, OleInitialize, OleUninitialize, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_MOVE,
    DROPEFFECT_NONE,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW, RegGetValueW, RegOpenKeyExW,
    RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_SZ, RRF_RT_REG_SZ,
};
use windows_sys::Win32::UI::Shell::{
    DragQueryFileW, ShellExecuteW, DROPFILES, FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION,
    FOF_NOERRORUI, FOF_SILENT, HDROP, OAIF_ALLOW_REGISTRATION, OAIF_EXEC, OPENASINFO,
    SHFileOperationW, SHFILEOPSTRUCTW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW,
    SHObjectProperties, SHOpenWithDialog, SHOP_FILEPATH, SHCreateStdEnumFmtEtc,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, DrawIconEx, DI_MASK, DI_NORMAL};

const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;

#[derive(Serialize)]
struct Entry {
    name: String,
    path: String,
    is_dir: bool,
    is_link: bool,
    size: u64,
    modified: Option<u64>,
    hidden: bool,
    ext: String,
}

#[derive(Serialize)]
struct Listing {
    path: String,
    parent: Option<String>,
    entries: Vec<Entry>,
}

#[derive(Serialize)]
struct ConflictInfo {
    source: String,
    target: String,
    name: String,
    is_dir: bool,
    target_is_dir: bool,
}

#[derive(Serialize)]
struct ListError {
    code: String,
    message: String,
}

impl ListError {
    fn new(code: &str, message: String) -> Self {
        Self {
            code: code.to_string(),
            message,
        }
    }
}

fn list_error_for(path: &str, err: &io::Error) -> ListError {
    let code = match err.kind() {
        io::ErrorKind::PermissionDenied => "denied",
        io::ErrorKind::NotFound => "notfound",
        _ => "other",
    };
    ListError::new(code, format!("Не удалось открыть «{path}»: {err}"))
}

#[derive(Serialize)]
struct DriveInfo {
    name: String,
    path: String,
    kind: String,
    total: u64,
    free: u64,
}

#[derive(Serialize)]
struct QuickFolder {
    name: String,
    path: String,
    icon: String,
}

fn wide(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

fn wide_str(s: &str) -> Vec<u16> {
    wide(OsStr::new(s))
}

fn trim_path(path: &str) -> String {
    let trimmed = path.trim().trim_matches('"');
    if trimmed.len() > 3 {
        trimmed.trim_end_matches(['\\', '/']).to_string()
    } else {
        trimmed.to_string()
    }
}

fn join_unique(dir: &Path, name: &OsStr) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let path = Path::new(name);
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".into());
    let ext = path
        .extension()
        .map(|s| format!(".{}", s.to_string_lossy()))
        .unwrap_or_default();
    for i in 2..10_000u32 {
        let candidate = dir.join(format!("{stem} ({i}){ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{stem}-copy{ext}"))
}

#[tauri::command]
async fn list_dir(path: String, show_hidden: bool) -> Result<Listing, ListError> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = trim_path(&path);
        let base = PathBuf::from(&path);
        let mut entries: Vec<Entry> = Vec::new();

        let read = fs::read_dir(&base).map_err(|e| list_error_for(&path, &e))?;

        for item in read.flatten() {
            let name = item.file_name().to_string_lossy().to_string();
            if name.is_empty() {
                continue;
            }
            let full = item.path();
            let file_type = match item.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            let is_link = file_type.is_symlink();
            let meta = fs::metadata(&full).or_else(|_| item.metadata());
            let (is_dir, size, modified, attrs) = match meta {
                Ok(m) => (
                    m.is_dir(),
                    if m.is_file() { m.len() } else { 0 },
                    m.modified()
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() as u64),
                    m.file_attributes(),
                ),
                Err(_) => (file_type.is_dir(), 0, None, 0),
            };

            let hidden = name.starts_with('.')
                || attrs & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0;
            if hidden && !show_hidden {
                continue;
            }

            let ext = if is_dir {
                String::new()
            } else {
                Path::new(&name)
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default()
            };

            entries.push(Entry {
                name,
                path: full.to_string_lossy().to_string(),
                is_dir,
                is_link,
                size,
                modified,
                hidden,
                ext,
            });
        }

        entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });

        let parent = base
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.to_string_lossy().to_string())
            .or_else(|| {
                if base.as_os_str().len() > 3 {
                    None
                } else {
                    None
                }
            });

        Ok(Listing {
            path: base.to_string_lossy().to_string(),
            parent,
            entries,
        })
    })
    .await
    .map_err(|e| ListError::new("other", e.to_string()))?
}

#[derive(Serialize)]
struct DirStat {
    size: u64,
    files: u64,
    dirs: u64,
}

fn dir_stat(path: &Path) -> DirStat {
    let mut stat = DirStat {
        size: 0,
        files: 0,
        dirs: 0,
    };
    let mut stack: Vec<PathBuf> = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let read = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for item in read.flatten() {
            let file_type = match item.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                stat.dirs += 1;
                stack.push(item.path());
            } else if let Ok(meta) = item.metadata() {
                stat.size += meta.len();
                stat.files += 1;
            }
        }
    }
    stat
}

#[tauri::command]
async fn folder_stat(path: String) -> Result<DirStat, String> {
    tauri::async_runtime::spawn_blocking(move || Ok(dir_stat(Path::new(&path))))
        .await
        .map_err(|e| e.to_string())?
}

fn entry_from(path: PathBuf, name: String, file_type: &fs::FileType) -> Option<Entry> {
    let is_link = file_type.is_symlink();
    let meta = fs::metadata(&path).ok();
    let (is_dir, size, modified, attrs) = match meta {
        Some(m) => (
            m.is_dir(),
            if m.is_file() { m.len() } else { 0 },
            m.modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64),
            m.file_attributes(),
        ),
        None => (file_type.is_dir(), 0, None, 0),
    };
    if is_link && !is_dir {
        return None;
    }
    let ext = if is_dir {
        String::new()
    } else {
        Path::new(&name)
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    };
    Some(Entry {
        name,
        path: path.to_string_lossy().to_string(),
        is_dir,
        is_link,
        size,
        modified,
        hidden: attrs & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0,
        ext,
    })
}

#[tauri::command]
async fn search_dir(root: String, query: String, limit: usize) -> Result<Vec<Entry>, String> {
    tauri::async_runtime::spawn_blocking(move || Ok(search_tree(Path::new(&root), &query, limit)))
        .await
        .map_err(|e| e.to_string())?
}

fn search_tree(root: &Path, query: &str, limit: usize) -> Vec<Entry> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let limit = limit.clamp(1, 2000);
    let mut found: Vec<Entry> = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if found.len() >= limit {
            break;
        }
        let read = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for item in read.flatten() {
            if found.len() >= limit {
                break;
            }
            let name = item.file_name().to_string_lossy().to_string();
            if name.is_empty() || name.starts_with('.') {
                continue;
            }
            let file_type = match item.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            if file_type.is_symlink() {
                continue;
            }
            let full = item.path();
            let is_hidden = fs::metadata(&full)
                .map(|m| m.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM) != 0)
                .unwrap_or(false);
            if is_hidden {
                continue;
            }
            if name.to_lowercase().contains(&needle) {
                if let Some(entry) = entry_from(full.clone(), name, &file_type) {
                    found.push(entry);
                }
            }
            if file_type.is_dir() {
                stack.push(full);
            }
        }
    }
    found.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    found
}

#[tauri::command]
async fn list_drives() -> Result<Vec<DriveInfo>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut result = Vec::new();
        let mask = unsafe { GetLogicalDrives() };
        for i in 0..26u32 {
            if mask & (1 << i) == 0 {
                continue;
            }
            let letter = (b'A' + i as u8) as char;
            let root = format!("{letter}:\\");
            let wroot = wide_str(&root);

            let dtype = unsafe { GetDriveTypeW(wroot.as_ptr()) };
            let kind = match dtype {
                2 => "removable",
                3 => "fixed",
                4 => "network",
                5 => "cdrom",
                6 => "ramdisk",
                _ => continue,
            };

            let mut label_buf = [0u16; 261];
            let mut fs_buf = [0u16; 32];
            let mut serial: u32 = 0;
            let mut max_len: u32 = 0;
            let mut flags: u32 = 0;
            let ok = unsafe {
                GetVolumeInformationW(
                    wroot.as_ptr(),
                    label_buf.as_mut_ptr(),
                    label_buf.len() as u32,
                    &mut serial,
                    &mut max_len,
                    &mut flags,
                    fs_buf.as_mut_ptr(),
                    fs_buf.len() as u32,
                )
            };
            let label = if ok != 0 {
                let end = label_buf.iter().position(|&c| c == 0).unwrap_or(0);
                String::from_utf16_lossy(&label_buf[..end])
            } else {
                String::new()
            };

            let mut free_bytes: u64 = 0;
            let mut total_bytes: u64 = 0;
            let mut avail: u64 = 0;
            let ok = unsafe {
                GetDiskFreeSpaceExW(
                    wroot.as_ptr(),
                    &mut avail,
                    &mut total_bytes,
                    &mut free_bytes,
                )
            };
            let (total, free) = if ok != 0 {
                (total_bytes, free_bytes)
            } else {
                (0, 0)
            };

            let name = if label.is_empty() {
                match kind {
                    "cdrom" => format!("CD/DVD ({letter}:)"),
                    "removable" => format!("Съёмный диск ({letter}:)"),
                    "network" => format!("Сеть ({letter}:)"),
                    _ => format!("Локальный диск ({letter}:)"),
                }
            } else {
                format!("{label} ({letter}:)")
            };

            result.push(DriveInfo {
                name,
                path: root,
                kind: kind.to_string(),
                total,
                free,
            });
        }
        Ok(result)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn quick_folders() -> Vec<QuickFolder> {
    let mut items = Vec::new();
    let mut push = |name: &str, dir: Option<PathBuf>, icon: &str| {
        if let Some(p) = dir {
            if p.is_dir() {
                items.push(QuickFolder {
                    name: name.to_string(),
                    path: p.to_string_lossy().to_string(),
                    icon: icon.to_string(),
                });
            }
        }
    };
    push("Рабочий стол", dirs::desktop_dir(), "desktop");
    push("Документы", dirs::document_dir(), "doc");
    push("Загрузки", dirs::download_dir(), "down");
    push("Изображения", dirs::picture_dir(), "pic");
    push("Музыка", dirs::audio_dir(), "music");
    push("Видео", dirs::video_dir(), "video");
    push("Профиль", dirs::home_dir(), "home");
    items
}

#[tauri::command]
async fn open_path(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || run_shell_verb(&path, "open"))
        .await
        .map_err(|e| e.to_string())?
}

#[derive(Serialize)]
struct PreviewData {
    kind: String,
    mime: String,
    data: String,
    truncated: bool,
    note: Option<String>,
}

#[tauri::command]
async fn preview_file(path: String) -> Result<PreviewData, String> {
    tauri::async_runtime::spawn_blocking(move || {
        const IMAGE_TYPES: &[(&str, &str)] = &[
            ("png", "image/png"),
            ("jpg", "image/jpeg"),
            ("jpeg", "image/jpeg"),
            ("gif", "image/gif"),
            ("bmp", "image/bmp"),
            ("webp", "image/webp"),
            ("ico", "image/x-icon"),
            ("svg", "image/svg+xml"),
        ];
        const TEXT_TYPES: &[&str] = &[
            "txt", "md", "json", "js", "ts", "css", "html", "htm", "xml", "ini", "cfg", "conf",
            "log", "rs", "py", "toml", "yml", "yaml", "csv", "bat", "ps1", "sh", "c", "h", "cpp",
            "hpp", "java", "go", "sql", "gitignore", "env",
        ];
        const MAX_IMAGE: u64 = 24 * 1024 * 1024;
        const TEXT_LIMIT: usize = 64 * 1024;

        let meta = fs::metadata(&path).map_err(|e| e.to_string())?;
        let ext = Path::new(&path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        let none = |note: Option<&str>| PreviewData {
            kind: "none".to_string(),
            mime: String::new(),
            data: String::new(),
            truncated: false,
            note: note.map(|n| n.to_string()),
        };

        if meta.is_dir() {
            return Ok(none(None));
        }

        if let Some((_, mime)) = IMAGE_TYPES.iter().find(|(e, _)| *e == ext) {
            if meta.len() <= MAX_IMAGE {
                let bytes = fs::read(&path).map_err(|e| e.to_string())?;
                return Ok(PreviewData {
                    kind: "image".to_string(),
                    mime: (*mime).to_string(),
                    data: base64::engine::general_purpose::STANDARD.encode(bytes),
                    truncated: false,
                    note: None,
                });
            }
        }

        if TEXT_TYPES.contains(&ext.as_str()) {
            let bytes = fs::read(&path).map_err(|e| e.to_string())?;
            let limit = bytes.len().min(TEXT_LIMIT);
            let text = String::from_utf8_lossy(&bytes[..limit])
                .trim_start_matches('\u{feff}')
                .to_string();
            return Ok(PreviewData {
                kind: "text".to_string(),
                mime: "text/plain".to_string(),
                data: text,
                truncated: bytes.len() > limit,
                note: None,
            });
        }

        Ok(none(Some("Предпросмотр для этого типа недоступен")))
    })
    .await
    .map_err(|e| e.to_string())?
}

/* ---------- перетаскивание файлов из окна (OLE drag source) ---------- */

const S_OK_HR: i32 = 0;
const E_NOTIMPL_HR: i32 = 0x8000_4001u32 as i32;
const E_NOINTERFACE_HR: i32 = 0x8000_4002u32 as i32;
const DV_E_FORMATETC_HR: i32 = 0x8004_0064u32 as i32;
const OLE_E_ADVISENOTSUPPORTED_HR: i32 = 0x8004_0003u32 as i32;
const DRAGDROP_S_DROP_HR: i32 = 0x0004_0100;
const DRAGDROP_S_CANCEL_HR: i32 = 0x0004_0101;
const DRAGDROP_S_USEDEFAULTCURSORS_HR: i32 = 0x0004_0102;
const CF_HDROP_FMT: u16 = 15;
const MK_MOUSE_BUTTONS: u32 = 0x0001 | 0x0002 | 0x0010;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct Guid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}

const IID_IUNKNOWN: Guid = Guid { d1: 0, d2: 0, d3: 0, d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };
const IID_IDATAOBJECT: Guid = Guid { d1: 0x010E, d2: 0, d3: 0, d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };
const IID_IDROPSOURCE: Guid = Guid { d1: 0x0121, d2: 0, d3: 0, d4: [0xC0, 0, 0, 0, 0, 0, 0, 0x46] };

type QueryInterfaceFn = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
type AddRefFn = unsafe extern "system" fn(*mut c_void) -> u32;
type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;

#[repr(C)]
struct DataObjectVtbl {
    query_interface: QueryInterfaceFn,
    add_ref: AddRefFn,
    release: ReleaseFn,
    get_data: unsafe extern "system" fn(*mut c_void, *const FORMATETC, *mut STGMEDIUM) -> i32,
    get_data_here: unsafe extern "system" fn(*mut c_void, *const FORMATETC, *mut STGMEDIUM) -> i32,
    query_get_data: unsafe extern "system" fn(*mut c_void, *const FORMATETC) -> i32,
    get_canonical_format_etc:
        unsafe extern "system" fn(*mut c_void, *const FORMATETC, *mut FORMATETC) -> i32,
    set_data: unsafe extern "system" fn(*mut c_void, *const FORMATETC, *const STGMEDIUM, i32) -> i32,
    enum_format_etc: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32,
    d_advise: unsafe extern "system" fn(*mut c_void, *const FORMATETC, u32, *mut c_void, *mut u32) -> i32,
    d_unadvise: unsafe extern "system" fn(*mut c_void, u32) -> i32,
    enum_d_advise: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32,
}

#[repr(C)]
struct DropSourceVtbl {
    query_interface: QueryInterfaceFn,
    add_ref: AddRefFn,
    release: ReleaseFn,
    query_continue_drag: unsafe extern "system" fn(*mut c_void, i32, u32) -> i32,
    give_feedback: unsafe extern "system" fn(*mut c_void, u32) -> i32,
}

#[repr(C)]
struct FileDataObject {
    vtbl: *const DataObjectVtbl,
    refs: u32,
    files: Vec<u16>,
}

#[repr(C)]
struct FileDropSource {
    vtbl: *const DropSourceVtbl,
    refs: u32,
}

unsafe extern "system" fn unk_query_interface(
    this: *mut c_void,
    riid: *const Guid,
    out: *mut *mut c_void,
    iid: &Guid,
) -> i32 {
    if riid.is_null() || out.is_null() {
        return E_NOINTERFACE_HR;
    }
    let requested = *riid;
    if requested == IID_IUNKNOWN || requested == *iid {
        *out = this;
        let vtbl = *(this as *mut *const usize);
        let add_ref: AddRefFn = std::mem::transmute(*vtbl.add(1));
        add_ref(this);
        return S_OK_HR;
    }
    *out = std::ptr::null_mut();
    E_NOINTERFACE_HR
}

unsafe extern "system" fn data_query_interface(
    this: *mut c_void,
    riid: *const Guid,
    out: *mut *mut c_void,
) -> i32 {
    unk_query_interface(this, riid, out, &IID_IDATAOBJECT)
}

unsafe extern "system" fn source_query_interface(
    this: *mut c_void,
    riid: *const Guid,
    out: *mut *mut c_void,
) -> i32 {
    unk_query_interface(this, riid, out, &IID_IDROPSOURCE)
}

unsafe extern "system" fn data_add_ref(this: *mut c_void) -> u32 {
    let obj = this as *mut FileDataObject;
    (*obj).refs += 1;
    (*obj).refs
}

unsafe extern "system" fn data_release(this: *mut c_void) -> u32 {
    let obj = this as *mut FileDataObject;
    (*obj).refs -= 1;
    let left = (*obj).refs;
    if left == 0 {
        drop(Box::from_raw(obj));
    }
    left
}

unsafe extern "system" fn source_add_ref(this: *mut c_void) -> u32 {
    let obj = this as *mut FileDropSource;
    (*obj).refs += 1;
    (*obj).refs
}

unsafe extern "system" fn source_release(this: *mut c_void) -> u32 {
    let obj = this as *mut FileDropSource;
    (*obj).refs -= 1;
    let left = (*obj).refs;
    if left == 0 {
        drop(Box::from_raw(obj));
    }
    left
}

fn format_etc() -> FORMATETC {
    FORMATETC {
        cfFormat: CF_HDROP_FMT,
        ptd: std::ptr::null_mut(),
        dwAspect: 1,
        lindex: -1,
        tymed: TYMED_HGLOBAL as u32,
    }
}

unsafe fn matches_format(fmt: *const FORMATETC) -> bool {
    if fmt.is_null() {
        return false;
    }
    (*fmt).cfFormat == CF_HDROP_FMT && ((*fmt).tymed & TYMED_HGLOBAL as u32) != 0
}

unsafe fn build_hdrop(files: &[u16]) -> HGLOBAL {
    let header = std::mem::size_of::<DROPFILES>();
    let bytes = header + files.len() * 2;
    let handle = GlobalAlloc(GMEM_MOVEABLE as u32, bytes);
    if handle.is_null() {
        return handle;
    }
    let ptr = GlobalLock(handle) as *mut u8;
    if ptr.is_null() {
        return std::ptr::null_mut();
    }
    let drop_files = DROPFILES {
        pFiles: header as u32,
        pt: POINT { x: 0, y: 0 },
        fNC: 1,
        fWide: 1,
    };
    std::ptr::write(ptr as *mut DROPFILES, drop_files);
    std::ptr::copy_nonoverlapping(
        files.as_ptr() as *const u8,
        ptr.add(header),
        files.len() * 2,
    );
    GlobalUnlock(handle);
    handle
}

unsafe extern "system" fn data_get_data(
    this: *mut c_void,
    fmt: *const FORMATETC,
    medium: *mut STGMEDIUM,
) -> i32 {
    if medium.is_null() || !matches_format(fmt) {
        return DV_E_FORMATETC_HR;
    }
    let obj = this as *mut FileDataObject;
    let handle = build_hdrop(&(*obj).files);
    if handle.is_null() {
        return E_NOTIMPL_HR;
    }
    (*medium).tymed = TYMED_HGLOBAL as u32;
    (*medium).u = STGMEDIUM_0 { hGlobal: handle };
    (*medium).pUnkForRelease = std::ptr::null_mut();
    S_OK_HR
}

unsafe extern "system" fn data_get_data_here(
    _this: *mut c_void,
    _fmt: *const FORMATETC,
    _medium: *mut STGMEDIUM,
) -> i32 {
    E_NOTIMPL_HR
}

unsafe extern "system" fn data_query_get_data(_this: *mut c_void, fmt: *const FORMATETC) -> i32 {
    if matches_format(fmt) {
        S_OK_HR
    } else {
        DV_E_FORMATETC_HR
    }
}

unsafe extern "system" fn data_get_canonical_format_etc(
    _this: *mut c_void,
    _fmt: *const FORMATETC,
    _out: *mut FORMATETC,
) -> i32 {
    E_NOTIMPL_HR
}

unsafe extern "system" fn data_set_data(
    _this: *mut c_void,
    _fmt: *const FORMATETC,
    _medium: *const STGMEDIUM,
    _release: i32,
) -> i32 {
    E_NOTIMPL_HR
}

unsafe extern "system" fn data_enum_format_etc(
    _this: *mut c_void,
    direction: u32,
    out: *mut *mut c_void,
) -> i32 {
    if direction != DATADIR_GET as u32 || out.is_null() {
        return E_NOTIMPL_HR;
    }
    let fmt = format_etc();
    SHCreateStdEnumFmtEtc(1, &fmt, out)
}

unsafe extern "system" fn data_d_advise(
    _this: *mut c_void,
    _fmt: *const FORMATETC,
    _aspect: u32,
    _sink: *mut c_void,
    _connection: *mut u32,
) -> i32 {
    OLE_E_ADVISENOTSUPPORTED_HR
}

unsafe extern "system" fn data_d_unadvise(_this: *mut c_void, _connection: u32) -> i32 {
    OLE_E_ADVISENOTSUPPORTED_HR
}

unsafe extern "system" fn data_enum_d_advise(
    _this: *mut c_void,
    _out: *mut *mut c_void,
) -> i32 {
    OLE_E_ADVISENOTSUPPORTED_HR
}

unsafe extern "system" fn source_query_continue_drag(
    _this: *mut c_void,
    escape_pressed: i32,
    key_state: u32,
) -> i32 {
    if escape_pressed != 0 {
        return DRAGDROP_S_CANCEL_HR;
    }
    if key_state & MK_MOUSE_BUTTONS == 0 {
        return DRAGDROP_S_DROP_HR;
    }
    S_OK_HR
}

unsafe extern "system" fn source_give_feedback(_this: *mut c_void, _effect: u32) -> i32 {
    DRAGDROP_S_USEDEFAULTCURSORS_HR
}

static DATA_VTBL: DataObjectVtbl = DataObjectVtbl {
    query_interface: data_query_interface,
    add_ref: data_add_ref,
    release: data_release,
    get_data: data_get_data,
    get_data_here: data_get_data_here,
    query_get_data: data_query_get_data,
    get_canonical_format_etc: data_get_canonical_format_etc,
    set_data: data_set_data,
    enum_format_etc: data_enum_format_etc,
    d_advise: data_d_advise,
    d_unadvise: data_d_unadvise,
    enum_d_advise: data_enum_d_advise,
};

static SOURCE_VTBL: DropSourceVtbl = DropSourceVtbl {
    query_interface: source_query_interface,
    add_ref: source_add_ref,
    release: source_release,
    query_continue_drag: source_query_continue_drag,
    give_feedback: source_give_feedback,
};

fn drag_files(paths: &[String]) -> Result<(), String> {
    let mut files: Vec<u16> = Vec::new();
    for path in paths {
        files.extend(OsStr::new(path).encode_wide());
        files.push(0);
    }
    files.push(0);

    unsafe {
        let ole = OleInitialize(std::ptr::null_mut());
        let data = Box::into_raw(Box::new(FileDataObject {
            vtbl: &DATA_VTBL,
            refs: 1,
            files,
        }));
        let source = Box::into_raw(Box::new(FileDropSource {
            vtbl: &SOURCE_VTBL,
            refs: 1,
        }));
        let mut effect: DROPEFFECT = DROPEFFECT_NONE;
        let hr = DoDragDrop(
            data as *mut c_void,
            source as *mut c_void,
            DROPEFFECT_COPY | DROPEFFECT_MOVE,
            &mut effect,
        );
        data_release(data as *mut c_void);
        source_release(source as *mut c_void);
        if ole >= 0 {
            OleUninitialize();
        }
        if hr < 0 {
            return Err("Не удалось начать перетаскивание".to_string());
        }
    }
    Ok(())
}

#[tauri::command]
async fn start_drag(app: tauri::AppHandle, paths: Vec<String>) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
    app.run_on_main_thread(move || {
        let result = drag_files(&paths);
        let _ = tx.send(result);
    })
    .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || rx.recv().unwrap_or_else(|e| Err(e.to_string())))
        .await
        .map_err(|e| e.to_string())?
}

fn run_shell_verb(path: &str, verb: &str) -> Result<(), String> {
    let wpath = wide_str(path);
    let wverb = wide_str(verb);
    let res = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            wverb.as_ptr(),
            wpath.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if res as isize <= 32 {
        return Err(format!("Не удалось выполнить действие «{verb}» для «{path}»"));
    }
    Ok(())
}

#[tauri::command]
async fn open_with(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let wpath = wide_str(&path);
        let info = OPENASINFO {
            pcszFile: wpath.as_ptr(),
            pcszClass: std::ptr::null(),
            oaifInFlags: OAIF_ALLOW_REGISTRATION | OAIF_EXEC,
        };
        let hr = unsafe {
            let init = CoInitializeEx(
                std::ptr::null(),
                (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
            );
            let hr = SHOpenWithDialog(std::ptr::null_mut(), &info);
            if init >= 0 {
                CoUninitialize();
            }
            hr
        };
        if hr == 0x8007_04C7u32 as i32 {
            return Ok(());
        }
        if hr < 0 {
            return Err(format!("Не удалось открыть «{path}» с помощью"));
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn show_properties(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let wpath = wide_str(&path);
        let ok = unsafe {
            SHObjectProperties(
                std::ptr::null_mut(),
                SHOP_FILEPATH as u32,
                wpath.as_ptr(),
                std::ptr::null(),
            )
        };
        if ok == 0 {
            return Err(format!("Не удалось показать свойства «{path}»"));
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

fn is_elevated_now() -> bool {
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut size = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut _ as *mut core::ffi::c_void,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

#[tauri::command]
fn is_elevated() -> bool {
    is_elevated_now()
}

#[tauri::command]
fn relaunch_as_admin(app: tauri::AppHandle) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let wexe = wide(exe.as_os_str());
    let wverb = wide_str("runas");
    let res = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            wverb.as_ptr(),
            wexe.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if res as isize <= 32 {
        return Err("Запуск от имени администратора отменён".into());
    }
    app.exit(0);
    Ok(())
}

#[tauri::command]
async fn copy_text(text: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut wide_text: Vec<u16> = text.encode_utf16().collect();
        wide_text.push(0);
        let bytes = wide_text.len() * std::mem::size_of::<u16>();
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return Err("Буфер обмена занят другой программой".into());
            }
            EmptyClipboard();
            let handle = GlobalAlloc(GMEM_MOVEABLE as u32, bytes);
            if handle.is_null() {
                CloseClipboard();
                return Err("Не удалось выделить память под буфер обмена".into());
            }
            let ptr = GlobalLock(handle) as *mut u16;
            if ptr.is_null() {
                CloseClipboard();
                return Err("Не удалось записать в буфер обмена".into());
            }
            std::ptr::copy_nonoverlapping(wide_text.as_ptr(), ptr, wide_text.len());
            GlobalUnlock(handle);
            if SetClipboardData(13u32, handle).is_null() {
                CloseClipboard();
                return Err("Не удалось записать в буфер обмена".into());
            }
            CloseClipboard();
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

const CF_HDROP: u32 = 15;

#[derive(Serialize)]
struct ClipboardFiles {
    paths: Vec<String>,
    cut: bool,
}

fn clipboard_lock() -> Result<(), String> {
    for _ in 0..12 {
        if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    Err("Буфер обмена занят другой программой".into())
}

fn clipboard_write_files_sync(paths: &[String], cut: bool) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let header = std::mem::size_of::<DROPFILES>();
    let mut wide: Vec<u16> = Vec::new();
    for path in paths {
        wide.extend(OsStr::new(path).encode_wide());
        wide.push(0);
    }
    wide.push(0);
    let total = header + wide.len() * 2;

    clipboard_lock()?;
    let result = unsafe {
        EmptyClipboard();
        let handle = GlobalAlloc(GMEM_MOVEABLE as u32, total);
        if handle.is_null() {
            Err("Не удалось выделить память под буфер обмена".to_string())
        } else {
            let base = GlobalLock(handle) as *mut u8;
            if base.is_null() {
                Err("Не удалось записать файлы в буфер обмена".to_string())
            } else {
                std::ptr::write_bytes(base, 0, total);
                let drop = base as *mut DROPFILES;
                (*drop).pFiles = header as u32;
                (*drop).fWide = 1;
                std::ptr::copy_nonoverlapping(
                    wide.as_ptr() as *const u8,
                    base.add(header),
                    wide.len() * 2,
                );
                GlobalUnlock(handle);
                if SetClipboardData(CF_HDROP, handle).is_null() {
                    Err("Не удалось записать файлы в буфер обмена".to_string())
                } else {
                    let fmt = RegisterClipboardFormatW(wide_str("Preferred DropEffect").as_ptr());
                    if fmt != 0 {
                        let effect: u32 = if cut { 2 } else { 1 };
                        let h2 = GlobalAlloc(GMEM_MOVEABLE as u32, 4);
                        if !h2.is_null() {
                            let p2 = GlobalLock(h2) as *mut u32;
                            if !p2.is_null() {
                                *p2 = effect;
                                GlobalUnlock(h2);
                                SetClipboardData(fmt, h2);
                            }
                        }
                    }
                    Ok(())
                }
            }
        }
    };
    unsafe { CloseClipboard() };
    result
}

fn clipboard_read_files_sync() -> ClipboardFiles {
    let mut result = ClipboardFiles {
        paths: Vec::new(),
        cut: false,
    };
    if clipboard_lock().is_err() {
        return result;
    }
    unsafe {
        let handle = GetClipboardData(CF_HDROP);
        if !handle.is_null() {
            let hdrop = handle as HDROP;
            let count = DragQueryFileW(hdrop, u32::MAX, std::ptr::null_mut(), 0);
            for index in 0..count {
                let len = DragQueryFileW(hdrop, index, std::ptr::null_mut(), 0);
                if len == 0 {
                    continue;
                }
                let mut buffer = vec![0u16; len as usize + 1];
                let written =
                    DragQueryFileW(hdrop, index, buffer.as_mut_ptr(), buffer.len() as u32);
                if written > 0 {
                    result.paths.push(String::from_utf16_lossy(
                        &buffer[..written as usize],
                    ));
                }
            }
            let fmt = RegisterClipboardFormatW(wide_str("Preferred DropEffect").as_ptr());
            if fmt != 0 {
                let effect_handle = GetClipboardData(fmt);
                if !effect_handle.is_null() {
                    let ptr = GlobalLock(effect_handle) as *const u32;
                    if !ptr.is_null() {
                        let effect = *ptr;
                        GlobalUnlock(effect_handle);
                        result.cut = effect & 2 != 0;
                    }
                }
            }
        }
        CloseClipboard();
    }
    result
}

#[tauri::command]
async fn clipboard_write_files(paths: Vec<String>, cut: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || clipboard_write_files_sync(&paths, cut))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn clipboard_read_files() -> Result<ClipboardFiles, String> {
    tauri::async_runtime::spawn_blocking(clipboard_read_files_sync)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn reveal_path(path: String) -> Result<(), String> {    tauri::async_runtime::spawn_blocking(move || {
        std::process::Command::new("explorer.exe")
            .arg(format!("/select,{path}"))
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

static CANCEL_COPY: AtomicBool = AtomicBool::new(false);
const COPY_CHUNK: usize = 256 * 1024;

#[derive(Clone)]
enum UndoAction {
    Rename { from: String, to: String },
    Move { from: String, to: String },
    Copy { created: String },
    CreateDir { path: String },
    CreateFile { path: String },
}

impl UndoAction {
    fn label(&self) -> &'static str {
        match self {
            UndoAction::Rename { .. } => "переименование",
            UndoAction::Move { .. } => "перемещение",
            UndoAction::Copy { .. } => "копирование",
            UndoAction::CreateDir { .. } => "создание папки",
            UndoAction::CreateFile { .. } => "создание файла",
        }
    }
}

fn undo_stack() -> &'static std::sync::Mutex<Vec<UndoAction>> {
    static STACK: std::sync::OnceLock<std::sync::Mutex<Vec<UndoAction>>> =
        std::sync::OnceLock::new();
    STACK.get_or_init(|| std::sync::Mutex::new(Vec::new()))
}

fn push_undo(actions: Vec<UndoAction>) {
    if actions.is_empty() {
        return;
    }
    if let Ok(mut stack) = undo_stack().lock() {
        stack.extend(actions);
        if stack.len() > 200 {
            let extra = stack.len() - 200;
            stack.drain(0..extra);
        }
    }
}

fn apply_undo(action: UndoAction) -> Result<(), String> {
    match action {
        UndoAction::Rename { from, to } => {
            if Path::new(&from).exists() {
                return Err("Отменить нельзя: исходное имя уже занято".into());
            }
            fs::rename(&to, &from)
                .map_err(|e| format!("Не удалось отменить переименование: {e}"))?;
        }
        UndoAction::Move { from, to } => {
            if Path::new(&from).exists() {
                return Err("Отменить нельзя: исходный путь уже занят".into());
            }
            if fs::rename(&to, &from).is_err() {
                let parent = Path::new(&from)
                    .parent()
                    .ok_or_else(|| "Не удалось определить папку назначения".to_string())?
                    .to_string_lossy()
                    .to_string();
                copy_items_progress(
                    &[to.clone()],
                    &parent,
                    true,
                    &[],
                    &mut |_| {},
                    &|| false,
                    &mut Vec::new(),
                )?;
                let target = Path::new(&parent).join(
                    Path::new(&to)
                        .file_name()
                        .ok_or_else(|| "Не удалось определить имя".to_string())?,
                );
                if target.to_string_lossy() != from {
                    fs::rename(&target, &from).map_err(|e| e.to_string())?;
                }
            }
        }
        UndoAction::Copy { created } => {
            if Path::new(&created).exists() {
                delete_items(&[created])?;
            }
        }
        UndoAction::CreateDir { path } => {
            if Path::new(&path).exists() {
                let _ = fs::remove_dir(&path);
                if Path::new(&path).exists() {
                    delete_items(&[path])?;
                }
            }
        }
        UndoAction::CreateFile { path } => {
            if Path::new(&path).exists() {
                fs::remove_file(&path)
                    .map_err(|e| format!("Не удалось отменить создание файла: {e}"))?;
            }
        }
    }
    Ok(())
}

#[tauri::command]
async fn undo_last() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let action = {
            let mut stack = undo_stack()
                .lock()
                .map_err(|_| "Журнал операций недоступен".to_string())?;
            stack.pop()
        }
        .ok_or_else(|| "Нечего отменять".to_string())?;

        let label = action.label();
        apply_undo(action)?;
        Ok(format!("Отменено: {label}"))
    })
    .await
    .map_err(|e| e.to_string())?
}

fn total_bytes(path: &Path) -> u64 {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    if meta.file_type().is_symlink() {
        return 0;
    }
    if meta.is_file() {
        return meta.len();
    }
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let read = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for item in read.flatten() {
            let file_type = match item.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                stack.push(item.path());
            } else if let Ok(m) = item.metadata() {
                total += m.len();
            }
        }
    }
    total
}

fn copy_file_streamed(
    src: &Path,
    dst: &Path,
    on: &mut dyn FnMut(u64),
    cancel: &dyn Fn() -> bool,
) -> io::Result<()> {
    use std::io::{Read, Write};
    let mut input = fs::File::open(src)?;
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut output = fs::File::create(dst)?;
    let mut buffer = vec![0u8; COPY_CHUNK];
    loop {
        if cancel() {
            drop(output);
            let _ = fs::remove_file(dst);
            return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
        }
        let read = input.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        output.write_all(&buffer[..read])?;
        on(read as u64);
    }
    Ok(())
}

fn copy_recursive_progress(
    src: &Path,
    dst: &Path,
    on: &mut dyn FnMut(u64),
    cancel: &dyn Fn() -> bool,
) -> io::Result<()> {
    let meta = fs::symlink_metadata(src)?;
    if meta.file_type().is_symlink() {
        let target = fs::read_link(src)?;
        let _ = fs::copy(&target, dst);
        return Ok(());
    }
    if meta.is_dir() {
        fs::create_dir_all(dst)?;
        for item in fs::read_dir(src)? {
            let item = item?;
            let child_dst = dst.join(item.file_name());
            copy_recursive_progress(&item.path(), &child_dst, on, cancel)?;
        }
    } else {
        copy_file_streamed(src, dst, on, cancel)?;
    }
    Ok(())
}

#[tauri::command]
async fn copy_paths(
    app: tauri::AppHandle,
    paths: Vec<String>,
    dest: String,
    cut: bool,
    replace: Vec<String>,
) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || {
        CANCEL_COPY.store(false, Ordering::SeqCst);
        let total: u64 = paths.iter().map(|p| total_bytes(Path::new(p))).sum();
        let mut done: u64 = 0;
        let mut last_emit = std::time::Instant::now();
        let progress_app = app.clone();
        let cancel = || CANCEL_COPY.load(Ordering::SeqCst);
        let mut on = |bytes: u64| {
            done += bytes;
            if last_emit.elapsed().as_millis() >= 120 {
                last_emit = std::time::Instant::now();
                let _ = progress_app.emit("flyre://copy-progress", (done, total));
            }
        };
        let mut journal: Vec<UndoAction> = Vec::new();
        let result = copy_items_progress(&paths, &dest, cut, &replace, &mut on, &cancel, &mut journal);
        match result {
            Ok(count) => {
                let _ = app.emit("flyre://copy-progress", (total.max(done), total.max(done)));
                push_undo(journal);
                Ok(count)
            }
            Err(e) if e == "Отменено" => Err(e),
            Err(e) => Err(e),
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn find_conflicts(paths: Vec<String>, dest: String) -> Result<Vec<ConflictInfo>, String> {
    tauri::async_runtime::spawn_blocking(move || collect_conflicts(&paths, &dest))
        .await
        .map_err(|e| e.to_string())?
}

fn normalize_path_key(path: &str) -> String {
    trim_path(path).replace('/', "\\").to_lowercase()
}

fn is_same_path(a: &str, b: &str) -> bool {
    normalize_path_key(a) == normalize_path_key(b)
}

fn remove_existing(path: &Path) -> Result<(), String> {
    let result = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    result.map_err(|e| format!("Не удалось заменить «{}»: {e}", path.display()))
}

fn collect_conflicts(paths: &[String], dest: &str) -> Result<Vec<ConflictInfo>, String> {
    let dest_dir = PathBuf::from(trim_path(dest));
    if !dest_dir.is_dir() {
        return Err("Папка назначения недоступна".into());
    }
    let mut conflicts = Vec::new();
    let mut seen_targets: Vec<String> = Vec::new();
    for src_str in paths {
        let src = PathBuf::from(src_str);
        if !src.exists() {
            continue;
        }
        let name = match src.file_name() {
            Some(n) => n.to_os_string(),
            None => continue,
        };
        let target = dest_dir.join(&name);
        let target_str = target.to_string_lossy().to_string();
        if is_same_path(src_str, &target_str) {
            continue;
        }
        let target_exists = target.symlink_metadata().is_ok();
        let duplicate_in_batch = seen_targets.iter().any(|t| is_same_path(t, &target_str));
        if target_exists || duplicate_in_batch {
            let is_dir = fs::symlink_metadata(&src)
                .map(|m| m.is_dir())
                .unwrap_or(false);
            let target_is_dir = fs::symlink_metadata(&target)
                .map(|m| m.is_dir())
                .unwrap_or(false);
            conflicts.push(ConflictInfo {
                source: src_str.clone(),
                target: target_str.clone(),
                name: name.to_string_lossy().to_string(),
                is_dir,
                target_is_dir,
            });
        }
        seen_targets.push(target_str);
    }
    Ok(conflicts)
}

#[tauri::command]
fn cancel_copy() {
    CANCEL_COPY.store(true, Ordering::SeqCst);
}

fn copy_items_progress(
    paths: &[String],
    dest: &str,
    cut: bool,
    replace: &[String],
    on: &mut dyn FnMut(u64),
    cancel: &dyn Fn() -> bool,
    journal: &mut Vec<UndoAction>,
) -> Result<usize, String> {
    let dest_dir = PathBuf::from(trim_path(dest));
    if !dest_dir.is_dir() {
        return Err("Папка назначения недоступна".into());
    }
    let mut done = 0usize;
    for src_str in paths {
        let src = PathBuf::from(src_str);
        if !src.exists() {
            continue;
        }
        if dest_dir == src || dest_dir.starts_with(&src) {
            return Err(format!(
                "Нельзя скопировать «{}» внутрь себя",
                src.display()
            ));
        }
        let name = match src.file_name() {
            Some(n) => n.to_os_string(),
            None => continue,
        };
        let target_default = dest_dir.join(&name);
        let same_place = is_same_path(src_str, &target_default.to_string_lossy());
        if same_place && cut {
            continue;
        }
        let target = if same_place {
            join_unique(&dest_dir, &name)
        } else {
            if target_default.symlink_metadata().is_ok() {
                let allowed = replace.iter().any(|p| is_same_path(p, src_str));
                if !allowed {
                    continue;
                }
                remove_existing(&target_default)?;
            }
            target_default
        };
        let result = if cut {
            fs::rename(&src, &target).or_else(|_| {
                copy_recursive_progress(&src, &target, on, cancel)?;
                if src.is_dir() {
                    fs::remove_dir_all(&src)
                } else {
                    fs::remove_file(&src)
                }
            })
        } else {
            copy_recursive_progress(&src, &target, on, cancel)
        };
        match result {
            Ok(_) => {
                done += 1;
                let target_path = target.to_string_lossy().to_string();
                if cut {
                    journal.push(UndoAction::Move {
                        from: src.to_string_lossy().to_string(),
                        to: target_path,
                    });
                } else {
                    journal.push(UndoAction::Copy {
                        created: target_path,
                    });
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                return Err("Отменено".into());
            }
            Err(e) => return Err(format!("Ошибка при обработке «{}»: {e}", src.display())),
        }
    }
    Ok(done)
}

#[cfg(test)]
fn copy_items(paths: &[String], dest: &str, cut: bool) -> Result<usize, String> {
    copy_items_progress(paths, dest, cut, &[], &mut |_| {}, &|| false, &mut Vec::new())
}

#[cfg(test)]
fn copy_items_replace(
    paths: &[String],
    dest: &str,
    cut: bool,
    replace: &[String],
) -> Result<usize, String> {
    copy_items_progress(paths, dest, cut, replace, &mut |_| {}, &|| false, &mut Vec::new())
}

#[tauri::command]
async fn delete_paths(paths: Vec<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        delete_items(&paths)?;
        if let Ok(mut stack) = undo_stack().lock() {
            stack.clear();
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

fn delete_items(paths: &[String]) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut buf: Vec<u16> = Vec::new();
    for p in paths {
        buf.extend(OsStr::new(p).encode_wide());
        buf.push(0);
    }
    buf.push(0);

    let mut op = SHFILEOPSTRUCTW {
        hwnd: std::ptr::null_mut(),
        wFunc: FO_DELETE as u32,
        pFrom: buf.as_ptr(),
        pTo: std::ptr::null(),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT) as u16,
        fAnyOperationsAborted: 0,
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: std::ptr::null(),
    };
    let code = unsafe { SHFileOperationW(&mut op) };
    if code != 0 {
        return Err(format!(
            "Не удалось удалить: код {code}. Возможно, файл занят другой программой."
        ));
    }
    if op.fAnyOperationsAborted != 0 {
        return Err("Удаление отменено системой".into());
    }
    Ok(())
}

#[tauri::command]
async fn rename_path(path: String, new_name: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let new_path = rename_item(&path, &new_name)?;
        push_undo(vec![UndoAction::Rename {
            from: path,
            to: new_path.clone(),
        }]);
        Ok(new_path)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn rename_item(path: &str, new_name: &str) -> Result<String, String> {
    let new_name = new_name.trim().to_string();
    if new_name.is_empty() {
        return Err("Имя не может быть пустым".into());
    }
    if new_name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
        return Err("Имя содержит недопустимые символы".into());
    }
    let src = PathBuf::from(path);
    let parent = src
        .parent()
        .ok_or_else(|| "Не удалось определить папку элемента".to_string())?;
    let target = parent.join(&new_name);
    if target.exists() && target != src {
        return Err("Элемент с таким именем уже существует".into());
    }
    fs::rename(&src, &target).map_err(|e| format!("Не удалось переименовать: {e}"))?;
    Ok(target.to_string_lossy().to_string())
}

#[tauri::command]
async fn create_dir(parent: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let created = make_dir(&parent)?;
        push_undo(vec![UndoAction::CreateDir {
            path: created.clone(),
        }]);
        Ok(created)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn make_dir(parent: &str) -> Result<String, String> {
    let base = PathBuf::from(trim_path(parent));
    if !base.is_dir() {
        return Err("Папка недоступна".into());
    }
    let target = join_unique(&base, OsStr::new("Новая папка"));
    fs::create_dir(&target).map_err(|e| format!("Не удалось создать папку: {e}"))?;
    Ok(target.to_string_lossy().to_string())
}

#[tauri::command]
async fn create_file(parent: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let created = make_file(&parent)?;
        push_undo(vec![UndoAction::CreateFile {
            path: created.clone(),
        }]);
        Ok(created)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn make_file(parent: &str) -> Result<String, String> {
    let base = PathBuf::from(trim_path(parent));
    if !base.is_dir() {
        return Err("Папка недоступна".into());
    }
    let target = join_unique(&base, OsStr::new("Новый файл.txt"));
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)
        .map_err(|e| format!("Не удалось создать файл: {e}"))?;
    Ok(target.to_string_lossy().to_string())
}

#[tauri::command]
async fn dir_usage(path: String) -> Result<(u64, u64), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let p = PathBuf::from(trim_path(&path));
        let mut root = p.clone();
        while !root.exists() {
            match root.parent() {
                Some(parent) => root = parent.to_path_buf(),
                None => break,
            }
        }
        let mut root_str = root.to_string_lossy().to_string();
        if root_str.len() == 2 {
            root_str.push('\\');
        }
        let wroot = wide_str(&root_str);
        let mut free_bytes: u64 = 0;
        let mut total_bytes: u64 = 0;
        let mut avail: u64 = 0;
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                wroot.as_ptr(),
                &mut avail,
                &mut total_bytes,
                &mut free_bytes,
            )
        };
        if ok == 0 {
            return Ok((0, 0));
        }
        Ok((free_bytes, total_bytes))
    })
    .await
    .map_err(|e| e.to_string())?
}

const DIR_SHELL: &str = r"Software\Classes\Directory\shell";
const DIR_BG_SHELL: &str = r"Software\Classes\Directory\Background\shell";
const DRIVE_SHELL: &str = r"Software\Classes\Drive\shell";

fn reg_create(root: HKEY, sub: &str) -> Result<HKEY, String> {
    let wsub = wide_str(sub);
    let mut key: HKEY = std::ptr::null_mut();
    let status = unsafe {
        RegCreateKeyExW(
            root,
            wsub.as_ptr(),
            0,
            std::ptr::null(),
            0,
            KEY_WRITE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        )
    };
    if status != 0 {
        return Err(format!("Не удалось создать ключ реестра «{sub}» (код {status})"));
    }
    Ok(key)
}

fn reg_set_sz(key: HKEY, name: Option<&str>, value: &str) -> Result<(), String> {
    let wname = name.map(wide_str);
    let wvalue = wide_str(value);
    let bytes: Vec<u8> = wvalue.iter().flat_map(|unit| unit.to_le_bytes()).collect();
    let status = unsafe {
        RegSetValueExW(
            key,
            wname
                .as_ref()
                .map(|v| v.as_ptr())
                .unwrap_or(std::ptr::null()),
            0,
            REG_SZ,
            bytes.as_ptr(),
            bytes.len() as u32,
        )
    };
    if status != 0 {
        return Err(format!("Не удалось записать значение в реестр (код {status})"));
    }
    Ok(())
}

fn reg_delete_value(root: HKEY, sub: &str, name: &str) {
    let wsub = wide_str(sub);
    let mut key: HKEY = std::ptr::null_mut();
    let status = unsafe { RegOpenKeyExW(root, wsub.as_ptr(), 0, KEY_WRITE, &mut key) };
    if status == 0 && !key.is_null() {
        let wname = wide_str(name);
        unsafe {
            RegDeleteValueW(key, wname.as_ptr());
            RegCloseKey(key);
        }
    }
}

fn reg_delete_tree(root: HKEY, sub: &str) {
    let wsub = wide_str(sub);
    unsafe {
        RegDeleteTreeW(root, wsub.as_ptr());
    }
}

fn register_verb(exe: &str, shell_root: &str, label: &str, argument: &str) -> Result<(), String> {
    let key_path = format!(r"{shell_root}\Flyre");
    let command_path = format!(r"{key_path}\command");

    let key = reg_create(HKEY_CURRENT_USER, &key_path)?;
    let result = reg_set_sz(key, None, label)
        .and_then(|_| reg_set_sz(key, Some("Icon"), &format!("{exe},0")));
    unsafe { RegCloseKey(key) };
    result?;

    let command = reg_create(HKEY_CURRENT_USER, &command_path)?;
    let result = reg_set_sz(command, None, &format!("\"{exe}\" \"{argument}\""));
    unsafe { RegCloseKey(command) };
    result
}

#[tauri::command]
fn is_default_manager() -> bool {
    let wsub = wide_str(DIR_SHELL);
    let wname = wide_str("");
    let mut buffer = [0u16; 128];
    let mut size = (buffer.len() * std::mem::size_of::<u16>()) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wsub.as_ptr(),
            wname.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr() as *mut core::ffi::c_void,
            &mut size,
        )
    };
    if status != 0 {
        return false;
    }
    let len = (size as usize / std::mem::size_of::<u16>()).saturating_sub(1);
    let value = String::from_utf16_lossy(&buffer[..len.min(buffer.len())]);
    value.trim_end_matches('\0') == "Flyre"
}

#[tauri::command]
fn set_default_manager(enabled: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.to_string_lossy().to_string();

    if enabled {
        register_verb(&exe, DIR_SHELL, "Открыть в Flyre", "%1")?;
        register_verb(&exe, DRIVE_SHELL, "Открыть в Flyre", "%1")?;
        register_verb(&exe, DIR_BG_SHELL, "Открыть в Flyre", "%V")?;

        for shell in [DIR_SHELL, DRIVE_SHELL] {
            let key = reg_create(HKEY_CURRENT_USER, shell)?;
            let result = reg_set_sz(key, None, "Flyre");
            unsafe { RegCloseKey(key) };
            result?;
        }
    } else {
        for shell in [DIR_SHELL, DRIVE_SHELL, DIR_BG_SHELL] {
            reg_delete_tree(HKEY_CURRENT_USER, &format!(r"{shell}\Flyre"));
        }
        reg_delete_value(HKEY_CURRENT_USER, DIR_SHELL, "");
        reg_delete_value(HKEY_CURRENT_USER, DRIVE_SHELL, "");
    }
    Ok(())
}

#[tauri::command]
fn open_new_window(path: Option<String>) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut command = std::process::Command::new(exe);
    if let Some(target) = path {
        let target = target.trim().to_string();
        if !target.is_empty() && Path::new(&target).is_dir() {
            command.arg(target);
        }
    }
    command.spawn().map_err(|e| e.to_string())?;
    Ok(())
}

static WATCH_GENERATION: AtomicU64 = AtomicU64::new(0);

struct WinHandle(HANDLE);
unsafe impl Send for WinHandle {}

#[tauri::command]
fn watch_dir(app: tauri::AppHandle, path: String) -> Result<(), String> {
    let generation = WATCH_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let path = trim_path(&path).to_string();
    let wide: Vec<u16> = OsStr::new(&path).encode_wide().chain(Some(0)).collect();

    unsafe {
        let handle = CreateFileW(
            wide.as_ptr(),
            FILE_LIST_DIRECTORY,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
            std::ptr::null_mut(),
        );
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            return Err("Папка недоступна для слежения".into());
        }
        let event = CreateEventW(std::ptr::null(), 1, 0, std::ptr::null());
        if event.is_null() {
            CloseHandle(handle);
            return Err("Не удалось создать событие слежения".into());
        }
        let handle = WinHandle(handle);
        let event = WinHandle(event);
        std::thread::spawn(move || watch_loop(app, handle, event, generation));
    }
    Ok(())
}

fn watch_loop(app: tauri::AppHandle, handle: WinHandle, event: WinHandle, generation: u64) {
    let handle = handle.0;
    let event = event.0;
    let filter = FILE_NOTIFY_CHANGE_FILE_NAME
        | FILE_NOTIFY_CHANGE_DIR_NAME
        | FILE_NOTIFY_CHANGE_LAST_WRITE
        | FILE_NOTIFY_CHANGE_SIZE
        | FILE_NOTIFY_CHANGE_CREATION;
    let mut buffer = vec![0u64; 8192];

    unsafe {
        'outer: loop {
            if WATCH_GENERATION.load(Ordering::SeqCst) != generation {
                break;
            }
            let mut overlapped: OVERLAPPED = std::mem::zeroed();
            overlapped.hEvent = event;
            let mut ignored = 0u32;
            let started = ReadDirectoryChangesW(
                handle,
                buffer.as_mut_ptr() as *mut c_void,
                (buffer.len() * std::mem::size_of::<u64>()) as u32,
                0,
                filter,
                &mut ignored,
                &mut overlapped,
                None,
            );
            if started == 0 {
                break;
            }

            let changed = loop {
                if WATCH_GENERATION.load(Ordering::SeqCst) != generation {
                    CancelIoEx(handle, &overlapped);
                    let mut done = 0u32;
                    GetOverlappedResult(handle, &overlapped, &mut done, 1);
                    break 'outer;
                }
                let wait = WaitForSingleObject(event, 150);
                if wait == WAIT_OBJECT_0 {
                    let mut done = 0u32;
                    let ok = GetOverlappedResult(handle, &overlapped, &mut done, 0) != 0;
                    ResetEvent(event);
                    break if ok { done > 0 } else { true };
                }
                if wait != WAIT_TIMEOUT {
                    break 'outer;
                }
            };

            if changed {
                let _ = app.emit("flyre://fs-change", ());
            }
        }
        CloseHandle(handle);
        CloseHandle(event);
    }
}

#[tauri::command]
fn startup_path() -> Option<String> {
    for arg in std::env::args().skip(1) {
        if arg.starts_with('-') {
            continue;
        }
        let path = PathBuf::from(&arg);
        if path.is_dir() {
            return Some(path.to_string_lossy().to_string());
        }
        if path.is_file() {
            if let Some(parent) = path.parent() {
                return Some(parent.to_string_lossy().to_string());
            }
        }
    }
    None
}

const ICON_SIZE: i32 = 32;

fn icon_data_url(path: &str) -> Option<String> {
    unsafe {
        let wpath = wide_str(path);
        let mut info: SHFILEINFOW = std::mem::zeroed();
        let res = SHGetFileInfoW(
            wpath.as_ptr(),
            0,
            &mut info,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if res == 0 || info.hIcon.is_null() {
            return None;
        }
        let icon = info.hIcon;

        let screen = GetDC(std::ptr::null_mut());
        let dc = CreateCompatibleDC(screen);
        let mask_dc = CreateCompatibleDC(screen);

        let mut bitmap_info: BITMAPINFO = std::mem::zeroed();
        bitmap_info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bitmap_info.bmiHeader.biWidth = ICON_SIZE;
        bitmap_info.bmiHeader.biHeight = -ICON_SIZE;
        bitmap_info.bmiHeader.biPlanes = 1;
        bitmap_info.bmiHeader.biBitCount = 32;
        bitmap_info.bmiHeader.biCompression = BI_RGB;

        let mut color_bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let color_bmp = CreateDIBSection(
            dc,
            &bitmap_info,
            DIB_RGB_COLORS,
            &mut color_bits,
            std::ptr::null_mut(),
            0,
        );
        let mut mask_bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let mask_bmp = CreateDIBSection(
            mask_dc,
            &bitmap_info,
            DIB_RGB_COLORS,
            &mut mask_bits,
            std::ptr::null_mut(),
            0,
        );

        let result = if color_bmp.is_null() || mask_bmp.is_null() {
            None
        } else {
            let old_color = SelectObject(dc, color_bmp);
            let old_mask = SelectObject(mask_dc, mask_bmp);

            DrawIconEx(
                dc,
                0,
                0,
                icon,
                ICON_SIZE,
                ICON_SIZE,
                0,
                std::ptr::null_mut(),
                DI_NORMAL,
            );
            DrawIconEx(
                mask_dc,
                0,
                0,
                icon,
                ICON_SIZE,
                ICON_SIZE,
                0,
                std::ptr::null_mut(),
                DI_MASK,
            );

            let count = (ICON_SIZE * ICON_SIZE) as usize;
            let color = std::slice::from_raw_parts(color_bits as *const u8, count * 4);
            let mask = std::slice::from_raw_parts(mask_bits as *const u8, count * 4);

            let has_alpha = color.chunks_exact(4).any(|pixel| pixel[3] != 0);
            let mut rgba = Vec::with_capacity(count * 4);
            for index in 0..count {
                let b = color[index * 4];
                let g = color[index * 4 + 1];
                let r = color[index * 4 + 2];
                let alpha = if has_alpha {
                    color[index * 4 + 3]
                } else if mask[index * 4] == 0 {
                    255
                } else {
                    0
                };
                rgba.extend_from_slice(&[r, g, b, alpha]);
            }

            SelectObject(dc, old_color);
            SelectObject(mask_dc, old_mask);

            let mut png_bytes: Vec<u8> = Vec::new();
            {
                let mut encoder =
                    png::Encoder::new(&mut png_bytes, ICON_SIZE as u32, ICON_SIZE as u32);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                if let Ok(mut writer) = encoder.write_header() {
                    let _ = writer.write_image_data(&rgba);
                }
            }

            if png_bytes.is_empty() {
                None
            } else {
                let encoded = base64::engine::general_purpose::STANDARD.encode(&png_bytes);
                Some(format!("data:image/png;base64,{encoded}"))
            }
        };

        DeleteObject(color_bmp);
        DeleteObject(mask_bmp);
        DeleteDC(dc);
        DeleteDC(mask_dc);
        ReleaseDC(std::ptr::null_mut(), screen);
        DestroyIcon(icon);
        result
    }
}

#[tauri::command]
async fn file_icons(paths: Vec<String>) -> Result<Vec<(String, String)>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut out: Vec<(String, String)> = Vec::new();
        for path in paths {
            if let Some(url) = icon_data_url(&path) {
                out.push((path, url));
            }
        }
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn main() {
    tauri::Builder::default()
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::DragDrop(drag) = event {
                match drag {
                    tauri::DragDropEvent::Enter { .. } => {
                        let _ = window.emit("flyre://drag-enter", ());
                    }
                    tauri::DragDropEvent::Leave => {
                        let _ = window.emit("flyre://drag-leave", ());
                    }
                    tauri::DragDropEvent::Drop { paths, position } => {
                        let list: Vec<String> = paths
                            .iter()
                            .map(|p| p.to_string_lossy().to_string())
                            .collect();
                        let _ = window.emit("flyre://drop", (list, position.x, position.y));
                    }
                    _ => {}
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            list_dir,
            list_drives,
            quick_folders,
            open_path,
            preview_file,
            open_with,
            show_properties,
            start_drag,
            reveal_path,
            copy_paths,
            find_conflicts,
            delete_paths,
            rename_path,
            create_dir,
            create_file,
            dir_usage,
            folder_stat,
            search_dir,
            file_icons,
            copy_text,
            clipboard_write_files,
            clipboard_read_files,
            cancel_copy,
            undo_last,
            is_elevated,
            relaunch_as_admin,
            is_default_manager,
            set_default_manager,
            startup_path,
            open_new_window,
            watch_dir
        ])
        .run(tauri::generate_context!())
        .expect("error while running Flyre");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    fn sandbox() -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("flyre-test-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn trims_trailing_separators() {
        assert_eq!(trim_path("C:\\Temp\\"), "C:\\Temp");
        assert_eq!(trim_path("C:\\"), "C:\\");
        assert_eq!(trim_path("  \"D:\\Games\"  "), "D:\\Games");
    }

    #[test]
    fn copies_file_and_numbers_conflicts() {
        let dir = sandbox();
        let src = dir.join("a.txt");
        fs::write(&src, "hello").unwrap();

        let copied = copy_items(&[src.to_string_lossy().to_string()], dir.to_str().unwrap(), false).unwrap();
        assert_eq!(copied, 1);
        assert!(dir.join("a (2).txt").exists());

        copy_items(&[src.to_string_lossy().to_string()], dir.to_str().unwrap(), false).unwrap();
        assert!(dir.join("a (3).txt").exists());
        assert_eq!(fs::read_to_string(dir.join("a (2).txt")).unwrap(), "hello");
    }

    #[test]
    fn creates_unique_files() {
        let dir = sandbox();
        let a = make_file(dir.to_str().unwrap()).unwrap();
        assert!(Path::new(&a).is_file());
        let b = make_file(dir.to_str().unwrap()).unwrap();
        assert_ne!(a, b);
        assert!(dir.join("Новый файл.txt").exists());
        assert!(dir.join("Новый файл (2).txt").exists());
    }

    #[test]
    fn detects_conflict_and_skips_or_replaces_file() {
        let dir = sandbox();
        let src_dir = dir.join("src");
        let dst_dir = dir.join("dst");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let src = src_dir.join("same.txt");
        let dst = dst_dir.join("same.txt");
        fs::write(&src, "new").unwrap();
        fs::write(&dst, "old").unwrap();
        let src_path = src.to_string_lossy().to_string();
        let dst_path = dst_dir.to_string_lossy().to_string();

        let conflicts = collect_conflicts(&[src_path.clone()], &dst_path).unwrap();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].name, "same.txt");
        assert_eq!(conflicts[0].source, src_path);
        assert!(!conflicts[0].is_dir);
        assert!(!conflicts[0].target_is_dir);

        let copied = copy_items_replace(&[src_path.clone()], &dst_path, false, &[]).unwrap();
        assert_eq!(copied, 0);
        assert_eq!(fs::read_to_string(&dst).unwrap(), "old");
        assert_eq!(fs::read_to_string(&src).unwrap(), "new");

        let copied =
            copy_items_replace(&[src_path.clone()], &dst_path, false, &[src_path.clone()]).unwrap();
        assert_eq!(copied, 1);
        assert_eq!(fs::read_to_string(&dst).unwrap(), "new");
        assert!(src.exists());
    }

    #[test]
    fn moving_conflict_respects_skip_and_replace() {
        let dir = sandbox();
        let src_dir = dir.join("src-move");
        let dst_dir = dir.join("dst-move");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let src = src_dir.join("report.txt");
        let dst = dst_dir.join("report.txt");
        fs::write(&src, "fresh").unwrap();
        fs::write(&dst, "old").unwrap();
        let src_path = src.to_string_lossy().to_string();
        let dst_path = dst_dir.to_string_lossy().to_string();

        let moved = copy_items_replace(&[src_path.clone()], &dst_path, true, &[]).unwrap();
        assert_eq!(moved, 0);
        assert!(src.exists());
        assert_eq!(fs::read_to_string(&src).unwrap(), "fresh");
        assert_eq!(fs::read_to_string(&dst).unwrap(), "old");

        let moved =
            copy_items_replace(&[src_path.clone()], &dst_path, true, &[src_path.clone()]).unwrap();
        assert_eq!(moved, 1);
        assert!(!src.exists());
        assert_eq!(fs::read_to_string(&dst).unwrap(), "fresh");
    }

    #[test]
    fn moving_into_same_folder_is_noop() {
        let dir = sandbox();
        let file = dir.join("stay.txt");
        fs::write(&file, "keep").unwrap();
        let path = file.to_string_lossy().to_string();

        assert!(collect_conflicts(&[path.clone()], dir.to_str().unwrap()).unwrap().is_empty());
        let moved = copy_items(&[path.clone()], dir.to_str().unwrap(), true).unwrap();
        assert_eq!(moved, 0);
        assert!(file.exists());
        assert_eq!(fs::read_to_string(&file).unwrap(), "keep");
        assert!(!dir.join("stay (2).txt").exists());
    }

    #[test]
    fn detects_and_replaces_directory_conflict() {
        let dir = sandbox();
        let src_dir = dir.join("src-dir");
        let dst_dir = dir.join("dst-dir");
        let src_pkg = src_dir.join("pkg");
        let dst_pkg = dst_dir.join("pkg");
        fs::create_dir_all(src_pkg.join("nested")).unwrap();
        fs::create_dir_all(&dst_pkg).unwrap();
        fs::write(src_pkg.join("nested").join("new.txt"), "new").unwrap();
        fs::write(dst_pkg.join("old.txt"), "old").unwrap();
        let src_path = src_pkg.to_string_lossy().to_string();
        let dst_path = dst_dir.to_string_lossy().to_string();

        let conflicts = collect_conflicts(&[src_path.clone()], &dst_path).unwrap();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].name, "pkg");
        assert!(conflicts[0].is_dir);
        assert!(conflicts[0].target_is_dir);

        let copied = copy_items_replace(&[src_path.clone()], &dst_path, false, &[]).unwrap();
        assert_eq!(copied, 0);
        assert!(dst_pkg.join("old.txt").exists());
        assert!(!dst_pkg.join("nested").exists());

        let copied =
            copy_items_replace(&[src_path.clone()], &dst_path, false, &[src_path.clone()]).unwrap();
        assert_eq!(copied, 1);
        assert!(!dst_pkg.join("old.txt").exists());
        assert_eq!(
            fs::read_to_string(dst_pkg.join("nested").join("new.txt")).unwrap(),
            "new"
        );
        assert!(src_pkg.join("nested").join("new.txt").exists());
    }

    #[test]
    fn detects_duplicate_names_inside_batch() {
        let dir = sandbox();
        let first_dir = dir.join("first");
        let second_dir = dir.join("second");
        let dst_dir = dir.join("batch-dst");
        fs::create_dir_all(&first_dir).unwrap();
        fs::create_dir_all(&second_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let first = first_dir.join("dup.txt");
        let second = second_dir.join("dup.txt");
        fs::write(&first, "one").unwrap();
        fs::write(&second, "two").unwrap();
        let first_path = first.to_string_lossy().to_string();
        let second_path = second.to_string_lossy().to_string();
        let dst_path = dst_dir.to_string_lossy().to_string();

        let conflicts = collect_conflicts(&[first_path.clone(), second_path.clone()], &dst_path)
            .unwrap();
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].source, second_path);

        let copied = copy_items_replace(
            &[first_path.clone(), second_path.clone()],
            &dst_path,
            false,
            &[],
        )
        .unwrap();
        assert_eq!(copied, 1);
        assert_eq!(fs::read_to_string(dst_dir.join("dup.txt")).unwrap(), "one");

        let dst_dir2 = dir.join("batch-dst-2");
        fs::create_dir_all(&dst_dir2).unwrap();
        let copied = copy_items_replace(
            &[first_path, second_path.clone()],
            dst_dir2.to_str().unwrap(),
            false,
            &[second_path],
        )
        .unwrap();
        assert_eq!(copied, 2);
        assert_eq!(fs::read_to_string(dst_dir2.join("dup.txt")).unwrap(), "two");
    }

    #[test]
    fn cut_moves_source() {
        let dir = sandbox();
        let src_dir = dir.join("src");
        let dst_dir = dir.join("dst");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let file = src_dir.join("move.me");
        fs::write(&file, "data").unwrap();

        let copied = copy_items(
            &[file.to_string_lossy().to_string()],
            dst_dir.to_str().unwrap(),
            true,
        )
        .unwrap();
        assert_eq!(copied, 1);
        assert!(!file.exists());
        assert!(dst_dir.join("move.me").exists());
    }

    #[test]
    fn copies_directory_recursively() {
        let dir = sandbox();
        let src = dir.join("tree");
        fs::create_dir_all(src.join("nested")).unwrap();
        fs::write(src.join("nested").join("deep.txt"), "deep").unwrap();

        copy_items(&[src.to_string_lossy().to_string()], dir.to_str().unwrap(), false).unwrap();
        let copy = dir.join("tree (2)");
        assert_eq!(
            fs::read_to_string(copy.join("nested").join("deep.txt")).unwrap(),
            "deep"
        );
    }

    #[test]
    fn refuses_copy_into_itself() {
        let dir = sandbox();
        let src = dir.join("self");
        fs::create_dir_all(src.join("inner")).unwrap();
        let err = copy_items(
            &[src.to_string_lossy().to_string()],
            src.join("inner").to_str().unwrap(),
            false,
        )
        .unwrap_err();
        assert!(err.contains("внутрь себя"));
    }

    #[test]
    fn renames_and_validates() {
        let dir = sandbox();
        let file = dir.join("old.txt");
        fs::write(&file, "x").unwrap();

        let new_path = rename_item(file.to_str().unwrap(), "new.txt").unwrap();
        assert!(Path::new(&new_path).exists());
        assert!(!file.exists());

        assert!(rename_item(&new_path, "bad/name").is_err());
        assert!(rename_item(&new_path, "   ").is_err());
        let blocker = dir.join("taken.txt");
        fs::write(&blocker, "").unwrap();
        assert!(rename_item(&new_path, "taken.txt").is_err());
    }

    #[test]
    fn dir_stat_counts_files_and_dirs() {
        let dir = sandbox();
        fs::write(dir.join("a.txt"), "12345").unwrap();
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("sub").join("b.txt"), "12").unwrap();

        let stat = dir_stat(&dir);
        assert_eq!(stat.files, 2);
        assert_eq!(stat.dirs, 1);
        assert_eq!(stat.size, 7);
    }

    #[test]
    fn deletes_to_recycle_bin() {
        let dir = sandbox();
        let file = dir.join("trash-me.txt");
        let folder = dir.join("trash-me-dir");
        fs::write(&file, "x").unwrap();
        fs::create_dir_all(folder.join("inner")).unwrap();

        delete_items(&[
            file.to_string_lossy().to_string(),
            folder.to_string_lossy().to_string(),
        ])
        .unwrap();

        assert!(!file.exists());
        assert!(!folder.exists());
    }

    #[test]
    fn searches_recursively() {
        let dir = sandbox();
        fs::create_dir_all(dir.join("deep").join("deeper")).unwrap();
        fs::write(dir.join("deep").join("deeper").join("target-file.txt"), "x").unwrap();
        fs::write(dir.join("other.txt"), "x").unwrap();

        let found = search_tree(&dir, "target", 100);
        assert_eq!(found.len(), 1);
        assert!(found[0].path.ends_with("target-file.txt"));
        assert!(!found[0].is_dir);

        let all = search_tree(&dir, "txt", 100);
        assert_eq!(all.len(), 2);

        assert!(search_tree(&dir, "   ", 100).is_empty());
    }

    #[test]
    fn copy_reports_progress_bytes() {
        let dir = sandbox();
        let src_dir = dir.join("src");
        let dst_dir = dir.join("dst");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let payload = vec![7u8; 300 * 1024];
        fs::write(src_dir.join("big.bin"), &payload).unwrap();

        let mut copied = 0u64;
        let mut on = |bytes: u64| copied += bytes;
        let count = copy_items_progress(
            &[src_dir.join("big.bin").to_string_lossy().to_string()],
            dst_dir.to_str().unwrap(),
            false,
            &[],
            &mut on,
            &|| false,
            &mut Vec::new(),
        )
        .unwrap();

        assert_eq!(count, 1);
        assert_eq!(copied, payload.len() as u64);
        assert!(dst_dir.join("big.bin").exists());
    }

    #[test]
    fn copy_can_be_cancelled() {
        let dir = sandbox();
        let src_dir = dir.join("src-cancel");
        let dst_dir = dir.join("dst-cancel");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        fs::write(src_dir.join("big.bin"), vec![1u8; 2 * 1024 * 1024]).unwrap();

        let err = copy_items_progress(
            &[src_dir.join("big.bin").to_string_lossy().to_string()],
            dst_dir.to_str().unwrap(),
            false,
            &[],
            &mut |_| {},
            &|| true,
            &mut Vec::new(),
        )
        .unwrap_err();
        assert_eq!(err, "Отменено");
        assert!(!dst_dir.join("big.bin").exists());
    }

    #[test]
    fn clipboard_roundtrip() {
        let dir = sandbox();
        let file = dir.join("clip.txt");
        fs::write(&file, "x").unwrap();
        let path = file.to_string_lossy().to_string();

        clipboard_write_files_sync(&[path.clone()], true).unwrap();
        let read = clipboard_read_files_sync();
        assert_eq!(read.paths, vec![path]);
        assert!(read.cut);

        clipboard_write_files_sync(&[file.to_string_lossy().to_string()], false).unwrap();
        let read = clipboard_read_files_sync();
        assert!(!read.cut);
    }

    #[test]
    fn registry_verb_roundtrip() {
        let root = r"Software\FlyreTest\Directory\shell";
        register_verb(r"C:\tmp\flyre.exe", root, "Открыть в Flyre", "%1").unwrap();

        let key = format!(r"{root}\Flyre\command");
        let wsub = wide_str(&key);
        let wname = wide_str("");
        let mut buffer = [0u16; 512];
        let mut size = (buffer.len() * 2) as u32;
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                wsub.as_ptr(),
                wname.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr() as *mut core::ffi::c_void,
                &mut size,
            )
        };
        assert_eq!(status, 0, "команда должна быть записана в реестр");
        let len = (size as usize / 2).saturating_sub(1);
        let value = String::from_utf16_lossy(&buffer[..len.min(buffer.len())]);
        assert!(value.contains("flyre.exe"));
        assert!(value.contains("%1"));

        reg_delete_tree(HKEY_CURRENT_USER, r"Software\FlyreTest");

        let mut size_after = (buffer.len() * 2) as u32;
        let status_after = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                wsub.as_ptr(),
                wname.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr() as *mut core::ffi::c_void,
                &mut size_after,
            )
        };
        assert_ne!(status_after, 0, "ключ должен быть удалён");
    }

    #[test]
    fn default_manager_toggle() {
        assert!(set_default_manager(true).is_ok());
        assert!(is_default_manager(), "после включения действие по умолчанию — Flyre");
        assert!(set_default_manager(false).is_ok());
        assert!(!is_default_manager(), "после выключения действие по умолчанию сброшено");
    }

    #[test]
    fn undo_rename_and_copy_and_move() {
        let dir = sandbox();

        let file = dir.join("before.txt");
        fs::write(&file, "x").unwrap();
        let renamed = dir.join("after.txt");
        fs::rename(&file, &renamed).unwrap();
        apply_undo(UndoAction::Rename {
            from: file.to_string_lossy().to_string(),
            to: renamed.to_string_lossy().to_string(),
        })
        .unwrap();
        assert!(file.exists());
        assert!(!renamed.exists());

        let copy_dir = dir.join("copies");
        fs::create_dir_all(&copy_dir).unwrap();
        let copy = copy_dir.join("copy.txt");
        fs::write(&copy, "y").unwrap();
        apply_undo(UndoAction::Copy {
            created: copy.to_string_lossy().to_string(),
        })
        .unwrap();
        assert!(!copy.exists());

        let moved = copy_dir.join("moved.txt");
        fs::write(&moved, "z").unwrap();
        let move_back = dir.join("moved-back.txt");
        apply_undo(UndoAction::Move {
            from: move_back.to_string_lossy().to_string(),
            to: moved.to_string_lossy().to_string(),
        })
        .unwrap();
        assert!(!moved.exists());
        assert!(move_back.exists());

        let created_dir = dir.join("new-folder");
        fs::create_dir_all(&created_dir).unwrap();
        apply_undo(UndoAction::CreateDir {
            path: created_dir.to_string_lossy().to_string(),
        })
        .unwrap();
        assert!(!created_dir.exists());

        let created_file = make_file(dir.to_str().unwrap()).unwrap();
        assert!(Path::new(&created_file).is_file());
        apply_undo(UndoAction::CreateFile {
            path: created_file.clone(),
        })
        .unwrap();
        assert!(!Path::new(&created_file).exists());
    }

    #[test]
    fn creates_unique_folder_names() {        let dir = sandbox();
        let first = make_dir(dir.to_str().unwrap()).unwrap();
        let second = make_dir(dir.to_str().unwrap()).unwrap();
        assert!(Path::new(&first).is_dir());
        assert!(Path::new(&second).is_dir());
        assert_ne!(first, second);
        assert!(second.ends_with("Новая папка (2)"));
    }
}
