const { invoke } = window.__TAURI__.core;

const SVG = {
  back: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 18l-6-6 6-6"/></svg>',
  forward: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6l6 6-6 6"/></svg>',
  up: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 19V5M5 12l7-7 7 7"/></svg>',
  refresh: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-3-6.7"/><path d="M21 4v5h-5"/></svg>',
  eye: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 12s3.5-6.5 10-6.5S22 12 22 12s-3.5 6.5-10 6.5S2 12 2 12z"/><circle cx="12" cy="12" r="2.6"/></svg>',
  newFolder: '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h3.6l2 2H19a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M12 11v6M9 14h6"/></svg>',
  trash: '<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h16M9 7V5h6v2M6 7l1 13h10l1-13"/><path d="M10 11v6M14 11v6"/></svg>',
  drive: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="3" y="6" width="18" height="12" rx="2"/><path d="M7 15h.01"/></svg>',
  folder: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h6a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>',
  desktop: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/></svg>',
  doc: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M6 3h8l4 4v14H6z"/><path d="M14 3v4h4"/></svg>',
  down: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M12 4v10m0 0l4-4m-4 4l-4-4"/><path d="M4 18h16"/></svg>',
  pic: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="8.5" cy="9.5" r="1.5"/><path d="M21 16l-5-5-6 6"/></svg>',
  music: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/></svg>',
  video: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="3" y="5" width="13" height="14" rx="2"/><path d="M16 9l5-3v12l-5-3z"/></svg>',
  home: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M4 11l8-7 8 7v9H4z"/><path d="M10 20v-6h4v6"/></svg>',
  disk: '<svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.4"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M7 15h.01M11 15h.01"/></svg>',
  plus: '<svg width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="square"><path d="M7 1.5v11M1.5 7h11"/></svg>',
  cross: '<svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="square"><path d="M1.2 1.2l7.6 7.6M8.8 1.2l-7.6 7.6"/></svg>',
  preview: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16"/><path d="M15 4v16"/></svg>',
};

const CATEGORY = {
  img: ["png", "jpg", "jpeg", "gif", "bmp", "webp", "svg", "ico", "heic", "tiff", "psd"],
  vid: ["mp4", "mkv", "avi", "mov", "wmv", "webm", "flv", "m4v"],
  aud: ["mp3", "wav", "flac", "ogg", "m4a", "aac", "wma", "opus"],
  arc: ["zip", "rar", "7z", "tar", "gz", "bz2", "xz", "iso"],
  doc: ["doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "rtf", "csv"],
  pdf: ["pdf"],
  code: ["js", "ts", "jsx", "tsx", "html", "css", "scss", "json", "xml", "rs", "py", "go", "java", "c", "cpp", "h", "cs", "php", "sh", "ps1", "bat", "sql", "yml", "yaml", "toml"],
  exe: ["exe", "msi", "dll", "sys", "com"],
  txt: ["txt", "md", "log", "ini", "cfg", "conf"],
};

const ICON_EXT = new Set([
  "exe",
  "lnk",
  "msi",
  "ico",
  "url",
  "com",
  "bat",
  "cmd",
  "scr",
  "appx",
  "msix",
]);

const state = {
  path: "",
  parent: null,
  entries: [],
  sortKey: "name",
  sortDir: 1,
  selected: new Set(),
  lastIndex: -1,
  clipboard: null,
  showHidden: false,
  filter: "",
  history: [],
  histIndex: -1,
  loading: false,
  lastClickPath: null,
  lastClickTime: 0,
  sizes: new Map(),
  sizeQueue: [],
  sizeActive: 0,
  elevated: false,
  isDefault: false,
  tabs: [{ path: "", history: [], histIndex: -1, filter: "" }],
  activeTab: 0,
  settings: {
    showHidden: false,
    folderSizes: true,
    confirmDelete: true,
    theme: "dark",
    preview: false,
    quickFolders: [],
  },
  icons: new Map(),
  search: { query: "", active: false, results: [], generation: 0 },
};

let pointerDrag = null;
let marquee = null;
let searchTimer = null;
let fsRefreshTimer = null;

const el = {
  sidebar: document.getElementById("sidebar"),
  driveSummary: document.getElementById("driveSummary"),
  list: document.getElementById("list"),
  listHead: document.getElementById("listHead"),
  pathInput: document.getElementById("pathInput"),
  searchInput: document.getElementById("searchInput"),
  btnBack: document.getElementById("btnBack"),
  btnForward: document.getElementById("btnForward"),
  btnUp: document.getElementById("btnUp"),
  btnRefresh: document.getElementById("btnRefresh"),
  btnHidden: document.getElementById("btnHidden"),
  btnPreview: document.getElementById("btnPreview"),
  preview: document.getElementById("preview"),
  previewBody: document.getElementById("previewBody"),
  btnClosePreview: document.getElementById("btnClosePreview"),
  btnNewFolder: document.getElementById("btnNewFolder"),
  btnDelete: document.getElementById("btnDelete"),
  statusCount: document.getElementById("statusCount"),
  statusSelection: document.getElementById("statusSelection"),
  statusDisk: document.getElementById("statusDisk"),
  statusAdmin: document.getElementById("statusAdmin"),
  menu: document.getElementById("menu"),
  marquee: document.getElementById("marquee"),
  overlay: document.getElementById("overlay"),
  settingsOverlay: document.getElementById("settingsOverlay"),
  setHidden: document.getElementById("setHidden"),
  setSizes: document.getElementById("setSizes"),
  setConfirm: document.getElementById("setConfirm"),
  setTheme: document.getElementById("setTheme"),
  settingsClose: document.getElementById("settingsClose"),
  tabsList: document.getElementById("tabsList"),
  btnNewTab: document.getElementById("btnNewTab"),
  dropOverlay: document.getElementById("dropOverlay"),
  dropOverlayLabel: document.getElementById("dropOverlayLabel"),
  progress: document.getElementById("progress"),
  progressFill: document.getElementById("progressFill"),
  progressText: document.getElementById("progressText"),
  btnCancelCopy: document.getElementById("btnCancelCopy"),
  dialogTitle: document.getElementById("dialogTitle"),
  dialogText: document.getElementById("dialogText"),
  dialogOk: document.getElementById("dialogOk"),
  dialogCancel: document.getElementById("dialogCancel"),
  conflictOverlay: document.getElementById("conflictOverlay"),
  conflictTitle: document.getElementById("conflictTitle"),
  conflictText: document.getElementById("conflictText"),
  conflictApplyAllWrap: document.getElementById("conflictApplyAllWrap"),
  conflictApplyAll: document.getElementById("conflictApplyAll"),
  conflictCancel: document.getElementById("conflictCancel"),
  conflictSkip: document.getElementById("conflictSkip"),
  conflictReplace: document.getElementById("conflictReplace"),
  toast: document.getElementById("toast"),
};

/* ---------- helpers ---------- */

function category(ext) {
  for (const key of Object.keys(CATEGORY)) {
    if (CATEGORY[key].includes(ext)) return key;
  }
  return "";
}

function formatSize(bytes) {
  if (!bytes) return "0 Б";
  const units = ["Б", "КБ", "МБ", "ГБ", "ТБ"];
  let value = bytes;
  let i = 0;
  while (value >= 1024 && i < units.length - 1) {
    value /= 1024;
    i++;
  }
  const digits = value >= 100 || i === 0 ? 0 : 1;
  return `${value.toFixed(digits).replace(".", ",")} ${units[i]}`;
}

function formatDate(ms) {
  if (!ms) return "";
  const d = new Date(ms);
  const date = d.toLocaleDateString("ru-RU", { day: "2-digit", month: "2-digit", year: "numeric" });
  const time = d.toLocaleTimeString("ru-RU", { hour: "2-digit", minute: "2-digit" });
  return `${date} ${time}`;
}

function basename(p) {
  return p.replace(/[\\/]+$/, "").split(/[\\/]/).pop() || p;
}

let toastTimer = null;
function toast(message) {
  el.toast.textContent = message;
  el.toast.classList.remove("hidden");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.toast.classList.add("hidden"), 4200);
}

function confirmDialog(title, text, okLabel = "Удалить") {
  return new Promise((resolve) => {
    el.dialogTitle.textContent = title;
    el.dialogText.textContent = text;
    el.dialogOk.textContent = okLabel;
    el.overlay.classList.remove("hidden");

    const done = (value) => {
      el.overlay.classList.add("hidden");
      el.dialogOk.onclick = null;
      el.dialogCancel.onclick = null;
      el.overlay.onclick = null;
      resolve(value);
    };
    el.dialogOk.onclick = () => done(true);
    el.dialogCancel.onclick = () => done(false);
    el.overlay.onclick = (e) => {
      if (e.target === el.overlay) done(false);
    };
  });
}

function conflictDialog(info, remaining, dest) {
  return new Promise((resolve) => {
    const existingKind = info.target_is_dir ? "папка" : "файл";
    el.conflictTitle.textContent = info.target_is_dir ? "Папка уже существует" : "Файл уже существует";
    let question;
    if (info.target_is_dir && info.is_dir) {
      question = "Заменить её содержимое?";
    } else if (!info.target_is_dir && !info.is_dir) {
      question = "Заменить его?";
    } else if (info.is_dir) {
      question = "Заменить его папкой?";
    } else {
      question = "Заменить её файлом?";
    }
    el.conflictText.textContent = `В папке «${basename(dest)}» уже существует ${existingKind} «${info.name}». ${question}`;
    const showApplyAll = remaining > 0;
    el.conflictApplyAllWrap.classList.toggle("hidden", !showApplyAll);
    el.conflictApplyAll.checked = false;
    el.conflictOverlay.classList.remove("hidden");

    const done = (value) => {
      el.conflictOverlay.classList.add("hidden");
      el.conflictReplace.onclick = null;
      el.conflictSkip.onclick = null;
      el.conflictCancel.onclick = null;
      el.conflictOverlay.onclick = null;
      resolve(value);
    };
    el.conflictReplace.onclick = () =>
      done({ action: "replace", all: showApplyAll && el.conflictApplyAll.checked });
    el.conflictSkip.onclick = () =>
      done({ action: "skip", all: showApplyAll && el.conflictApplyAll.checked });
    el.conflictCancel.onclick = () => done({ action: "cancel" });
    el.conflictOverlay.onclick = (e) => {
      if (e.target === el.conflictOverlay) done({ action: "cancel" });
    };
  });
}

