# Flyre

Облегчённый файловый менеджер для Windows на Tauri 2 (Rust + WebView2).

## Возможности MVP

- Сайдбар: диски с объёмом свободного места, быстрый доступ (рабочий стол, документы, загрузки, изображения, музыка, видео, профиль)
- Список файлов: имя, размер, тип, дата изменения; сортировка по любой колонке (папки всегда сверху)
- Адресная строка с переходом по введённому пути, история назад/вперёд, переход вверх
- Поиск-фильтр по текущей папке
- Операции: открыть, копировать, вырезать, вставить (с авто-переименованием при конфликте), переименовать, удалить в корзину, создать папку, показать в Проводнике
- Контекстное меню, инлайн-переименование, массовое выделение (Ctrl/Shift), клавиатурные сокращения
- Показ скрытых и системных файлов (Ctrl+H)
- Статусбар: количество объектов, размер выделенного, свободное место на диске

### Горячие клавиши

| Клавиши | Действие |
| --- | --- |
| Enter | Открыть |
| Backspace | Вверх на уровень |
| Alt+← / Alt+→ | Назад / вперёд |
| F5 | Обновить |
| F2 | Переименовать |
| Delete | В корзину |
| Ctrl+C / Ctrl+X / Ctrl+V | Копировать / вырезать / вставить |
| Ctrl+A | Выделить всё |
| Ctrl+Shift+N | Новая папка |
| Ctrl+H | Скрытые файлы |
| Ctrl+L | Фокус в адресную строку |

## Сборка

Нужны: Rust (GNU-тулчейн), MinGW-w64, Node.js (только для CLI Tauri).

```powershell
winget install BrechtSanders.WinLibs.POSIX.UCRT
rustup toolchain install stable-x86_64-pc-windows-gnu
npm install
powershell -ExecutionPolicy Bypass -File build.ps1 release
```

Готовый exe: `src-tauri\target\x86_64-pc-windows-gnu\release\flyre.exe`.

Тесты файловых операций: `cargo +stable-x86_64-pc-windows-gnu test` в папке `src-tauri`.

## Инсталлятор и раздача

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1 release -Bundle
```

Результат: `src-tauri\target\x86_64-pc-windows-gnu\release\bundle\nsis\Flyre_0.1.0_x64-setup.exe`
(установка в профиль пользователя, ярлыки, деинсталлятор, при отсутствии WebView2 Runtime инсталлятор его доустановит).

Важно: сборка под GNU линкует `WebView2Loader.dll` динамически, поэтому **один `flyre.exe` без DLL не запускается** — Windows пишет «система не обнаружила WebView2Loader.dll». DLL лежит в `src-tauri/webview2/` и попадает и в инсталлятор, и в портативный архив через `bundle.resources` в `tauri.conf.json`. Для GitHub Release загружайте `Flyre_0.1.0_x64-setup.exe`, а не голый exe.

Портативная версия — папка с `flyre.exe` + `WebView2Loader.dll` (собирается в `Flyre_0.1.0_x64-portable.zip`).

## Структура

- `src/` — интерфейс (чистый HTML/CSS/JS, без сборщика)
- `src-tauri/src/main.rs` — команды Rust: листинг, диски, копирование/перемещение, удаление в корзину, переименование, создание папки
- `src-tauri/icons/` — иконки (генерируются `node tools/gen-icon.js`)
- `src-tauri/webview2/WebView2Loader.dll` — загрузчик WebView2 для GNU-сборки (уходит в бандл)
- `.cargo/config.toml` — сборка под `x86_64-pc-windows-gnu`

## Ограничения MVP

- Одна панель, без вкладок
- Нет очереди операций и индикатора прогресса для больших копирований
- Нет drag & drop, буфера обмена Windows, предпросмотра
