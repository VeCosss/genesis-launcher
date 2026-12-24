# Genesis — Minecraft Launcher

Кроссплатформенная основа Minecraft Launcher на Rust, Tauri 2, React и TypeScript.

## Требования

- Node.js 20+
- стабильный Rust toolchain
- системные зависимости Tauri 2 для вашей ОС
- для Linux — системные зависимости WebKitGTK/Tauri

## Разработка

```bash
npm install
npm run tauri dev
```

Запуск только frontend:

```bash
npm run dev
```

## Текущая реализация

- Настольное приложение на Tauri 2.
- Интерфейс React + TypeScript в стиле Dark Gaming.
- Получение официального манифеста версий Minecraft.
- Экран запуска, выбор версии и отображение прогресса подготовки игры.
- Vanilla launch engine: загрузка метаданных, библиотек, клиента и ресурсов.
- Проверка контрольных сумм и безопасная распаковка native-библиотек.
- Java Manager: поиск, ручной выбор, установка и автоматический подбор совместимой Java.
- Поддержка Java 8, 9, 11, 16, 17, 21 и 25 через Eclipse Adoptium.
- Игровые журналы, консоль разработчика и базовая диагностика завершения процесса.
- Сканирование и импорт существующих установок Minecraft.
- Настройки интерфейса и отдельное окно настроек.

## Совместимость Java

| Версия Minecraft | Требуемая Java |
| --- | ---: |
| 1.16.x и старше | 8 |
| 1.17.x | 16 |
| 1.18.x–1.20.4 | 17 |
| 1.20.5–1.21.x | 21 |
| 26.x | 25 |

Ручной выбор Java является предпочтением, а не глобальным принуждением: если выбранная версия несовместима с конкретной игрой, Genesis ищет установленную среду требуемой версии. Например, для Minecraft 1.16.5 нужна Java 8, а для Minecraft 26.x — Java 25.

## Известные ограничения

- На текущем этапе игровой движок запускает официальные Vanilla-версии. Для Forge/Fabric/NeoForge/Quilt нужны отдельные установщики и обработка аргументов соответствующих загрузчиков.
- Полноценная авторизация Microsoft/Xbox/Minecraft Services ещё не подключена; доступен локальный offline-профиль.
- FPS-монитор требует отдельного telemetry-моста.
- Первая загрузка Minecraft может занять несколько минут из-за скачивания библиотек и ресурсов.

## Структура и документация

- `docs/PRODUCT_DESIGN.md` — дизайн и пользовательские сценарии.
- `docs/ARCHITECTURE.md` — архитектура модулей.
- `docs/LAUNCH_ENGINE.md` — игровой движок и Java Manager.
- `docs/ROADMAP.md` — план развития.

## Кодировка

Все текстовые файлы проекта хранятся в UTF-8 без BOM. Это правило закреплено в `.editorconfig`. В Windows PowerShell 5.1 для корректного отображения кириллицы используйте `Get-Content -Encoding UTF8`, поскольку стандартное чтение может интерпретировать UTF-8 как системную ANSI-кодировку.

## Запуск в Windows

Из корня проекта:

```powershell
npm install
npm run tauri dev
```
## Multiplayer repair tools

Genesis includes a manual Authlib 2.1.28 repair flow with a verified backup and rollback, a non-downloading multiplayer mod link catalogue, offline-start instructions, diagnostics, and a blank general JVM arguments field. Details: `docs/MULTIPLAYER_FIX.md`.

Minecraft game files and game logs use the standard `.minecraft` directory. Launcher settings, diagnostic state, and Java runtimes remain in the Genesis application-data directory.