async function resolveConflicts(paths, dest) {
  const conflicts = await invoke("find_conflicts", { paths, dest });
  if (!conflicts.length) return [];
  const replace = [];
  let applyAll = null;
  for (let i = 0; i < conflicts.length; i++) {
    const info = conflicts[i];
    if (applyAll === "replace") {
      replace.push(info.source);
      continue;
    }
    if (applyAll === "skip") continue;
    const answer = await conflictDialog(info, conflicts.length - i - 1, dest);
    if (answer.action === "cancel") return null;
    if (answer.action === "replace") replace.push(info.source);
    if (answer.all) applyAll = answer.action;
  }
  return replace;
}

function entryByPath(p) {
  return state.entries.find((e) => e.path === p);
}

function folderSize(path) {
  const stat = state.sizes.get(path);
  return stat && typeof stat.size === "number" ? stat.size : null;
}

const SIZE_CONCURRENCY = 3;
const SIZE_MAX_PER_RENDER = 300;
let sizeGeneration = 0;
const sizeInFlight = new Set();

function scheduleFolderSizes(items) {
  if (!state.settings.folderSizes) return;
  const gen = sizeGeneration;
  let queued = 0;
  for (const entry of items) {
    if (queued >= SIZE_MAX_PER_RENDER) break;
    if (!entry.is_dir || entry.is_link) continue;
    if (state.sizes.has(entry.path) || sizeInFlight.has(entry.path)) continue;
    if (state.sizeQueue.some((job) => job.path === entry.path)) continue;
    state.sizeQueue.push({ path: entry.path, gen });
    queued++;
  }
  pumpSizeQueue();
}

function pumpSizeQueue() {
  while (state.sizeActive < SIZE_CONCURRENCY && state.sizeQueue.length) {
    const job = state.sizeQueue.shift();
    if (state.sizes.has(job.path) || sizeInFlight.has(job.path)) continue;
    state.sizeActive++;
    sizeInFlight.add(job.path);
    invoke("folder_stat", { path: job.path })
      .then((stat) => {
        if (job.gen === sizeGeneration) state.sizes.set(job.path, stat);
      })
      .catch(() => {
        if (job.gen === sizeGeneration) state.sizes.set(job.path, null);
      })
      .finally(() => {
        state.sizeActive--;
        sizeInFlight.delete(job.path);
        updateSizeCell(job.path);
        pumpSizeQueue();
      });
  }
}

function updateSizeCell(path) {
  const rows = el.list.querySelectorAll(".row");
  for (const row of rows) {
    if (row.dataset.path !== path) continue;
    const cell = row.querySelector(".cell-size");
    if (!cell) return;
    const stat = state.sizes.get(path);
    if (!stat) {
      cell.textContent = "—";
      return;
    }
    cell.textContent = formatSize(stat.size);
    cell.title = `${stat.files} файлов, ${stat.dirs} папок`;
    return;
  }
}

function visibleEntries() {
  if (state.search.active) return state.search.results;
  let items = state.entries;
  if (state.filter) {
    const q = state.filter.toLowerCase();
    items = items.filter((e) => e.name.toLowerCase().includes(q));
  }
  const key = state.sortKey;
  const dir = state.sortDir;
  return [...items].sort((a, b) => {
    if (a.is_dir !== b.is_dir) return a.is_dir ? -1 : 1;
    if (key === "size") {
      const sa = a.is_dir ? folderSize(a.path) ?? 0 : a.size;
      const sb = b.is_dir ? folderSize(b.path) ?? 0 : b.size;
      return (sa - sb || a.name.localeCompare(b.name, "ru")) * dir;
    }
    if (key === "modified") return ((a.modified || 0) - (b.modified || 0)) * dir;
    if (key === "ext") {
      const ea = a.is_dir ? "" : a.ext;
      const eb = b.is_dir ? "" : b.ext;
      return ea.localeCompare(eb, "ru") * dir || a.name.localeCompare(b.name, "ru") * dir;
    }
    return a.name.localeCompare(b.name, "ru", { numeric: true }) * dir;
  });
}

/* ---------- sidebar ---------- */

function sideItem(icon, name, meta, path, extraClass = "") {
  const btn = document.createElement("button");
  btn.className = `side-item ${extraClass}`;
  btn.dataset.path = path;
  btn.innerHTML = `${SVG[icon] || SVG.folder}<span class="side-name"></span><span class="side-meta"></span>`;
  btn.querySelector(".side-name").textContent = name;
  btn.querySelector(".side-meta").textContent = meta;
  btn.addEventListener("click", () => navigate(path));
  return btn;
}

function renderSidebar(drives, folders) {
  el.sidebar.innerHTML = "";

  const driveTitle = document.createElement("div");
  driveTitle.className = "side-title";
  driveTitle.textContent = "Диски";
  el.sidebar.appendChild(driveTitle);

  drives.forEach((d) => {
    el.sidebar.appendChild(driveItem(d));
  });

  const custom = (state.settings.quickFolders || []).filter(
    (item) => !folders.some((f) => samePath(f.path, item.path))
  );

  if (folders.length || custom.length) {
    const t = document.createElement("div");
    t.className = "side-title";
    t.textContent = "Быстрый доступ";
    el.sidebar.appendChild(t);
    const iconMap = {
      desktop: "desktop",
      doc: "doc",
      down: "down",
      pic: "pic",
      music: "music",
      video: "video",
      home: "home",
    };
    folders.forEach((f) => {
      el.sidebar.appendChild(sideItem(iconMap[f.icon] || "folder", f.name, "", f.path, "quick"));
    });
    custom.forEach((f) => {
      el.sidebar.appendChild(quickItem(f));
    });
  }

  markActiveSidebar();
}

function samePath(a, b) {
  return (a || "").replace(/[\\/]+$/, "").toLowerCase() ===
    (b || "").replace(/[\\/]+$/, "").toLowerCase();
}

function driveItem(d) {
  const btn = document.createElement("button");
  btn.className = "side-item with-bar";
  btn.dataset.path = d.path;
  const used = d.total ? Math.min(1, Math.max(0, (d.total - d.free) / d.total)) : 0;
  const level = used >= 0.9 ? "full" : used >= 0.75 ? "warn" : "";
  btn.innerHTML =
    `<span class="side-row">${SVG.drive}<span class="side-name"></span><span class="side-meta"></span></span>` +
    `<span class="side-bar"><span class="side-bar-fill ${level}" style="width:${(used * 100).toFixed(1)}%"></span></span>`;
  btn.querySelector(".side-name").textContent = d.name;
  btn.querySelector(".side-meta").textContent = d.total ? formatSize(d.free) : "";
  btn.title = d.total
    ? `${d.name}: занято ${formatSize(d.total - d.free)} из ${formatSize(d.total)} (свободно ${formatSize(d.free)})`
    : d.name;
  btn.addEventListener("click", () => navigate(d.path));
  return btn;
}

function quickItem(folder) {
  const btn = document.createElement("button");
  btn.className = "side-item quick custom";
  btn.dataset.path = folder.path;
  btn.innerHTML =
    `${SVG.folder}<span class="side-name"></span><span class="side-remove" role="button" title="Убрать из быстрого доступа"></span>`;
  btn.querySelector(".side-name").textContent = folder.name;
  btn.title = folder.path;
  btn.addEventListener("click", () => navigate(folder.path));
  const remove = btn.querySelector(".side-remove");
  remove.innerHTML = SVG.cross;
  remove.addEventListener("click", (e) => {
    e.stopPropagation();
    removeQuickFolder(folder.path);
  });
  return btn;
}

function addQuickFolder(path) {
  if (!path) return;
  const list = state.settings.quickFolders || [];
  if (list.some((item) => samePath(item.path, path))) {
    toast("Папка уже в быстром доступе");
    return;
  }
  list.push({ name: basename(path), path });
  state.settings.quickFolders = list;
  saveSettings();
  reloadSidebar();
  toast(`Добавлено в быстрый доступ: ${basename(path)}`);
}

function removeQuickFolder(path) {
  const list = state.settings.quickFolders || [];
  state.settings.quickFolders = list.filter((item) => !samePath(item.path, path));
  saveSettings();
  reloadSidebar();
}

async function reloadSidebar() {
  try {
    const [drives, folders] = await Promise.all([invoke("list_drives"), invoke("quick_folders")]);
    state.drives = drives;
    renderSidebar(drives, folders);
  } catch (e) {
    toast(String(e));
  }
}

function markActiveSidebar() {
  [...el.sidebar.querySelectorAll(".side-item")].forEach((node) => {
    const p = (node.dataset.path || "").toLowerCase();
    node.classList.toggle("active", !!state.path && p === state.path.toLowerCase());
  });
}

/* ---------- rendering ---------- */

