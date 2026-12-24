# Genesis — аудит исходников и внесённые исправления

## Исправлено в этой ревизии

1. **Состояние процесса Minecraft в UI.** Frontend раньше не подписывался на `game-started` и никогда не переводил `gameRunning` в `true`. Теперь состояние включается при старте Java и сбрасывается по `game-exited`.
2. **Устаревший результат в Developer Console.** При начале новой сессии Rust удаляет сохранённый `last-exit.json`, отправляет `game-starting`, а `get_last_game_exit` не возвращает предыдущую сессию во время подготовки/работы игры. Консоль подписывается на события до чтения снимков и защищает новое состояние от запоздавшего ответа старого запроса.
3. **Параллельная подготовка.** Добавлен отдельный атомарный `LAUNCH_IN_PROGRESS` с RAII-сбросом. Он блокирует второй запуск, пока первый скачивает и подготавливает файлы; `GAME_RUNNING` остаётся отдельным состоянием уже запущенной игры.
4. **Выбор старых версий.** Главный селектор больше не ограничивает список первыми 40 релизами. Поиск версий фильтрует полный манифест, а не только заранее усечённый список.
5. **Безопасность импорта.** Проверяются соответствие `detectedId`, одно-компонентный идентификатор версии, канонические пути `versions/<id>` и символические ссылки у импортируемых папок. Это предотвращает обход исходного каталога через подменённый путь.
6. **Недостоверная статистика.** На главном экране было жёстко прописано `12` установленных модов, хотя реального подсчёта для этой карточки нет. Значение заменено на `—` с честным статусом.

## Найденные ограничения, не выдаваемые за реализованные функции

- Игровой движок запускает официальные Vanilla-версии. Forge/Fabric/NeoForge/Quilt обнаруживаются сканером, но полноценная установка и запуск этих загрузчиков ещё не реализованы.
- Импорт установки копирует каталог версии и выбранные игровые папки, но не копирует общие `assets` и `libraries`; импортированный объект пока не подключён к `launch_game` как отдельный независимый runtime. Статус «Готово» в библиотеке означает, что копирование завершено, а не что импортированная сборка уже запускается из Genesis.
- Сканер ищет стандартные `.minecraft` и пользовательский дополнительный путь. Он не разбирает все варианты `launcher_profiles.json` и произвольные `gameDir` профилей TLauncher.
- `src-tauri/src/library/zip_importer.rs` присутствует в исходниках, но не объявлен в `library/mod.rs`, не имеет Tauri-команды и не подключён к UI. ZIP-импорт пока не является доступной функцией.
- Microsoft OAuth/Xbox/Minecraft Services не подключены; доступен offline-профиль. Онлайн-серверы с `online-mode` потребуют полноценную авторизацию.
- FPS-панель читает telemetry-файл; игровой мод/мост, который его создаёт, ещё не поставляется.

## Проверки в текущем окружении

- TSX/TypeScript синтаксическая транспиляция через установленный TypeScript прошла для `src/App.tsx`, `src/main.tsx` и `src/types.ts`.
- Полная проверка `npm run build` не выполнена: зависимости не удалось установить из-за DNS-ошибок доступа к `registry.npmjs.org` (`EAI_AGAIN`); неполный `node_modules` не использовался как успешная проверка.
- Rust-проверка `cargo check` не выполнена: в окружении отсутствуют `cargo` и `rustc`.
- Поэтому этот архив содержит исправления исходников, но не является подтверждённой Windows-сборкой. Перед запуском на машине разработки выполни `npm ci`, `npm run build`, затем `cd src-tauri; cargo check`.

## Multiplayer repair and Minecraft root update

- The launcher engine now uses the platform-standard `.minecraft` directory for versions, assets, libraries, mods, saves and game logs. Launcher-only state and Java runtimes remain in the Genesis application-data directory.
- Added `multiplayer_fix` commands for manual Authlib 2.1.28 replacement, status inspection, diagnostics, and rollback.
- Authlib replacement validates ZIP/JAR readability, all entries/CRC, required `com/mojang/authlib/` classes, archive size limits and SHA-1 consistency. The original library is backed up before replacement; the backup is retained after rollback.
- Added a Windows file picker using the built-in PowerShell/Windows Forms dialog; no extra Rust or npm dependency is required. Manual path entry remains available.
- Added a filename-only mod presence check and external links. Mods are never downloaded, installed, updated or removed by Genesis.
- Added a blank general JVM arguments field. Values are parsed into process arguments and passed directly to Java without a shell. No workaround flags are prefilled.
- Unified rollback restores the original Authlib when a backup exists and clears the custom JVM argument setting. It does not remove user-installed mods.
- Full `npm ci`/TypeScript typecheck and `cargo check` could not be completed in this environment: npm cache is incomplete/offline and Cargo/Rust are not installed. TS/TSX syntax transpilation and static command/path consistency checks passed.
