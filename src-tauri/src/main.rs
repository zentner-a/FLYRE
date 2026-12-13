#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;
use windows_sys::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
};
use windows_sys::Win32::UI::Shell::{
    ShellExecuteW, SHFileOperationW, SHFILEOPSTRUCTW, FO_DELETE, FOF_ALLOWUNDO,
    FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT,
};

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

fn copy_recursive(src: &Path, dst: &Path) -> io::Result<()> {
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
            copy_recursive(&item.path(), &child_dst)?;
        }
    } else {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dst)?;
    }
    Ok(())
}

#[tauri::command]
async fn list_dir(path: String, show_hidden: bool) -> Result<Listing, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let path = trim_path(&path);
        let base = PathBuf::from(&path);
        let mut entries: Vec<Entry> = Vec::new();

        let read = fs::read_dir(&base)
            .map_err(|e| format!("Не удалось открыть «{path}»: {e}"))?;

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
    .map_err(|e| e.to_string())?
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
    tauri::async_runtime::spawn_blocking(move || {
        let wpath = wide_str(&path);
        let op = wide_str("open");
        let res = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                wpath.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
            )
        };
        if res as isize <= 32 {
            return Err(format!("Не удалось открыть «{path}»"));
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn reveal_path(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        std::process::Command::new("explorer.exe")
            .arg(format!("/select,{path}"))
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn copy_paths(paths: Vec<String>, dest: String, cut: bool) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || copy_items(&paths, &dest, cut))
        .await
        .map_err(|e| e.to_string())?
}

fn copy_items(paths: &[String], dest: &str, cut: bool) -> Result<usize, String> {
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
        let target = join_unique(&dest_dir, &name);
        let result = if cut {
            fs::rename(&src, &target).or_else(|_| {
                copy_recursive(&src, &target)?;
                if src.is_dir() {
                    fs::remove_dir_all(&src)
                } else {
                    fs::remove_file(&src)
                }
            })
        } else {
            copy_recursive(&src, &target)
        };
        match result {
            Ok(_) => done += 1,
            Err(e) => return Err(format!("Ошибка при обработке «{}»: {e}", src.display())),
        }
    }
    Ok(done)
}

#[tauri::command]
async fn delete_paths(paths: Vec<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || delete_items(&paths))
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
    tauri::async_runtime::spawn_blocking(move || rename_item(&path, &new_name))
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
    tauri::async_runtime::spawn_blocking(move || make_dir(&parent))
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

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_dir,
            list_drives,
            quick_folders,
            open_path,
            reveal_path,
            copy_paths,
            delete_paths,
            rename_path,
            create_dir,
            dir_usage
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
    fn creates_unique_folder_names() {        let dir = sandbox();
        let first = make_dir(dir.to_str().unwrap()).unwrap();
        let second = make_dir(dir.to_str().unwrap()).unwrap();
        assert!(Path::new(&first).is_dir());
        assert!(Path::new(&second).is_dir());
        assert_ne!(first, second);
        assert!(second.ends_with("Новая папка (2)"));
    }
}