function buildRow(entry) {
  const row = document.createElement("div");
  row.className = "row";
  row.dataset.path = entry.path;
  row.title = entry.path;
  if (state.selected.has(entry.path)) row.classList.add("selected");
  if (state.clipboard && state.clipboard.mode === "cut" && state.clipboard.paths.includes(entry.path)) {
    row.classList.add("cut");
  }

  const nameCell = document.createElement("div");
  nameCell.className = "cell cell-name";
  const icon = document.createElement("div");
  if (entry.is_dir) {
    icon.className = "ficon dir";
    icon.innerHTML = '<svg width="19" height="19" viewBox="0 0 24 24"><path d="M3 7.2A2.2 2.2 0 0 1 5.2 5h3.3c.6 0 1.2.25 1.6.7L11.4 7H19a2 2 0 0 1 2 2v1H3z" fill="#5b8dff"/><path d="M3 9.4h18v7.4a2.2 2.2 0 0 1-2.2 2.2H5.2A2.2 2.2 0 0 1 3 16.8z" fill="#8ab0ff"/></svg>';
  } else {
    const cached = state.icons.get(entry.path);
    if (cached) {
      icon.className = "ficon app-icon";
      const img = document.createElement("img");
      img.src = cached;
      img.alt = "";
      icon.appendChild(img);
    } else {
      const cat = category(entry.ext);
      icon.className = `ficon ${cat ? "t-" + cat : "t-file"}`;
      icon.textContent = entry.ext ? entry.ext.slice(0, 3).toUpperCase() : "";
    }
  }
  const label = document.createElement("span");
  label.className = "name-text";
  label.textContent = entry.name;
  nameCell.append(icon, label);

  if (entry.hidden) {
    const mark = document.createElement("span");
    mark.className = "hidden-mark";
    mark.textContent = "скрытый";
    nameCell.appendChild(mark);
  }

  const sizeCell = document.createElement("div");
  sizeCell.className = "cell cell-num cell-size";
  if (entry.is_dir) {
    if (entry.is_link || !state.settings.folderSizes) {
      sizeCell.textContent = "—";
    } else if (!state.sizes.has(entry.path)) {
      sizeCell.textContent = "…";
    } else {
      const stat = state.sizes.get(entry.path);
      sizeCell.textContent = stat ? formatSize(stat.size) : "—";
      if (stat) sizeCell.title = `${stat.files} файлов, ${stat.dirs} папок`;
    }
  } else {
    sizeCell.textContent = formatSize(entry.size);
  }

  const typeCell = document.createElement("div");
  typeCell.className = "cell cell-type";
  typeCell.textContent = entry.is_dir ? "Папка" : entry.ext ? entry.ext.toUpperCase() : "Файл";

  const dateCell = document.createElement("div");
  dateCell.className = "cell cell-num";
  dateCell.textContent = formatDate(entry.modified);

  row.append(nameCell, sizeCell, typeCell, dateCell);

  row.addEventListener("mousedown", (e) => {
    if (e.button === 2) {
      if (!state.selected.has(entry.path)) {
        state.selected = new Set([entry.path]);
        applySelection();
      }
      return;
    }
    if (e.button !== 0) return;
    const now = Date.now();
    const isSecondClick =
      !e.ctrlKey && !e.shiftKey && state.lastClickPath === entry.path && now - state.lastClickTime < 500;

    const idx = visibleEntries().findIndex((x) => x.path === entry.path);
    if (e.ctrlKey || e.metaKey) {
      state.selected.has(entry.path)
        ? state.selected.delete(entry.path)
        : state.selected.add(entry.path);
    } else if (e.shiftKey && state.lastIndex >= 0) {
      const items = visibleEntries();
      const [a, b] = [state.lastIndex, idx].sort((x, y) => x - y);
      for (let i = a; i <= b; i++) state.selected.add(items[i].path);
    } else {
      state.selected = new Set([entry.path]);
      state.lastIndex = idx;
    }
    applySelection();

    if (isSecondClick) {
      state.lastClickPath = null;
      state.lastClickTime = 0;
      openEntry(entry);
      return;
    }
    state.lastClickPath = entry.path;
    state.lastClickTime = now;
  });

  row.addEventListener("contextmenu", (e) => {
    e.preventDefault();
    openContextMenu(e.clientX, e.clientY, entry);
  });

  return row;
}

function requestIcons(items) {
  const need = [];
  for (const entry of items) {
    if (entry.is_dir || entry.is_link) continue;
    if (!ICON_EXT.has(entry.ext)) continue;
    if (state.icons.has(entry.path)) continue;
    need.push(entry.path);
    if (need.length >= 200) break;
  }
  if (!need.length) return;
  invoke("file_icons", { paths: need })
    .then((list) => {
      for (const [path, url] of list) {
        state.icons.set(path, url);
        applyIcon(path);
      }
    })
    .catch(() => {});
}

function applyIcon(path) {
  const url = state.icons.get(path);
  if (!url) return;
  for (const row of el.list.querySelectorAll(".row")) {
    if (row.dataset.path !== path) continue;
    const cell = row.querySelector(".ficon");
    if (!cell) return;
    cell.className = "ficon app-icon";
    cell.textContent = "";
    const img = document.createElement("img");
    img.src = url;
    img.alt = "";
    cell.appendChild(img);
    return;
  }
}

function renderList() {
  const items = visibleEntries();
  el.list.innerHTML = "";

  if (!items.length) {
    const empty = document.createElement("div");
    empty.className = "empty";
    empty.innerHTML = state.filter
      ? `<div>Ничего не найдено</div><div class="hidden-mark">по запросу «${state.filter}»</div>`
      : "<div>Папка пуста</div>";
    el.list.appendChild(empty);
  } else {
    const frag = document.createDocumentFragment();
    items.forEach((entry) => frag.appendChild(buildRow(entry)));
    el.list.appendChild(frag);
  }

  scheduleFolderSizes(state.search.active ? [] : items);
  requestIcons(items);
  renderSortHead();
  updateStatus();
}

function applySelection(light = false) {
  const cutSet =
    state.clipboard && state.clipboard.mode === "cut" ? new Set(state.clipboard.paths) : null;
  [...el.list.querySelectorAll(".row")].forEach((row) => {
    row.classList.toggle("selected", state.selected.has(row.dataset.path));
    row.classList.toggle("cut", !!cutSet && cutSet.has(row.dataset.path));
  });
  updateStatus();
  if (!light) updatePreview();
}

/* ---------- предпросмотр ---------- */

let previewToken = 0;

function setPreviewVisible(visible) {
  state.settings.preview = !!visible;
  el.preview.classList.toggle("hidden", !state.settings.preview);
  el.btnPreview.classList.toggle("on", state.settings.preview);
  saveSettings();
  updatePreview();
}

function togglePreview() {
  setPreviewVisible(!state.settings.preview);
}

function previewMetaRow(key, value) {
  const row = document.createElement("div");
  row.className = "preview-meta-row";
  const k = document.createElement("span");
  k.className = "preview-meta-key";
  k.textContent = key;
  const v = document.createElement("span");
  v.className = "preview-meta-value";
  v.textContent = value;
  row.append(k, v);
  return row;
}

function renderPreview(entry, data) {
  el.previewBody.innerHTML = "";

  const name = document.createElement("div");
  name.className = "preview-name";
  name.textContent = entry.name;
  el.previewBody.appendChild(name);

  if (data && data.kind === "image") {
    const img = document.createElement("img");
    img.className = "preview-image";
    img.alt = entry.name;
    img.src = `data:${data.mime};base64,${data.data}`;
    el.previewBody.appendChild(img);
  } else if (data && data.kind === "text") {
    const pre = document.createElement("pre");
    pre.className = "preview-text";
    pre.textContent = data.data;
    el.previewBody.appendChild(pre);
    if (data.truncated) {
      const note = document.createElement("div");
      note.className = "preview-empty";
      note.textContent = "Показаны первые 64 КБ файла";
      el.previewBody.appendChild(note);
    }
  }

  const meta = document.createElement("div");
  meta.className = "preview-meta";
  meta.append(
    previewMetaRow("Тип", entry.is_dir ? "Папка" : entry.ext ? `${entry.ext.toUpperCase()}-файл` : "Файл"),
    previewMetaRow("Размер", entry.is_dir ? "—" : formatSize(entry.size)),
    previewMetaRow("Изменён", formatDate(entry.modified) || "—")
  );
  if (data && data.note) meta.appendChild(previewMetaRow("Примечание", data.note));
  el.previewBody.appendChild(meta);
}

async function updatePreview() {
  if (!state.settings.preview) return;
  const token = ++previewToken;
  const items = selectedEntries();

  if (items.length !== 1) {
    el.previewBody.innerHTML = "";
    const empty = document.createElement("div");
    empty.className = "preview-empty";
    empty.textContent = items.length ? "Выбрано несколько объектов" : "Ничего не выбрано";
    el.previewBody.appendChild(empty);
    return;
  }

  const entry = items[0];
  el.previewBody.innerHTML = "";
  const loading = document.createElement("div");
  loading.className = "preview-empty";
  loading.textContent = "Загрузка…";
  el.previewBody.appendChild(loading);

  if (entry.is_dir) {
    renderPreview(entry, { kind: "none" });
    return;
  }

  try {
    const data = await invoke("preview_file", { path: entry.path });
    if (token !== previewToken) return;
    renderPreview(entry, data);
  } catch (e) {
    if (token !== previewToken) return;
    renderPreview(entry, { kind: "none", note: String(e) });
  }
}

function renderSortHead() {
  [...el.listHead.querySelectorAll(".col")].forEach((col) => {
    const active = col.dataset.sort === state.sortKey;
    col.classList.toggle("sorted", active);
    const old = col.querySelector(".arrow");
    if (old) old.remove();
    if (active) {
      const arrow = document.createElement("span");
      arrow.className = "arrow";
      arrow.textContent = state.sortDir === 1 ? "▲" : "▼";
      col.appendChild(arrow);
    }
  });
}

function updateStatus() {
  const items = visibleEntries();
  if (state.search.active) {
    el.statusCount.textContent = `найдено ${items.length} · поиск по подпапкам`;
  } else {
    el.statusCount.textContent = `${items.length} объектов`;
  }
  const selected = [...state.selected].map(entryByPath).filter(Boolean);
  if (selected.length) {
    const total = selected.reduce((sum, e) => sum + (e.is_dir ? 0 : e.size), 0);
    el.statusSelection.textContent = `выбрано ${selected.length} · ${formatSize(total)}`;
  } else {
    el.statusSelection.textContent = "";
  }
  el.btnBack.disabled = state.histIndex <= 0;
  el.btnForward.disabled = state.histIndex >= state.history.length - 1;
  el.btnUp.disabled = !state.parent;
  el.btnHidden.classList.toggle("on", state.showHidden);
}

const SETTINGS_KEY = "flyre.settings.v1";

function loadSettings() {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY);
    if (raw) Object.assign(state.settings, JSON.parse(raw));
  } catch (e) {
    // настройки по умолчанию
  }
  applySettings();
}

function saveSettings() {
  try {
    localStorage.setItem(SETTINGS_KEY, JSON.stringify(state.settings));
  } catch (e) {
    // хранилище недоступно
  }
}

function applySettings() {
  state.showHidden = !!state.settings.showHidden;
  document.body.dataset.theme = state.settings.theme === "light" ? "light" : "dark";
  el.btnHidden.classList.toggle("on", state.showHidden);
  if (!Array.isArray(state.settings.quickFolders)) state.settings.quickFolders = [];
  el.preview.classList.toggle("hidden", !state.settings.preview);
  el.btnPreview.classList.toggle("on", !!state.settings.preview);
}

function openSettings() {
  el.setHidden.checked = !!state.settings.showHidden;
  el.setSizes.checked = !!state.settings.folderSizes;
  el.setConfirm.checked = !!state.settings.confirmDelete;
  el.setTheme.value = state.settings.theme;
  el.settingsOverlay.classList.remove("hidden");
}

function closeSettings() {
  el.settingsOverlay.classList.add("hidden");
}

function bindSettings() {
  el.setHidden.addEventListener("change", () => {
    state.settings.showHidden = el.setHidden.checked;
    saveSettings();
    applySettings();
    refresh();
  });

  el.setSizes.addEventListener("change", () => {
    state.settings.folderSizes = el.setSizes.checked;
    saveSettings();
    if (!state.settings.folderSizes) state.sizes.clear();
    renderList();
  });

  el.setConfirm.addEventListener("change", () => {
    state.settings.confirmDelete = el.setConfirm.checked;
    saveSettings();
  });

  el.setTheme.addEventListener("change", () => {
    state.settings.theme = el.setTheme.value;
    saveSettings();
    applySettings();
  });

  el.settingsClose.addEventListener("click", closeSettings);
  el.settingsOverlay.addEventListener("click", (e) => {
    if (e.target === el.settingsOverlay) closeSettings();
  });
}

/* ---------- tabs ---------- */

const TABS_KEY = "flyre.tabs.v1";

function tabTitle(path) {
  if (!path) return "Flyre";
  const trimmed = path.replace(/[\\/]+$/, "");
  const parts = trimmed.split(/[\\/]/);
  const last = parts[parts.length - 1];
  if (last) return last;
  return trimmed || path;
}

function currentTab() {
  return state.tabs[state.activeTab];
}

function persistTabs() {
  try {
    localStorage.setItem(
      TABS_KEY,
      JSON.stringify({ tabs: state.tabs, active: state.activeTab })
    );
  } catch (e) {
    // хранилище недоступно — просто не сохраняем сессию
  }
}

function loadTabs() {
  try {
    const raw = localStorage.getItem(TABS_KEY);
    if (!raw) return null;
    const data = JSON.parse(raw);
    if (!data || !Array.isArray(data.tabs) || !data.tabs.length) return null;
    return data;
  } catch (e) {
    return null;
  }
}

function saveTabState() {
  const tab = currentTab();
  if (!tab) return;
  tab.path = state.path;
  tab.history = [...state.history];
  tab.histIndex = state.histIndex;
  tab.filter = state.filter;
  persistTabs();
}

function renderTabs() {
  if (!el.tabsList) return;
  el.tabsList.innerHTML = "";
  state.tabs.forEach((tab, index) => {
    const item = document.createElement("div");
    item.className = `tab${index === state.activeTab ? " active" : ""}`;
    item.title = tab.path || "Flyre";

    const title = document.createElement("span");
    title.className = "tab-title";
    title.textContent = tabTitle(tab.path);
    item.appendChild(title);

    if (state.tabs.length > 1) {
      const close = document.createElement("button");
      close.className = "tab-close";
      close.type = "button";
      close.innerHTML = SVG.cross;
      close.title = "Закрыть вкладку";
      close.addEventListener("click", (e) => {
        e.stopPropagation();
        closeTab(index);
      });
      item.appendChild(close);
    }

    item.addEventListener("click", () => {
      if (suppressTabClick) return;
      switchTab(index);
    });
    item.addEventListener("auxclick", (e) => {
      if (e.button === 1) {
        e.preventDefault();
        closeTab(index);
      }
    });
    item.addEventListener("mousedown", (e) => {
      if (e.button !== 0) return;
      if (e.target.classList.contains("tab-close")) return;
      tabDrag = {
        index,
        el: item,
        startX: e.clientX,
        startY: e.clientY,
        active: false,
      };
    });
    el.tabsList.appendChild(item);
  });
}

let tabDrag = null;
let suppressTabClick = false;

function tabDropTarget(x) {
  const items = [...el.tabsList.querySelectorAll(".tab")];
  for (let i = 0; i < items.length; i++) {
    const rect = items[i].getBoundingClientRect();
    if (x < rect.left + rect.width / 2) return i;
  }
  return items.length - 1;
}

let tabGhost = null;

function createTabGhost(title) {
  const ghost = document.createElement("div");
  ghost.className = "tab-ghost";
  ghost.textContent = title || "Вкладка";
  document.body.appendChild(ghost);
  tabGhost = ghost;
  return ghost;
}

function moveTabGhost(x, y) {
  if (!tabGhost) return;
  tabGhost.style.left = `${x + 12}px`;
  tabGhost.style.top = `${y + 12}px`;
}

function destroyTabGhost() {
  const ghost = tabGhost;
  tabGhost = null;
  if (!ghost) return;
  ghost.classList.add("leaving");
  setTimeout(() => ghost.remove(), 200);
}

function moveTabDrag(x) {
  if (!tabDrag || !tabDrag.active) return;
  const items = [...el.tabsList.querySelectorAll(".tab")];
  const from = items.indexOf(tabDrag.el);
  const target = tabDropTarget(x);
  if (from === -1 || target === from || items[target] === tabDrag.el) return;
  const ref = items[target];
  if (!ref) return;

  const before = new Map(items.map((node) => [node, node.getBoundingClientRect().left]));
  if (from < target) {
    el.tabsList.insertBefore(tabDrag.el, ref.nextSibling);
  } else {
    el.tabsList.insertBefore(tabDrag.el, ref);
  }
  animateTabs(before);
}

function animateTabs(before) {
  [...el.tabsList.querySelectorAll(".tab")].forEach((node) => {
    if (tabDrag && node === tabDrag.el) return;
    const prev = before.get(node);
    if (prev === undefined) return;
    const delta = prev - node.getBoundingClientRect().left;
    if (!delta) return;
    node.style.transition = "none";
    node.style.transform = `translateX(${delta}px)`;
    requestAnimationFrame(() => {
      node.style.transition = "transform 0.16s ease";
      node.style.transform = "";
    });
  });
}

function commitTabOrder(drag) {
  if (!drag) return;
  const items = [...el.tabsList.querySelectorAll(".tab")];
  const newIndex = items.indexOf(drag.el);
  const from = drag.index;
  if (newIndex === -1 || newIndex === from) {
    renderTabs();
    return;
  }
  const active = state.tabs[state.activeTab];
  const [tab] = state.tabs.splice(from, 1);
  state.tabs.splice(newIndex, 0, tab);
  state.activeTab = Math.max(0, state.tabs.indexOf(active));
  renderTabs();
  persistTabs();
}

async function detachTabToWindow(index) {
  const tab = state.tabs[index];
  if (!tab) return;
  try {
    await invoke("open_new_window", { path: tab.path || null });
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
    return;
  }
  if (state.tabs.length > 1) await closeTab(index);
  else toast("Вкладка открыта в новом окне");
}

document.addEventListener("mousemove", (e) => {
  if (!tabDrag) return;
  if (e.buttons === 0) {
    destroyTabGhost();
    tabDrag = null;
    return;
  }
  if (!tabDrag.active) {
    const distance = Math.hypot(e.clientX - tabDrag.startX, e.clientY - tabDrag.startY);
    if (distance < 8) return;
    tabDrag.active = true;
    tabDrag.el.classList.add("tab-dragging");
    const title = tabDrag.el.querySelector(".tab-title");
    createTabGhost(title ? title.textContent : "");
    document.body.classList.add("tab-dragging-active");
  }
  moveTabGhost(e.clientX, e.clientY);
  if (
    e.clientX < 0 ||
    e.clientY < 0 ||
    e.clientX >= window.innerWidth - 1 ||
    e.clientY >= window.innerHeight - 1
  ) {
    const index = tabDrag.index;
    tabDrag.el.classList.remove("tab-dragging");
    document.body.classList.remove("tab-dragging-active");
    destroyTabGhost();
    tabDrag = null;
    detachTabToWindow(index);
    return;
  }
  moveTabDrag(e.clientX);
});

document.addEventListener("mouseup", () => {
  if (!tabDrag) return;
  const drag = tabDrag;
  tabDrag = null;
  drag.el.classList.remove("tab-dragging");
  document.body.classList.remove("tab-dragging-active");
  destroyTabGhost();
  if (!drag.active) return;
  suppressTabClick = true;
  setTimeout(() => {
    suppressTabClick = false;
  }, 300);
  commitTabOrder(drag);
});

async function switchTab(index) {
  if (index === state.activeTab || !state.tabs[index]) return;
  saveTabState();
  state.activeTab = index;
  const tab = state.tabs[index];
  state.history = [...tab.history];
  state.histIndex = tab.histIndex;
  renderTabs();
  await navigate(tab.path || state.path, { push: false });
  if (tab.filter) {
    state.filter = tab.filter;
    el.searchInput.value = tab.filter;
    renderList();
  }
}

async function newTab(path) {
  saveTabState();
  const target = path || state.path;
  state.tabs.push({ path: target, history: [target], histIndex: 0, filter: "" });
  state.activeTab = state.tabs.length - 1;
  renderTabs();
  await navigate(target, { push: false });
}

async function closeTab(index) {
  if (state.tabs.length <= 1) return;
  const wasActive = index === state.activeTab;
  state.tabs.splice(index, 1);
  if (index < state.activeTab) {
    state.activeTab--;
  } else if (index === state.activeTab) {
    state.activeTab = Math.min(state.activeTab, state.tabs.length - 1);
  }
  renderTabs();
  if (wasActive) {
    const tab = state.tabs[state.activeTab];
    state.history = [...tab.history];
    state.histIndex = tab.histIndex;
    await navigate(tab.path || state.path, { push: false });
  } else {
    persistTabs();
  }
}

/* ---------- navigation ---------- */

async function navigate(path, opts = {}) {
  const { push = true } = opts;
  if (!path) return;
  try {
    const listing = await invoke("list_dir", { path, showHidden: state.showHidden });
    state.path = listing.path;
    state.parent = listing.parent;
    state.entries = listing.entries;
    state.selected = new Set();
    state.lastIndex = -1;
    state.filter = "";
    state.search.active = false;
    state.search.results = [];
    state.search.generation++;
    el.searchInput.value = "";
    el.pathInput.value = listing.path;

    if (push) {
      state.history = state.history.slice(0, state.histIndex + 1);
      if (state.history[state.history.length - 1] !== listing.path) {
        state.history.push(listing.path);
        state.histIndex = state.history.length - 1;
      }
    }

    renderList();
    markActiveSidebar();
    updateDiskUsage();
    saveTabState();
    renderTabs();
    watchCurrentDir();
  } catch (err) {
    handleListError(err);
  }
}

function watchCurrentDir() {
  if (!state.path) return;
  invoke("watch_dir", { path: state.path }).catch(() => {});
}

function onFsChange() {
  clearTimeout(fsRefreshTimer);
  fsRefreshTimer = setTimeout(() => {
    if (!state.path) return;
    if (document.querySelector(".rename-input") || marquee || (pointerDrag && pointerDrag.active)) {
      onFsChange();
      return;
    }
    refresh({ silent: true });
  }, 200);
}

function handleListError(err) {
  if (typeof err === "string") {
    toast(err);
    return;
  }
  const code = err && err.code ? err.code : "other";
  const message = err && err.message ? err.message : String(err);
  if (code === "denied" && !state.elevated) {
    showDeniedDialog(message);
  } else {
    toast(message);
  }
}

async function showDeniedDialog(message) {
  const ok = await confirmDialog(
    "Нет доступа",
    `${message}\n\nЭто защищённая системная папка. Можно перезапустить Flyre от имени администратора — но это помогает не для всех служебных папок, а папки-ярлыки вроде «Documents and Settings» недоступны даже админу.`,
    "Запустить от админа"
  );
  if (!ok) return;
  try {
    await invoke("relaunch_as_admin");
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
  }
}

async function refresh(options = {}) {
  if (!state.path) return;
  const { silent = false } = options;
  const keep = new Set(state.selected);
  const keepFilter = state.filter;
  const scroll = el.list.scrollTop;
  try {
    const listing = await invoke("list_dir", { path: state.path, showHidden: state.showHidden });
    state.path = listing.path;
    state.parent = listing.parent;
    state.entries = listing.entries;
    state.selected = new Set([...keep].filter((p) => listing.entries.some((e) => e.path === p)));
    state.filter = keepFilter;
    el.searchInput.value = keepFilter;
    el.pathInput.value = listing.path;
    renderList();
    el.list.scrollTop = scroll;
    updateDiskUsage();
    updatePreview();
    reloadSidebar();
  } catch (err) {
    if (!silent) handleListError(err);
  }
}

async function updateDiskUsage() {
  try {
    const [free, total] = await invoke("dir_usage", { path: state.path });
    if (total) {
      el.statusDisk.textContent = `Свободно ${formatSize(free)} из ${formatSize(total)}`;
      el.driveSummary.textContent = `На диске свободно ${formatSize(free)}`;
    } else {
      el.statusDisk.textContent = "";
      el.driveSummary.textContent = "";
    }
  } catch {
    el.statusDisk.textContent = "";
  }
}

function goBack() {
  if (state.histIndex <= 0) return;
  state.histIndex--;
  navigate(state.history[state.histIndex], { push: false });
}

function goForward() {
  if (state.histIndex >= state.history.length - 1) return;
  state.histIndex++;
  navigate(state.history[state.histIndex], { push: false });
}

function goUp() {
  if (state.parent) navigate(state.parent);
}

/* ---------- actions ---------- */

async function openEntry(entry) {
  if (entry.is_dir) {
    navigate(entry.path);
  } else {
    try {
      await invoke("open_path", { path: entry.path });
    } catch (e) {
      toast(String(e));
    }
  }
}

function selectedEntries() {
  return [...state.selected].map(entryByPath).filter(Boolean);
}

async function openSelected() {
  const items = selectedEntries();
  if (!items.length) return;
  for (const item of items.slice(0, 12)) {
    if (item.is_dir) {
      navigate(item.path);
      return;
    }
    try {
      await invoke("open_path", { path: item.path });
    } catch (e) {
      toast(String(e));
      return;
    }
  }
}

function copySelection(cut) {
  const items = [...state.selected];
  if (!items.length) return;
  state.clipboard = { mode: cut ? "cut" : "copy", paths: items };
  invoke("clipboard_write_files", { paths: items, cut }).catch((e) =>
    toast(String(e && e.message ? e.message : e))
  );
  applySelection();
}

const opQueue = [];
let opRunning = false;

function showProgress(label) {
  el.progress.classList.remove("hidden");
  el.progressText.textContent = label;
  el.progressFill.style.width = "0%";
}

function setProgress(done, total) {
  const percent = total > 0 ? Math.min(100, (done / total) * 100) : 0;
  el.progressFill.style.width = `${percent}%`;
  el.progressText.textContent = `${formatSize(done)} из ${formatSize(total)}`;
}

function hideProgress() {
  el.progress.classList.add("hidden");
  el.progressFill.style.width = "0%";
}

function enqueueOperation(label, task) {
  opQueue.push({ label, task });
  runOperationQueue();
}

async function runOperationQueue() {
  if (opRunning) return;
  opRunning = true;
  while (opQueue.length) {
    const job = opQueue.shift();
    const timer = setTimeout(() => showProgress(job.label), 250);
    try {
      await job.task();
    } catch (e) {
      toast(String(e && e.message ? e.message : e));
    } finally {
      clearTimeout(timer);
    }
  }
  opRunning = false;
  hideProgress();
}

async function paste() {
  let paths = [];
  let cut = false;
  try {
    const clip = await invoke("clipboard_read_files");
    if (clip && Array.isArray(clip.paths) && clip.paths.length) {
      paths = clip.paths;
      cut = !!clip.cut;
    }
  } catch (e) {
    // буфер обмена недоступен — используем внутренний
  }
  if (!paths.length && state.clipboard) {
    paths = state.clipboard.paths;
    cut = state.clipboard.mode === "cut";
  }
  if (!paths.length) {
    toast("Буфер обмена пуст");
    return;
  }
  const dest = state.path;
  enqueueOperation(cut ? "Перемещение" : "Копирование", async () => {
    const replace = await resolveConflicts(paths, dest);
    if (replace === null) {
      toast(`${cut ? "Перемещение" : "Копирование"} отменено`);
      return;
    }
    const count = await invoke("copy_paths", { paths, dest, cut, replace });
    if (cut) state.clipboard = null;
    await refresh();
    const skipped = paths.length - count;
    const skippedText = skipped > 0 ? ` · пропущено: ${skipped}` : "";
    toast(`${cut ? "Перемещено" : "Скопировано"}: ${count} эл.${skippedText}`);
  });
}

async function transferPaths(paths, dest, move) {
  if (!paths || !paths.length || !dest) return;
  enqueueOperation(move ? "Перемещение" : "Копирование", async () => {
    const replace = await resolveConflicts(paths, dest);
    if (replace === null) {
      toast(`${move ? "Перемещение" : "Копирование"} отменено`);
      return;
    }
    const count = await invoke("copy_paths", { paths, dest, cut: !!move, replace });
    await refresh();
    const skipped = paths.length - count;
    const skippedText = skipped > 0 ? ` · пропущено: ${skipped}` : "";
    toast(`${move ? "Перемещено" : "Скопировано"}: ${count} эл.${skippedText}`);
  });
}

function clearDropHints() {
  el.list.querySelectorAll(".drop-target").forEach((r) => r.classList.remove("drop-target"));
  el.list.querySelectorAll(".dragging").forEach((r) => r.classList.remove("dragging"));
  document.body.classList.remove("dragging-over");
}

let nativeDragBusy = false;

async function startNativeDrag(paths) {
  if (nativeDragBusy) return;
  nativeDragBusy = true;
  try {
    await invoke("start_drag", { paths });
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
  } finally {
    nativeDragBusy = false;
    refresh();
  }
}

let dragGhost = null;

function ghostBadge(entry) {
  const badge = document.createElement("div");
  if (!entry) {
    badge.className = "ficon";
    return badge;
  }
  if (entry.is_dir) {
    badge.className = "ficon dir";
    badge.innerHTML =
      '<svg width="19" height="19" viewBox="0 0 24 24"><path d="M3 7.2A2.2 2.2 0 0 1 5.2 5h3.3c.6 0 1.2.25 1.6.7L11.4 7H19a2 2 0 0 1 2 2v1H3z" fill="#5b8dff"/><path d="M3 9.4h18v7.4a2.2 2.2 0 0 1-2.2 2.2H5.2A2.2 2.2 0 0 1 3 16.8z" fill="#8ab0ff"/></svg>';
  } else {
    const cat = category(entry.ext);
    badge.className = `ficon ${cat ? "t-" + cat : "t-file"}`;
    badge.textContent = entry.ext ? entry.ext.slice(0, 3).toUpperCase() : "";
  }
  return badge;
}

function createDragGhost(paths) {
  if (dragGhost) return;
  const items = paths.map(entryByPath).filter(Boolean);
  const ghost = document.createElement("div");
  ghost.className = "drag-ghost";
  ghost.appendChild(ghostBadge(items[0]));

  const text = document.createElement("div");
  text.className = "ghost-text";
  const name = document.createElement("span");
  name.className = "ghost-name";
  name.textContent = items.length > 1 ? `${items.length} объектов` : items[0] ? items[0].name : "Перетаскивание";
  const hint = document.createElement("span");
  hint.className = "ghost-hint";
  hint.textContent = "перемещение · Ctrl — копировать";
  text.append(name, hint);
  ghost.appendChild(text);

  document.body.appendChild(ghost);
  dragGhost = ghost;

  el.list.querySelectorAll(".row").forEach((row) => {
    if (state.selected.has(row.dataset.path)) row.classList.add("dragging");
  });
}

function moveDragGhost(x, y) {
  if (!dragGhost) return;
  dragGhost.style.left = `${x + 14}px`;
  dragGhost.style.top = `${y + 10}px`;
}

function endDragGhost(animate) {
  const ghost = dragGhost;
  dragGhost = null;
  if (!ghost) return;
  if (!animate) {
    ghost.remove();
    return;
  }
  ghost.classList.add("leaving");
  setTimeout(() => ghost.remove(), 220);
}

function rowAtPoint(x, y) {
  const rows = el.list.querySelectorAll(".row");
  for (const row of rows) {
    const r = row.getBoundingClientRect();
    if (x >= r.left && x <= r.right && y >= r.top && y <= r.bottom) return row;
  }
  return null;
}

function showDropOverlay(label) {
  const rect = el.list.getBoundingClientRect();
  el.dropOverlay.style.left = `${rect.left}px`;
  el.dropOverlay.style.top = `${rect.top}px`;
  el.dropOverlay.style.width = `${rect.width}px`;
  el.dropOverlay.style.height = `${rect.height}px`;
  el.dropOverlayLabel.textContent = label;
  el.dropOverlay.classList.remove("hidden");
}

function hideDropOverlay() {
  el.dropOverlay.classList.add("hidden");
}

async function initNativeDragDrop() {
  const api = window.__TAURI__ && window.__TAURI__.event;
  if (!api || !api.listen) return;

  await api.listen("flyre://drag-enter", () => {
    document.body.classList.add("dragging-over");
    showDropOverlay(`Отпустите, чтобы скопировать в «${basename(state.path)}»`);
  });
  await api.listen("flyre://drag-leave", () => {
    clearDropHints();
    hideDropOverlay();
  });
  await api.listen("flyre://drag-over", (event) => {
    const [px, py] = event.payload || [];
    const dpr = window.devicePixelRatio || 1;
    const row = rowAtPoint(px / dpr, py / dpr);
    el.list.querySelectorAll(".drop-target").forEach((r) => r.classList.remove("drop-target"));
    const target = row ? entryByPath(row.dataset.path) : null;
    if (target && target.is_dir) {
      row.classList.add("drop-target");
      el.dropOverlayLabel.textContent = `Отпустите, чтобы скопировать в «${target.name}»`;
    } else {
      el.dropOverlayLabel.textContent = `Отпустите, чтобы скопировать в «${basename(state.path)}»`;
    }
  });
  await api.listen("flyre://drop", async (event) => {
    const [paths, px, py] = event.payload || [];
    hideDropOverlay();
    clearDropHints();
    if (!Array.isArray(paths) || !paths.length) return;
    const dpr = window.devicePixelRatio || 1;
    const row = rowAtPoint(px / dpr, py / dpr);
    const target = row ? entryByPath(row.dataset.path) : null;
    const dest =
      target && target.is_dir && !paths.includes(target.path) ? target.path : state.path;
    if (target && target.is_dir) {
      row.classList.add("drop-done");
      setTimeout(() => row.classList.remove("drop-done"), 600);
    }
    await transferPaths(paths, dest, false);
  });
}

async function deleteSelection() {
  const items = selectedEntries();
  if (!items.length) return;
  if (state.settings.confirmDelete) {
    const label = items.length === 1 ? `«${items[0].name}»` : `${items.length} элементов`;
    const ok = await confirmDialog(
      "Удалить в корзину?",
      `${label} будет перемещено в корзину.`,
      "Удалить"
    );
    if (!ok) return;
  }
  try {
    await invoke("delete_paths", { paths: items.map((i) => i.path) });
    state.selected = new Set();
    await refresh();
  } catch (e) {
    toast(String(e));
  }
}

function startRename(entry, row) {
  if (!row) return;
  const cell = row.querySelector(".cell-name");
  const label = cell.querySelector(".name-text");
  if (!label) return;
  const input = document.createElement("input");
  input.className = "rename-input";
  input.value = entry.name;
  input.spellcheck = false;

  const extStart = entry.is_dir ? entry.name.length : entry.name.lastIndexOf(".");
  const selectTo = extStart > 0 ? extStart : entry.name.length;

  let finished = false;
  const finish = async (commit) => {
    if (finished) return;
    finished = true;
    const value = input.value.trim();
    input.remove();
    label.style.display = "";
    if (!commit || !value || value === entry.name) return;
    try {
      await invoke("rename_path", { path: entry.path, newName: value });
      await refresh();
    } catch (e) {
      toast(String(e));
    }
  };

  label.style.display = "none";
  cell.appendChild(input);
  input.focus();
  input.setSelectionRange(0, selectTo);
  input.addEventListener("keydown", (e) => {
    e.stopPropagation();
    if (e.key === "Enter") finish(true);
    if (e.key === "Escape") finish(false);
  });
  input.addEventListener("blur", () => finish(true));
}

function renameSelected() {
  const items = selectedEntries();
  if (items.length !== 1) return;
  const entry = items[0];
  const row = el.list.querySelector(`.row[data-path="${CSS.escape(entry.path)}"]`);
  startRename(entry, row);
}

async function newFolder() {
  if (!state.path) return;
  try {
    const created = await invoke("create_dir", { parent: state.path });
    await refresh();
    const entry = entryByPath(created);
    if (entry) {
      state.selected = new Set([created]);
      applySelection();
      const row = el.list.querySelector(`.row[data-path="${CSS.escape(created)}"]`);
      startRename(entry, row);
    }
  } catch (e) {
    toast(String(e));
  }
}

async function newFile() {
  if (!state.path) return;
  try {
    const created = await invoke("create_file", { parent: state.path });
    await refresh();
    const entry = entryByPath(created);
    if (entry) {
      state.selected = new Set([created]);
      state.lastIndex = visibleEntries().findIndex((x) => x.path === created);
      applySelection();
      const row = el.list.querySelector(`.row[data-path="${CSS.escape(created)}"]`);
      startRename(entry, row);
    }
  } catch (e) {
    toast(String(e));
  }
}

async function copySelectedPaths() {
  const items = selectedEntries();
  if (!items.length) return;
  try {
    await invoke("copy_text", { text: items.map((i) => i.path).join("\r\n") });
    toast("Путь скопирован");
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
  }
}

async function openWithSelected() {
  const items = selectedEntries();
  if (!items.length) return;
  try {
    await invoke("open_with", { path: items[0].path });
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
  }
}

async function propertiesSelected() {
  const items = selectedEntries();
  if (!items.length) return;
  try {
    await invoke("show_properties", { path: items[0].path });
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
  }
}

async function toggleDefaultManager() {
  const enabled = !!state.isDefault;
  if (!enabled) {
    const ok = await confirmDialog(
      "Сделать Flyre файловым менеджером по умолчанию?",
      "Папки и диски будут открываться в Flyre: из других программ, из «Выполнить», через контекстное меню. Запись идёт в HKCU (только для текущего пользователя), права администратора не нужны.\n\nОграничение Windows: заменить Проводник внутри его собственного окна нельзя — двойной клик по папке в Проводнике, рабочий стол и панель задач останутся проводниковскими.",
      "Сделать по умолчанию"
    );
    if (!ok) return;
  } else {
    const ok = await confirmDialog(
      "Вернуть Проводник по умолчанию?",
      "Действие по умолчанию для папок и дисков станет стандартным, пункт «Открыть в Flyre» исчезнет из контекстного меню.",
      "Вернуть Проводник"
    );
    if (!ok) return;
  }
  try {
    await invoke("set_default_manager", { enabled: !enabled });
    state.isDefault = !enabled;
    toast(
      enabled
        ? "Проводник снова открывает папки по умолчанию"
        : "Flyre назначен файловым менеджером по умолчанию"
    );
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
  }
}

async function undoLast() {
  try {
    const message = await invoke("undo_last");
    await refresh({ silent: true });
    toast(message);
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
  }
}

async function relaunchAsAdmin() {
  if (state.elevated) {
    toast("Flyre уже запущен от имени администратора");
    return;
  }
  try {
    await invoke("relaunch_as_admin");
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
  }
}

async function revealSelected() {
  const items = selectedEntries();
  if (!items.length) return;
  try {
    await invoke("reveal_path", { path: items[0].path });
  } catch (e) {
    toast(String(e));
  }
}

/* ---------- context menu ---------- */

function menuItem(label, hint, action, disabled = false) {
  const btn = document.createElement("button");
  btn.className = "menu-item";
  btn.disabled = disabled;
  btn.innerHTML = `<span>${label}</span><span class="hint">${hint || ""}</span>`;
  btn.addEventListener("click", () => {
    closeMenu();
    action();
  });
  return btn;
}

function menuSep() {
  const d = document.createElement("div");
  d.className = "menu-sep";
  return d;
}

function openContextMenu(x, y, entry) {
  el.menu.innerHTML = "";
  const hasSelection = state.selected.size > 0;
  const single = state.selected.size === 1;

  if (hasSelection) {
    const first = single ? selectedEntries()[0] : null;
    const isDir = first ? first.is_dir : false;
    const inQuick =
      isDir && (state.settings.quickFolders || []).some((f) => samePath(f.path, first.path));
    el.menu.append(
      menuItem("Открыть", "Enter", () => openSelected()),
      menuItem("Открыть с помощью…", "", () => openWithSelected(), !single || isDir),
      menuItem("Показать в Проводнике", "", () => revealSelected()),
      menuItem("Свойства", "Alt+Enter", () => propertiesSelected()),
      menuSep(),
      menuItem("Добавить в быстрый доступ", "", () => addQuickFolder(first.path), !single || !isDir || inQuick),
      menuItem("Убрать из быстрого доступа", "", () => removeQuickFolder(first.path), !inQuick),
      menuSep(),
      menuItem("Копировать", "Ctrl+C", () => copySelection(false)),
      menuItem("Вырезать", "Ctrl+X", () => copySelection(true)),
      menuItem("Вставить", "Ctrl+V", () => paste()),
      menuSep(),
      menuItem("Переименовать", "F2", () => renameSelected(), !single),
      menuItem("Удалить", "Del", () => deleteSelection()),
      menuItem("Копировать путь", "Ctrl+Shift+C", () => copySelectedPaths()),
      menuSep(),
      menuItem("Создать папку", "Ctrl+Shift+N", () => newFolder()),
      menuItem("Создать файл", "Ctrl+Alt+N", () => newFile())
    );
  } else {
    el.menu.append(
      menuItem("Вставить", "Ctrl+V", () => paste()),
      menuItem("Создать папку", "Ctrl+Shift+N", () => newFolder()),
      menuItem("Создать файл", "Ctrl+Alt+N", () => newFile()),
      menuItem("Добавить текущую папку в быстрый доступ", "", () =>
        addQuickFolder(state.path)
      ),
      menuItem("Отменить последнее действие", "Ctrl+Z", () => undoLast()),
      menuItem("Обновить", "F5", () => refresh()),
      menuSep(),
      menuItem("Настройки…", "Ctrl+,", () => openSettings()),
      menuItem(
        state.isDefault ? "Вернуть Проводник по умолчанию" : "Сделать файловым менеджером по умолчанию",
        "",
        () => toggleDefaultManager()
      ),
      menuItem("Перезапустить от администратора", "", () => relaunchAsAdmin(), state.elevated)
    );
  }

  el.menu.classList.remove("hidden");
  const rect = el.menu.getBoundingClientRect();
  const px = Math.min(x, window.innerWidth - rect.width - 8);
  const py = Math.min(y, window.innerHeight - rect.height - 8);
  el.menu.style.left = `${Math.max(8, px)}px`;
  el.menu.style.top = `${Math.max(8, py)}px`;
}

function closeMenu() {
  el.menu.classList.add("hidden");
}

/* ---------- selection helpers ---------- */

function moveSelection(delta) {
  const items = visibleEntries();
  if (!items.length) return;
  const currentIndex = items.findIndex((e) => state.selected.has(e.path));
  let next = currentIndex + delta;
  if (currentIndex === -1) next = delta > 0 ? 0 : items.length - 1;
  next = Math.max(0, Math.min(items.length - 1, next));
  state.selected = new Set([items[next].path]);
  state.lastIndex = next;
  applySelection();
  const row = el.list.querySelector(`.row[data-path="${CSS.escape(items[next].path)}"]`);
  if (row) row.scrollIntoView({ block: "nearest" });
}

function selectAll() {
  state.selected = new Set(visibleEntries().map((e) => e.path));
  applySelection();
}

function startMarquee(e) {
  const additive = e.ctrlKey || e.metaKey;
  const base = additive ? new Set(state.selected) : new Set();
  if (!additive) {
    state.selected = new Set();
    state.lastIndex = -1;
    applySelection();
  }
  marquee = { startX: e.clientX, startY: e.clientY, base, started: false };
}

function updateMarquee(e) {
  if (!marquee) return;
  const dx = e.clientX - marquee.startX;
  const dy = e.clientY - marquee.startY;
  if (!marquee.started) {
    if (Math.hypot(dx, dy) < 5) return;
    marquee.started = true;
    el.marquee.classList.remove("hidden");
  }
  const x1 = Math.min(marquee.startX, e.clientX);
  const y1 = Math.min(marquee.startY, e.clientY);
  const x2 = Math.max(marquee.startX, e.clientX);
  const y2 = Math.max(marquee.startY, e.clientY);
  el.marquee.style.left = `${x1}px`;
  el.marquee.style.top = `${y1}px`;
  el.marquee.style.width = `${x2 - x1}px`;
  el.marquee.style.height = `${y2 - y1}px`;

  const next = new Set(marquee.base);
  for (const row of el.list.querySelectorAll(".row")) {
    const r = row.getBoundingClientRect();
    if (r.left < x2 && r.right > x1 && r.top < y2 && r.bottom > y1) {
      next.add(row.dataset.path);
    }
  }
  if (next.size === state.selected.size && [...next].every((p) => state.selected.has(p))) return;
  state.selected = next;
  applySelection(true);
}

function endMarquee() {
  if (!marquee) return;
  const started = marquee.started;
  marquee = null;
  el.marquee.classList.add("hidden");
  if (started) {
    state.lastIndex = -1;
    updatePreview();
  }
}

/* ---------- events ---------- */

el.btnNewTab.addEventListener("click", () => newTab());
el.tabsList.addEventListener("dblclick", (e) => {
  if (e.target === el.tabsList) newTab();
});

el.btnBack.addEventListener("click", goBack);
el.btnForward.addEventListener("click", goForward);
el.btnUp.addEventListener("click", goUp);
el.btnRefresh.addEventListener("click", refresh);

el.btnHidden.addEventListener("click", async () => {
  state.showHidden = !state.showHidden;
  state.settings.showHidden = state.showHidden;
  saveSettings();
  el.btnHidden.classList.toggle("on", state.showHidden);
  await refresh();
});

el.btnNewFolder.addEventListener("click", newFolder);

el.btnPreview.addEventListener("click", togglePreview);
el.btnClosePreview.addEventListener("click", () => setPreviewVisible(false));

el.btnDelete.addEventListener("click", () => {
  if (state.selected.size) deleteSelection();
});

el.pathInput.addEventListener("keydown", async (e) => {
  if (e.key === "Enter") {
    const value = el.pathInput.value.trim();
    el.pathInput.blur();
    if (!value) return;
    try {
      await navigate(value);
    } catch (err) {
      handleListError(err);
    }
  }
  if (e.key === "Escape") {
    el.pathInput.value = state.path;
    el.pathInput.blur();
    el.list.focus();
  }
});

el.pathInput.addEventListener("focus", () => el.pathInput.select());

el.searchInput.addEventListener("input", () => {
  state.filter = el.searchInput.value.trim();
  clearTimeout(searchTimer);
  const query = state.filter;
  if (query.length < 2) {
    state.search.active = false;
    state.search.results = [];
    state.search.generation++;
    renderList();
    return;
  }
  searchTimer = setTimeout(() => runSearch(query), 250);
});

async function runSearch(query) {
  const generation = ++state.search.generation;
  try {
    const results = await invoke("search_dir", { root: state.path, query, limit: 500 });
    if (generation !== state.search.generation) return;
    state.search.query = query;
    state.search.results = results;
    state.search.active = true;
    renderList();
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
  }
}

el.searchInput.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    el.searchInput.value = "";
    state.filter = "";
    state.search.active = false;
    state.search.results = [];
    state.search.generation++;
    el.searchInput.blur();
    renderList();
  }
});

el.listHead.addEventListener("click", (e) => {
  const col = e.target.closest(".col");
  if (!col) return;
  const key = col.dataset.sort;
  if (state.sortKey === key) {
    state.sortDir *= -1;
  } else {
    state.sortKey = key;
    state.sortDir = key === "modified" ? -1 : 1;
  }
  renderList();
});

el.list.addEventListener("mousedown", (e) => {
  if (e.button !== 0) return;
  const row = e.target.closest(".row");
  if (row) {
    pointerDrag = { startX: e.clientX, startY: e.clientY, active: false };
    return;
  }
  const rect = el.list.getBoundingClientRect();
  if (
    e.clientX >= rect.left + el.list.clientWidth ||
    e.clientY >= rect.top + el.list.clientHeight
  ) {
    return;
  }
  if (e.target === el.list || e.target.classList.contains("empty") || e.target.closest(".empty")) {
    startMarquee(e);
  }
});

document.addEventListener("mousemove", (e) => {
  if (marquee) {
    if (e.buttons === 0) {
      endMarquee();
    } else {
      updateMarquee(e);
    }
  }
  if (!pointerDrag) return;
  if (e.buttons === 0) {
    pointerDrag = null;
    clearDropHints();
    return;
  }
  if (!pointerDrag.active) {
    const distance = Math.hypot(e.clientX - pointerDrag.startX, e.clientY - pointerDrag.startY);
    if (distance < 6) return;
    pointerDrag.active = true;
    document.body.classList.add("dragging-over");
    createDragGhost([...state.selected]);
  }
  if (
    e.clientX < 0 ||
    e.clientY < 0 ||
    e.clientX >= window.innerWidth - 1 ||
    e.clientY >= window.innerHeight - 1
  ) {
    const paths = [...state.selected];
    pointerDrag = null;
    endDragGhost(false);
    clearDropHints();
    if (paths.length) startNativeDrag(paths);
    return;
  }
  moveDragGhost(e.clientX, e.clientY);
  el.list.querySelectorAll(".drop-target").forEach((r) => r.classList.remove("drop-target"));
  const row = rowAtPoint(e.clientX, e.clientY);
  if (!row) return;
  const target = entryByPath(row.dataset.path);
  if (target && target.is_dir && !state.selected.has(target.path)) {
    row.classList.add("drop-target");
  }
});

document.addEventListener("mouseup", async (e) => {
  if (marquee) {
    updateMarquee(e);
    endMarquee();
    return;
  }
  if (!pointerDrag) return;
  const drag = pointerDrag;
  pointerDrag = null;
  if (!drag.active) return;
  endDragGhost(true);
  clearDropHints();
  const paths = [...state.selected];
  if (!paths.length) return;
  const row = rowAtPoint(e.clientX, e.clientY);
  const target = row ? entryByPath(row.dataset.path) : null;
  if (!target || !target.is_dir || paths.includes(target.path)) return;
  row.classList.add("drop-done");
  setTimeout(() => row.classList.remove("drop-done"), 600);
  await transferPaths(paths, target.path, !e.ctrlKey);
});

el.list.addEventListener("contextmenu", (e) => {
  if (e.target === el.list || e.target.classList.contains("empty")) {
    e.preventDefault();
    state.selected = new Set();
    applySelection();
    openContextMenu(e.clientX, e.clientY, null);
  }
});

document.addEventListener("mousedown", (e) => {
  if (!el.menu.contains(e.target)) closeMenu();
});

document.addEventListener("keydown", (e) => {
  const typing =
    e.target.tagName === "INPUT" || e.target.tagName === "TEXTAREA" || e.target.isContentEditable;

  if (!el.conflictOverlay.classList.contains("hidden")) {
    if (e.key === "Escape") {
      e.preventDefault();
      el.conflictCancel.click();
    }
    return;
  }

  if (e.key === "Escape") {
    if (!el.menu.classList.contains("hidden")) {
      closeMenu();
      return;
    }
    if (marquee) {
      marquee = null;
      el.marquee.classList.add("hidden");
      return;
    }
    if (pointerDrag && pointerDrag.active) {
      pointerDrag = null;
      endDragGhost(false);
      clearDropHints();
      return;
    }
    if (typing) return;
    state.selected = new Set();
    applySelection();
    return;
  }

  if (e.ctrlKey && e.key.toLowerCase() === "l") {
    e.preventDefault();
    el.pathInput.focus();
    el.pathInput.select();
    return;
  }

  if (typing) return;

  if (e.key === " ") {
    e.preventDefault();
    togglePreview();
    return;
  }

  if (e.ctrlKey && e.key === "Tab") {
    e.preventDefault();
    const count = state.tabs.length;
    if (count > 1) {
      switchTab((state.activeTab + (e.shiftKey ? -1 : 1) + count) % count);
    }
    return;
  }
  if (e.ctrlKey && !e.shiftKey && e.key.toLowerCase() === "z") {
    e.preventDefault();
    undoLast();
    return;
  }
  if (e.ctrlKey && e.key === ",") {
    e.preventDefault();
    openSettings();
    return;
  }
  if (e.ctrlKey && e.key.toLowerCase() === "t") {
    e.preventDefault();
    newTab();
    return;
  }
  if (e.ctrlKey && e.key.toLowerCase() === "w") {
    e.preventDefault();
    closeTab(state.activeTab);
    return;
  }
  if (e.ctrlKey && /^[1-9]$/.test(e.key)) {
    const index = Number(e.key) - 1;
    if (index < state.tabs.length) {
      e.preventDefault();
      switchTab(index);
    }
    return;
  }

  if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "c") {
    e.preventDefault();
    copySelectedPaths();
  } else if (e.ctrlKey && !e.shiftKey && e.key.toLowerCase() === "c") {
    e.preventDefault();
    copySelection(false);
  } else if (e.altKey && e.key === "Enter") {
    e.preventDefault();
    propertiesSelected();
  } else if (e.ctrlKey && e.key.toLowerCase() === "x") {
    e.preventDefault();
    copySelection(true);
  } else if (e.ctrlKey && e.key.toLowerCase() === "v") {
    e.preventDefault();
    paste();
  } else if (e.ctrlKey && e.key.toLowerCase() === "a") {
    e.preventDefault();
    selectAll();
  } else if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "n") {
    e.preventDefault();
    newFolder();
  } else if (e.ctrlKey && e.altKey && e.key.toLowerCase() === "n") {
    e.preventDefault();
    newFile();
  } else if (e.ctrlKey && e.key.toLowerCase() === "h") {
    e.preventDefault();
    state.showHidden = !state.showHidden;
    state.settings.showHidden = state.showHidden;
    saveSettings();
    el.btnHidden.classList.toggle("on", state.showHidden);
    refresh();
  } else if (e.altKey && e.key === "ArrowLeft") {
    e.preventDefault();
    goBack();
  } else if (e.altKey && e.key === "ArrowRight") {
    e.preventDefault();
    goForward();
  } else if (e.key === "F5") {
    e.preventDefault();
    refresh();
  } else if (e.key === "F2") {
    e.preventDefault();
    renameSelected();
  } else if (e.key === "Delete") {
    e.preventDefault();
    deleteSelection();
  } else if (e.key === "Backspace") {
    e.preventDefault();
    goUp();
  } else if (e.key === "Enter") {
    e.preventDefault();
    openSelected();
  } else if (e.key === "ArrowDown") {
    e.preventDefault();
    moveSelection(1);
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    moveSelection(-1);
  } else if (e.key === "Home") {
    e.preventDefault();
    moveSelection(-9999);
  } else if (e.key === "End") {
    e.preventDefault();
    moveSelection(9999);
  }
});

/* ---------- init ---------- */

async function init() {
  loadSettings();
  bindSettings();

  el.btnBack.innerHTML = SVG.back;
  el.btnForward.innerHTML = SVG.forward;
  el.btnUp.innerHTML = SVG.up;
  el.btnRefresh.innerHTML = SVG.refresh;
  el.btnHidden.innerHTML = SVG.eye;
  el.btnPreview.innerHTML = SVG.preview;
  el.btnClosePreview.innerHTML = SVG.cross;
  el.btnNewTab.innerHTML = SVG.plus;
  el.btnNewFolder.innerHTML = SVG.newFolder;
  el.btnDelete.innerHTML = SVG.trash;

  invoke("is_elevated")
    .then((value) => {
      state.elevated = !!value;
      el.statusAdmin.classList.toggle("hidden", !state.elevated);
    })
    .catch(() => {});

  invoke("is_default_manager")
    .then((value) => {
      state.isDefault = !!value;
    })
    .catch(() => {});

  const eventApi = window.__TAURI__ && window.__TAURI__.event;
  if (eventApi && eventApi.listen) {
    eventApi
      .listen("flyre://copy-progress", (event) => {
        const [done, total] = event.payload || [];
        setProgress(done || 0, total || 0);
      })
      .catch(() => {});
    eventApi
      .listen("flyre://fs-change", () => onFsChange())
      .catch(() => {});
  }

  el.btnCancelCopy.addEventListener("click", () => {
    invoke("cancel_copy").catch(() => {});
    el.progressText.textContent = "Отмена…";
  });

  initNativeDragDrop().catch((e) => toast("Перетаскивание из Проводника недоступно: " + e));

  try {
    const [drives, folders] = await Promise.all([invoke("list_drives"), invoke("quick_folders")]);
    renderSidebar(drives, folders);
    const home = folders.find((f) => f.icon === "home");
    const launchPath = await invoke("startup_path").catch(() => null);
    const fallback = launchPath || (home ? home.path : drives[0]?.path);

    const saved = launchPath ? null : loadTabs();
    if (saved && saved.tabs.some((tab) => tab && tab.path)) {
      state.tabs = saved.tabs.map((tab) => ({
        path: tab.path || "",
        history: Array.isArray(tab.history) && tab.history.length ? tab.history : [tab.path || ""],
        histIndex: typeof tab.histIndex === "number" ? tab.histIndex : 0,
        filter: tab.filter || "",
      }));
      state.activeTab = Math.max(0, Math.min(saved.active || 0, state.tabs.length - 1));
      renderTabs();
      const active = state.tabs[state.activeTab];
      state.history = [...active.history];
      state.histIndex = active.histIndex;
      await navigate(active.path || fallback, { push: false });
      if (active.filter) {
        state.filter = active.filter;
        el.searchInput.value = active.filter;
        renderList();
      }
    } else if (fallback) {
      state.tabs = [{ path: fallback, history: [fallback], histIndex: 0, filter: "" }];
      state.activeTab = 0;
      renderTabs();
      await navigate(fallback);
    } else {
      toast("Не удалось определить стартовую папку");
    }
  } catch (e) {
    toast(String(e && e.message ? e.message : e));
  }
}

let focusRefreshTimer = null;
window.addEventListener("resize", () => {
  if (!el.dropOverlay.classList.contains("hidden")) {
    showDropOverlay(el.dropOverlayLabel.textContent);
  }
});
window.addEventListener("focus", () => {
  clearTimeout(focusRefreshTimer);
  focusRefreshTimer = setTimeout(() => {
    if (!state.path) return;
    if (document.activeElement && document.activeElement.tagName === "INPUT") return;
    refresh({ silent: true });
  }, 500);
});

init();
