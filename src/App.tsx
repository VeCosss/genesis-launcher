import { useEffect, useMemo, useRef, useState } from "react";
import type { ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Bell, Blocks, BookOpen, Check, ChevronDown, ChevronRight, Clock3, Download,
  Gamepad2, Home, Layers3, Menu, Minus, Moon, MoreHorizontal, Package, Play,
  Puzzle, Search, Settings, ShieldCheck, Sun, UserRound, X, Zap, SlidersHorizontal,
  ExternalLink, RefreshCw, FolderOpen, Library, Cpu, HardDrive, Palette, Globe2, Info, Gauge, Shirt, Newspaper, Activity, SearchCheck, Terminal
} from "lucide-react";
import type { MinecraftVersion, VersionManifest, DetectedInstance, ScanReport, ImportedInstance } from "./types";

type Page = "home" | "profiles" | "mods" | "fixes" | "news" | "library" | "skins" | "performance";
type Theme = "dark" | "light";
type JavaRuntime = { path: string; version: string; major: number; architecture: string; vendor: string; source: string };
type LaunchProgressPayload = { percent:number; stage:string; currentFile:string; speedBytesPerSec:number; completed:number; total:number };
const navItems = [
  { id: "home" as const, label: "Главная", icon: Home },
  { id: "profiles" as const, label: "Профили", icon: UserRound },
  { id: "mods" as const, label: "Моды", icon: Puzzle }, 
  { id: "fixes" as const, label: "Исправления", icon: ShieldCheck },
  { id: "library" as const, label: "Библиотека", icon: Library },
  { id: "news" as const, label: "Новости", icon: BookOpen },
  { id: "skins" as const, label: "Скины", icon: Shirt },
  { id: "performance" as const, label: "FPS монитор", icon: Gauge },
];

function readTheme(): Theme {
  return localStorage.getItem("genesis-theme") === "light" ? "light" : "dark";
}

async function openSettings() {
  try {
    const existing = await WebviewWindow.getByLabel("settings");

    if (existing) {
      await existing.setFocus();
      return;
    }

    const win = new WebviewWindow("settings", {
      url: "index.html?window=settings",
      title: "Настройки Genesis",
      width: 900,
      height: 650,
      minWidth: 900,
      minHeight: 650,
      maxWidth: 900,
      maxHeight: 650,
      resizable: false,
      decorations: false,
      center: true,
    });

    win.once("tauri://error", (e) => {
      console.error("Settings window:", e);
    });
  } catch (error) {
    console.error("Не удалось открыть настройки:", error);
  }
}


function SettingsWindow() {
  const [section, setSection] = useState("Общие");
  const [theme, setTheme] = useState<Theme>(readTheme);
  const [animations, setAnimations] = useState(localStorage.getItem("genesis-animations") !== "false");
  const [notifications, setNotifications] = useState(true);
  const [autoStart, setAutoStart] = useState(false);
  const [minRam, setMinRam] = useState(localStorage.getItem("genesis-min-ram") || "2");
  const [ram, setRam] = useState(localStorage.getItem("genesis-ram") || "4");
  const [playerName, setPlayerName] = useState(localStorage.getItem("genesis-player-name") || "Steve");
  const [jvmArgs, setJvmArgs] = useState(localStorage.getItem("genesis-jvm-args") || "");
  const [javaRuntimes, setJavaRuntimes] = useState<JavaRuntime[]>([]);
  const [javaPath, setJavaPath] = useState("");
  const [javaInstallVersion, setJavaInstallVersion] = useState("21");
  const [javaBusy, setJavaBusy] = useState(false);
  const [javaMessage, setJavaMessage] = useState("");
  async function refreshJava() {
    setJavaBusy(true);
    try { const items = await invoke<JavaRuntime[]>("discover_java"); setJavaRuntimes(items); const chosen = items.find(item => item.source === "Выбрана пользователем"); if (chosen) setJavaPath(chosen.path); setJavaMessage(items.length ? `Найдено Java: ${items.length}` : "Java не найдена. Установи подходящую версию ниже."); }
    catch (error) { setJavaMessage(`Ошибка поиска Java: ${String(error)}`); }
    finally { setJavaBusy(false); }
  }
  async function saveJavaPath(path: string) {
    setJavaBusy(true);
    try {
      const selected = await invoke<JavaRuntime | null>("set_java_path", { path });
      setJavaPath(selected?.path ?? "");
      setJavaMessage(selected ? `Выбрана Java ${selected.major} (${selected.architecture})` : "Включён автоматический выбор Java.");
      await refreshJava();
    } catch (error) { setJavaMessage(String(error)); }
    finally { setJavaBusy(false); }
  }
  async function installJava() {
    setJavaBusy(true); setJavaMessage(`Загрузка Java ${javaInstallVersion}…`);
    try {
      const runtime = await invoke<JavaRuntime>("install_java", { version: Number(javaInstallVersion) });
      setJavaPath(runtime.path); setJavaMessage(`Java ${runtime.major} установлена и выбрана: ${runtime.path}`);
      await refreshJava();
    } catch (error) { setJavaMessage(`Не удалось установить Java: ${String(error)}`); }
    finally { setJavaBusy(false); }
  }
  useEffect(() => { document.documentElement.dataset.theme = theme; }, [theme]);
  useEffect(() => { void refreshJava(); }, []);
  const sections = [
    { name: "Общие", icon: Settings }, { name: "Java", icon: Cpu },
    { name: "Память", icon: HardDrive }, { name: "Внешний вид", icon: Palette },
    { name: "Загрузки", icon: Download }, { name: "Профили", icon: Layers3 },
    { name: "Аккаунты", icon: UserRound }, { name: "О лаунчере", icon: Info },
  ];
  function changeTheme(value: Theme) { setTheme(value); localStorage.setItem("genesis-theme", value); }
  function toggleAnimations(value: boolean) { setAnimations(value); localStorage.setItem("genesis-animations", String(value)); }
  return <div className={`settings-window theme-${theme}`}>
    <header className="settings-titlebar"><div className="window-title" data-tauri-drag-region><span className="mini-brand">G</span><b>Настройки Genesis</b></div><button className="window-control" title="Свернуть" onMouseDown={e=>e.stopPropagation()} onClick={e=>{e.stopPropagation();void getCurrentWindow().minimize().catch(console.error)}}><Minus size={16}/></button><button className="window-control fixed-window-control" title="Размер окна фиксирован" disabled><span className="maximize-icon"/></button><button className="window-control close" title="Закрыть" onMouseDown={e=>e.stopPropagation()} onClick={e=>{e.stopPropagation();void getCurrentWindow().close().catch(console.error)}}><X size={17}/></button></header>
    <div className="settings-layout">
      <aside className="settings-sidebar"><div className="settings-label">ПАРАМЕТРЫ</div>{sections.map(({name,icon:Icon}) => <button key={name} onClick={() => setSection(name)} className={`settings-nav ${section===name?"selected":""}`}><Icon size={17}/>{name}</button>)}</aside>
      <main className="settings-content"><div className="eyebrow">GENESIS CONTROL CENTER</div><h1>{section}</h1>
        {section==="Общие" && <>
          <div className="setting-group"><h3>Язык интерфейса</h3><select defaultValue="ru"><option value="ru">🇷🇺 Русский</option><option value="en">🇬🇧 English</option></select></div>
          <div className="setting-group"><h3>Тема оформления</h3><div className="segmented"><button className={theme==="dark"?"active":""} onClick={()=>changeTheme("dark")}><Moon size={15}/> Тёмная</button><button className={theme==="light"?"active":""} onClick={()=>changeTheme("light")}><Sun size={15}/> Светлая</button></div></div>
          <Toggle label="Анимации и эффекты" description="Плавные переходы и эффекты интерфейса" value={animations} onChange={toggleAnimations}/>
          <Toggle label="Уведомления" description="Сообщать о завершении загрузок и ошибках" value={notifications} onChange={setNotifications}/>
          <Toggle label="Автозапуск" description="Запускать Genesis вместе с системой" value={autoStart} onChange={setAutoStart}/>
          <div className="setting-group"><h3>Папка Minecraft</h3><div className="path-field"><span>D:\Minecraft</span><button title="Выбрать папку"><FolderOpen size={16}/></button></div></div>
        </>}
        {section==="Java" && <>
          <div className="info-panel"><Cpu/><div><b>Java Manager</b><p>Genesis ищет Java в PATH, JAVA_HOME, реестре Windows, стандартных каталогах и собственных runtime. Для Minecraft выбирается совместимая версия автоматически.</p></div></div>
          <div className="setting-group"><h3>Дополнительные аргументы JVM</h3><textarea className="jvm-args-input" value={jvmArgs} onChange={e=>{setJvmArgs(e.target.value);localStorage.setItem("genesis-jvm-args",e.target.value)}} placeholder="Например: -XX:+UseG1GC -Duser.timezone=Europe/Moscow" rows={4}/><p className="muted-copy">Общие пользовательские параметры Java. Genesis не подставляет сюда обходные параметры. Аргументы передаются Java как отдельные параметры, без запуска через командную оболочку.</p><button className="text-button" onClick={()=>{setJvmArgs("");localStorage.removeItem("genesis-jvm-args")}}>Очистить дополнительные аргументы</button></div>
          <div className="setting-group"><div className="setting-heading-row"><h3>Обнаруженные среды Java</h3><button className="outline-button" disabled={javaBusy} onClick={()=>void refreshJava()}><RefreshCw size={14} className={javaBusy?"spin":""}/> Сканировать</button></div>
            {javaRuntimes.length===0 ? <p className="muted-copy">Java пока не обнаружена.</p> : <div className="java-runtime-list">{javaRuntimes.map(runtime=><div className="java-runtime-row" key={runtime.path}><div><b>Java {runtime.major} · {runtime.version}</b><small>{runtime.vendor} · {runtime.architecture} · {runtime.source}</small><code>{runtime.path}</code></div><button className="outline-button" disabled={javaBusy} onClick={()=>void saveJavaPath(runtime.path)}>Выбрать</button></div>)}</div>}
          </div>
          <div className="setting-group"><h3>Указать java.exe вручную</h3><div className="java-manual-row"><input value={javaPath} onChange={e=>setJavaPath(e.target.value)} placeholder="C:\\Program Files\\Java\\...\\bin\\java.exe"/><button className="outline-button" disabled={javaBusy||!javaPath.trim()} onClick={()=>void saveJavaPath(javaPath)}>Проверить и выбрать</button></div><button className="text-button" disabled={javaBusy} onClick={()=>void saveJavaPath("")}>Автоматический выбор (сбросить ручной)</button></div>
          <div className="setting-group"><h3>Установить Java Runtime</h3><p className="muted-copy">Загрузка выполняется с Eclipse Adoptium. Доступность старых выпусков зависит от поставщика.</p><div className="java-install-row"><select value={javaInstallVersion} onChange={e=>setJavaInstallVersion(e.target.value)}>{["8","9","11","16","17","21","25"].map(v=><option key={v} value={v}>Java {v}</option>)}</select><button className="red-button" disabled={javaBusy} onClick={()=>void installJava()}><Download size={15}/>{javaBusy?"Подождите…":"Скачать и установить"}</button></div></div>
          {javaMessage&&<div className="info-panel"><Info/><div>{javaMessage}</div></div>}
        </>} 
        {section==="Память" && <><div className="setting-group"><h3>Минимальная память (Xms)</h3><select value={minRam} onChange={e=>{setMinRam(e.target.value);localStorage.setItem("genesis-min-ram",e.target.value);if(Number(e.target.value)>Number(ram)){setRam(e.target.value);localStorage.setItem("genesis-ram",e.target.value)}}}>{["1","2","3","4"].map(v=><option key={v} value={v}>{v} ГБ</option>)}</select></div><div className="setting-group"><h3>Максимальная память (Xmx)</h3><select value={ram} onChange={e=>{setRam(e.target.value);localStorage.setItem("genesis-ram",e.target.value);if(Number(e.target.value)<Number(minRam)){setMinRam(e.target.value);localStorage.setItem("genesis-min-ram",e.target.value)}}}>{["2","3","4","6","8","12","16","24","32"].map(v=><option key={v} value={v}>{v} ГБ</option>)}</select></div><p className="muted-copy">Эти значения передаются Java как -Xms и -Xmx. Не выделяй игре всю физическую память: оставь запас Windows и другим приложениям.</p></>}
        {section==="Внешний вид" && <><div className="setting-group"><h3>Цветовая тема</h3><div className="segmented"><button className={theme==="dark"?"active":""} onClick={()=>changeTheme("dark")}>Тёмная</button><button className={theme==="light"?"active":""} onClick={()=>changeTheme("light")}>Светлая</button></div></div><Toggle label="Анимации интерфейса" description="Можно отключить для повышения производительности" value={animations} onChange={toggleAnimations}/></>}
        {section==="Загрузки" && <><div className="info-panel"><Download/><div><b>Менеджер загрузок</b><p>Очередь загрузок, скорость и проверка контрольных сумм появятся вместе с DownloadManager.</p></div></div><div className="setting-group"><h3>Параллельные загрузки</h3><select defaultValue="4"><option>2</option><option>4</option><option>6</option><option>8</option></select></div></>}
        {section==="Профили" && <div className="info-panel"><Layers3/><div><b>Изолированные игровые профили</b><p>Каждый профиль будет хранить свою версию, загрузчик, моды и параметры Java.</p></div></div>}
        {section==="Аккаунты" && <><div className="setting-group"><h3>Локальный ник (offline)</h3><input value={playerName} maxLength={16} onChange={e=>{setPlayerName(e.target.value);localStorage.setItem("genesis-player-name",e.target.value)}} placeholder="Steve" /></div><div className="info-panel"><UserRound/><div><b>Microsoft Account</b><p>Сейчас доступен локальный offline-запуск. Для серверов с online-mode потребуется полноценная авторизация Microsoft, Xbox Live и Minecraft Services. Пароли лаунчер не запрашивает и не хранит.</p></div></div></>}
        {section==="О лаунчере" && <div className="about-card"><div className="about-logo">G</div><h2>GENESIS</h2><p>Minecraft Launcher · версия 0.1.0</p><span className="status-chip"><Check size={13}/> Интерфейс обновлён</span></div>}
      </main>
    </div>
    <footer className="settings-footer"><span>Изменения оформления сохраняются автоматически</span><button className="red-button small" onMouseDown={e=>e.stopPropagation()} onClick={e=>{e.stopPropagation();void getCurrentWindow().close().catch(console.error)}}>Готово</button></footer>
  </div>;
}
function Toggle({label,description,value,onChange}:{label:string;description:string;value:boolean;onChange:(v:boolean)=>void}) {
  return <div className="toggle-row"><div><b>{label}</b><p>{description}</p></div><button role="switch" aria-checked={value} className={`switch ${value?"on":""}`} onClick={()=>onChange(!value)}><span/></button></div>;
}

export default function App() {
  const isSettings = new URLSearchParams(window.location.search).get("window") === "settings";
  if (isSettings) return <SettingsWindow/>;
  if (new URLSearchParams(window.location.search).get("window") === "console") return <ConsoleWindow/>;
  return <LauncherWindow/>;
}

type ConsoleLogPayload = { stream: string; line: string; timestamp: number };
type GameExitPayload = { versionId: string; success: boolean; exitCode: number | null; logPath: string; diagnosis: string[] };

async function openConsoleWindow() {
  const existing = await WebviewWindow.getByLabel("console");
  if (existing) { await existing.setFocus(); return; }
  const win = new WebviewWindow("console", { url: "index.html?window=console", title: "Genesis — Консоль разработчика", width: 980, height: 680, minWidth: 980, minHeight: 680, maxWidth: 980, maxHeight: 680, resizable: false, decorations: false, center: true });
  win.once("tauri://error", e => console.error("Console window:", e));
}

function ConsoleWindow() {
  const [lines, setLines] = useState<string[]>([]);
  const [exit, setExit] = useState<GameExitPayload | null>(null);
  useEffect(() => {
    let alive = true;
    let unlistenLog: (() => void) | undefined;
    let unlistenExit: (() => void) | undefined;
    let unlistenStarted: (() => void) | undefined;
    let unlistenStarting: (() => void) | undefined;
    let liveLogReceived = false;
    let gameStartedSinceMount = false;

    const setup = async () => {
      // Subscribe before reading snapshots so a new session cannot be overwritten by stale data.
      unlistenLog = await listen<ConsoleLogPayload>("game-log", event => {
        liveLogReceived = true;
        setLines(prev => [...prev, `[${event.payload.stream}] ${event.payload.line}`].slice(-1200));
      });
      unlistenStarting = await listen<string>("game-starting", () => {
        gameStartedSinceMount = true;
        liveLogReceived = true;
        setExit(null);
        setLines(["Новая сессия Genesis: подготовка Minecraft…"]);
      });
      unlistenStarted = await listen<string>("game-started", () => {
        gameStartedSinceMount = true;
        liveLogReceived = false;
        setExit(null);
        void invoke<string>("get_current_game_log").then(value => {
          if (alive && !liveLogReceived) setLines(value.split("\n"));
        }).catch(error => {
          if (alive) setLines([`Не удалось прочитать журнал: ${String(error)}`]);
        });
      });
      unlistenExit = await listen<GameExitPayload>("game-exited", event => setExit(event.payload));
      if (!alive) return;

      void invoke<string>("get_current_game_log").then(value => {
        if (alive && !liveLogReceived) setLines(value.split("\n"));
      }).catch(error => {
        if (alive && !liveLogReceived) setLines([`Не удалось прочитать журнал: ${String(error)}`]);
      });
      void invoke<GameExitPayload | null>("get_last_game_exit").then(value => {
        if (alive && !gameStartedSinceMount && value) setExit(value);
      }).catch(() => undefined);
    };

    void setup().catch(error => {
      if (alive) setLines([`Не удалось подключить консоль: ${String(error)}`]);
    });
    return () => {
      alive = false;
      unlistenLog?.();
      unlistenExit?.();
      unlistenStarted?.();
      unlistenStarting?.();
    };
  }, []);
  return <div className="console-window"><header className="console-header"><div data-tauri-drag-region><span className="console-dot"/><div><b>GENESIS DEVELOPER CONSOLE</b><small>Журнал запуска · Java stdout/stderr · диагностика</small></div></div><div className="console-window-controls"><button title="Свернуть" onMouseDown={e=>e.stopPropagation()} onClick={e=>{e.stopPropagation();void getCurrentWindow().minimize().catch(console.error)}}><Minus size={16}/></button><button title="Размер окна фиксирован" disabled><span className="maximize-icon"/></button><button title="Закрыть" onMouseDown={e=>e.stopPropagation()} onClick={e=>{e.stopPropagation();void getCurrentWindow().close().catch(console.error)}}><X size={17}/></button></div></header>
    {exit && <section className={`crash-report ${exit.success ? "clean" : "failed"}`}><b>{exit.success ? "Игра завершилась" : "Обнаружено аварийное завершение"} · {exit.versionId}</b><span>Код выхода: {exit.exitCode ?? "не получен"}</span><div>{exit.diagnosis.map((tip,i)=><p key={i}>{tip}</p>)}</div><small>Лог: {exit.logPath}</small></section>}
    <div className="console-toolbar"><span>LIVE LOG</span><button onClick={()=>void invoke<string>("get_current_game_log").then(v=>setLines(v.split("\n")))}><RefreshCw size={13}/> Обновить журнал</button><button onClick={()=>void navigator.clipboard.writeText(lines.join("\n"))}>Копировать</button></div>
    <pre className="console-output">{lines.length ? lines.join("\n") : "Ожидание событий Genesis…"}</pre>
  </div>;
}

function LauncherWindow() {
  const [page,setPage] = useState<Page>("home");
  const [manifest,setManifest] = useState<VersionManifest|null>(null);
  const [selected,setSelected] = useState("latest");
  const [loading,setLoading] = useState(false);
  const [error,setError] = useState("");
  const [theme,setTheme] = useState<Theme>(readTheme);
  const [playerName,setPlayerName] = useState(localStorage.getItem("genesis-player-name") || "Steve");
  const [search,setSearch] = useState("");
  const [toast,setToast] = useState("");
  const [profile,setProfile] = useState("Основной профиль");
  const [filter,setFilter] = useState("Все");
  const [scanReport,setScanReport] = useState<ScanReport|null>(null);
  const [scanLoading,setScanLoading] = useState(false);
  const [importingId,setImportingId] = useState<string|null>(null);
  const [imported,setImported] = useState<ImportedInstance[]>([]);
  const [customMinecraftRoot,setCustomMinecraftRoot] = useState("");
  const [skinName,setSkinName] = useState("");
  const [skinProfile,setSkinProfile] = useState<{name:string;uuid:string;skinUrl:string;avatarUrl:string}|null>(null);
  const [skinLoading,setSkinLoading] = useState(false);
  const [skinError,setSkinError] = useState("");
  const [telemetry,setTelemetry] = useState<{connected:boolean;fps:number|null;frameTimeMs:number|null;cpuPercent:number|null;memoryMb:number|null;updatedAt:number|null;message:string}|null>(null);
  const [launching,setLaunching] = useState(false);
  const [launchProgress,setLaunchProgress] = useState<LaunchProgressPayload|null>(null);
  const [launchSpeedLabel,setLaunchSpeedLabel] = useState("Ожидает запуска");
  const speedSamplesRef = useRef<Array<{ at:number; bytesPerSec:number }>>([]);
  const lastSpeedUiUpdateRef = useRef(0);
  const [cancelRequested,setCancelRequested] = useState(false);
  const [gameRunning,setGameRunning] = useState(false);
  const [crash,setCrash] = useState<GameExitPayload|null>(null);
  const [multiplayerStatus,setMultiplayerStatus] = useState<{minecraftRoot:string;authlibPath:string;authlibExists:boolean;authlibSha1:string|null;backupPath:string;backupExists:boolean;backupSha1:string|null;replacementApplied:boolean;modsPath:string;installedMods:string[];diagnostics:string[]}|null>(null);
  const [authlibSource,setAuthlibSource] = useState("");
  const [fixBusy,setFixBusy] = useState(false);
  const [fixMessage,setFixMessage] = useState("");
  const [fixDiagnostics,setFixDiagnostics] = useState<string[]>([]);
  const selectedVersion = selected==="latest" ? manifest?.latest.release : selected;
  // Filter the complete manifest before limiting the visible rows; otherwise old releases such as 1.16.5 are unreachable.
  const versions = useMemo(()=> (manifest?.versions??[]).filter(v => (filter==="Все" || (filter==="Релизы" ? v.type==="release" : v.type==="snapshot")) && v.id.toLowerCase().includes(search.toLowerCase())),[manifest,filter,search]);
  useEffect(() => { if (page === "fixes") void refreshMultiplayerStatus(); }, [page]);
  async function loadManifest() {
    setLoading(true); setError("");
    try { setManifest(await invoke<VersionManifest>("get_version_manifest")); }
    catch(e) { setError(String(e)); }
    finally { setLoading(false); }
  }
  async function lookupSkin() {
    setSkinLoading(true); setSkinError(""); setSkinProfile(null);
    try { setSkinProfile(await invoke<{name:string;uuid:string;skinUrl:string;avatarUrl:string}>("lookup_player_profile", { username: skinName })); }
    catch(e) { setSkinError(String(e)); }
    finally { setSkinLoading(false); }
  }
  async function refreshTelemetry() {
    try { setTelemetry(await invoke<{connected:boolean;fps:number|null;frameTimeMs:number|null;cpuPercent:number|null;memoryMb:number|null;updatedAt:number|null;message:string}>("get_game_telemetry")); }
    catch(e) { setTelemetry({connected:false,fps:null,frameTimeMs:null,cpuPercent:null,memoryMb:null,updatedAt:null,message:String(e)}); }
  }
  async function scanLibrary() {
    setScanLoading(true);
    try {
      const report = await invoke<ScanReport>("scan_minecraft_locations", { request: { includeStandardLocations: true, extraRoots: customMinecraftRoot.trim() ? [customMinecraftRoot.trim()] : [] } });
      setScanReport(report);
      if (report.instances.length === 0) notify("Установки Minecraft не найдены. Можно будет добавить папку вручную.");
      else notify(`Найдено установок: ${report.instances.length}`);
    } catch (e) { notify(`Ошибка сканирования: ${String(e)}`); }
    finally { setScanLoading(false); }
  }
  async function importDetected(item: DetectedInstance) {
    setImportingId(item.id);
    try {
      const result = await invoke<ImportedInstance>("import_minecraft_instance", {
        options: { detectedId: item.id, instanceName: item.displayName, copyMods: true, copyConfig: true, copyResourcepacks: true, copyShaderpacks: true, copyWorlds: false },
        detected: item
      });
      setImported(await invoke<ImportedInstance[]>("get_library_instances"));
      notify(`Импортировано: ${result.name}`);
    } catch (e) { notify(`Ошибка импорта: ${String(e)}`); }
    finally { setImportingId(null); }
  }
  async function refreshMultiplayerStatus() {
    try { setMultiplayerStatus(await invoke<NonNullable<typeof multiplayerStatus>>("get_multiplayer_fix_status")); }
    catch (e) { setFixMessage(`Не удалось проверить Multiplayer Fix: ${String(e)}`); }
  }
  async function runMultiplayerDiagnostics() {
    setFixBusy(true); setFixMessage("");
    try { setFixDiagnostics(await invoke<string[]>("diagnose_multiplayer_fix")); await refreshMultiplayerStatus(); }
    catch (e) { setFixMessage(String(e)); }
    finally { setFixBusy(false); }
  }
  async function chooseAuthlibFile() {
    try {
      const path = await invoke<string | null>("pick_authlib_file");
      if (path) setAuthlibSource(path);
    } catch (e) { setFixMessage(String(e)); }
  }
  async function applyAuthlibFix() {
    if (!authlibSource.trim()) { setFixMessage("Укажи полный путь к исправленному authlib JAR/ZIP."); return; }
    setFixBusy(true); setFixMessage("");
    try {
      const result = await invoke<{message:string;targetPath:string;backupPath:string;originalSha1:string;replacementSha1:string}>("apply_authlib_fix", { sourcePath: authlibSource.trim() });
      setFixMessage(`${result.message}\nSHA-1 оригинала: ${result.originalSha1}\nSHA-1 исправления: ${result.replacementSha1}`);
      setAuthlibSource(""); await refreshMultiplayerStatus();
    } catch (e) { setFixMessage(`Не удалось применить Authlib Fix: ${String(e)}`); }
    finally { setFixBusy(false); }
  }
  async function rollbackMultiplayerFixes() {
    setFixBusy(true); setFixMessage("");
    try {
      const result = await invoke<string>("rollback_multiplayer_fixes");
      localStorage.removeItem("genesis-jvm-args");
      setFixMessage(`${result}\nДополнительные JVM-аргументы Genesis очищены. Установленные вручную моды не удалялись.`);
      await refreshMultiplayerStatus();
    } catch (e) { setFixMessage(`Откат остановлен: ${String(e)}`); }
    finally { setFixBusy(false); }
  }

  async function launchSelectedGame() {
    if (launching) {
      setCancelRequested(true);
      try { await invoke("cancel_game_launch"); notify("Отмена запрошена — завершаем текущую загрузку файла…"); }
      catch (e) { setCancelRequested(false); notify(String(e)); }
      return;
    }
    const versionId = selectedVersion;
    console.log("[GENESIS] Выбрана версия:", selected, "| Передаётся:", versionId);
    notify(`Передаём в запуск: Minecraft ${versionId}`);
    if (!versionId) { notify("Сначала дождись загрузки списка версий"); return; }
    const minRamGb = Number(localStorage.getItem("genesis-min-ram") || "2");
    const maxRamGb = Number(localStorage.getItem("genesis-ram") || "4");
    const playerName = localStorage.getItem("genesis-player-name") || "Steve";
    setLaunching(true);
    setCancelRequested(false);
    speedSamplesRef.current = [];
    lastSpeedUiUpdateRef.current = 0;
    setLaunchSpeedLabel("Расчёт скорости…");
    setLaunchProgress({percent:0,stage:"Подготовка",currentFile:"Начинаем подготовку Minecraft",speedBytesPerSec:0,completed:0,total:0});
    try {
      const result = await invoke<{versionId:string;gameDir:string;logPath:string;mode:string}>("launch_game", { versionId, minRamGb, maxRamGb, playerName, jvmArgs: localStorage.getItem("genesis-jvm-args") || "" });
      setLaunchProgress(null);
      setLaunchSpeedLabel("Ожидает запуска");
      notify(`Minecraft ${result.versionId} запускается · ${result.mode}`);
    } catch (e) {
      const message = String(e);
      setGameRunning(false);
      setLaunchProgress(null);
      setLaunchSpeedLabel("Ожидает запуска");
      if (message.toLowerCase().includes("отменена пользователем")) notify("Загрузка Minecraft отменена. Уже проверенные файлы сохранены.");
      else { notify(`Не удалось запустить игру: ${message}`); void openConsoleWindow(); }
    } finally { setLaunching(false); setCancelRequested(false); }
  }
  useEffect(()=>{
    let unlisten:(()=>void)|undefined; let alive=true;
    void listen<LaunchProgressPayload>("launch-progress",event=>{
      const payload = event.payload;
      setLaunchProgress(payload);
      const now = Date.now();
      const samples = speedSamplesRef.current.filter(sample => now - sample.at <= 3000);
      if (payload.speedBytesPerSec > 0) samples.push({ at: now, bytesPerSec: payload.speedBytesPerSec });
      speedSamplesRef.current = samples;
      if (samples.length >= 2) {
        if (now - lastSpeedUiUpdateRef.current >= 1000) {
          const average = samples.reduce((sum, sample) => sum + sample.bytesPerSec, 0) / samples.length;
          setLaunchSpeedLabel(formatSpeed(average));
          lastSpeedUiUpdateRef.current = now;
        }
      } else if (samples.length === 1) {
        setLaunchSpeedLabel("Расчёт скорости…");
      } else {
        setLaunchSpeedLabel(payload.stage.toLowerCase().includes("ожидан") ? "Ожидание данных" : "Расчёт скорости…");
      }
    }).then(fn=>{unlisten=fn;if(!alive)fn();});
    return()=>{alive=false;unlisten?.();};
  },[]);
  useEffect(()=>{void loadManifest(); void invoke<ImportedInstance[]>("get_library_instances").then(setImported).catch(e=>console.warn("Library catalog:",e)); void refreshTelemetry(); const timer=window.setInterval(()=>void refreshTelemetry(),2000); return()=>window.clearInterval(timer)},[]);
  useEffect(()=>{
    let unlisten: (()=>void) | undefined;
    let alive = true;
    void listen<string>("game-started", () => {
      if (!alive) return;
      setGameRunning(true);
      setCrash(null);
      setLaunchProgress(null);
      setLaunchSpeedLabel("Игра запущена");
    }).then(fn => { unlisten = fn; if (!alive) fn(); });
    return () => { alive = false; unlisten?.(); };
  },[]);
  useEffect(()=>{
    let unlisten: (()=>void) | undefined;
    let alive = true;
    void listen<GameExitPayload>("game-exited", event => {
      setCrash(event.payload);
      setGameRunning(false);
      if (!event.payload.success) { notify("Minecraft завершился с ошибкой. Открываю консоль диагностики."); void openConsoleWindow(); }
      else notify("Minecraft завершил работу.");
    }).then(fn => { unlisten = fn; if (!alive) fn(); });
    return () => { alive = false; unlisten?.(); };
  },[]);
  useEffect(()=>{document.documentElement.dataset.theme=theme},[theme]);
  useEffect(()=>{const onStorage=()=>{setTheme(readTheme());setPlayerName(localStorage.getItem("genesis-player-name") || "Steve")};window.addEventListener("storage",onStorage);return()=>window.removeEventListener("storage",onStorage)},[]);
  function notify(message:string){setToast(message);window.setTimeout(()=>setToast(""),2800)}
  function formatSpeed(bytes:number){ if(!bytes || !Number.isFinite(bytes))return "Расчёт скорости…"; if(bytes>=1024*1024)return `${(bytes/1024/1024).toFixed(1)} МБ/с`; if(bytes>=1024)return `${(bytes/1024).toFixed(0)} КБ/с`; return `${Math.max(1,Math.round(bytes))} Б/с`; }
  function changeTheme(){const next=theme==="dark"?"light":"dark";setTheme(next);localStorage.setItem("genesis-theme",next)}
  const goSettings=()=>openSettings();
  return <div className={`launcher theme-${theme}`}>
    <aside className="sidebar">
      <div className="brand"><div className="brand-mark">G</div><div><b>GENESIS</b><span>MINECRAFT LAUNCHER</span></div></div>
      <div className="nav-caption">ИГРОВОЕ ПРОСТРАНСТВО</div>
      <nav>{navItems.map(({id,label,icon:Icon})=><button key={id} className={`nav-item ${page===id?"active":""}`} onClick={()=>setPage(id)}><Icon size={19}/><span>{label}</span></button>)}</nav>
      <div className="sidebar-bottom"><div className="sidebar-art"/><div className="launcher-version"><span className="online-dot"/>Genesis v0.1.0<small>Актуальная версия</small></div></div>
    </aside>
    <main className="main-area">
      <header className="topbar">
        <div className="searchbox"><Search size={17}/><input value={search} onChange={e=>{setSearch(e.target.value);if(page!=="mods"&&page!=="profiles")setPage("mods")}} placeholder="Поиск по модам, версиям и сборкам..."/></div>
        <div className="titlebar-drag-space" data-tauri-drag-region/>
        <div className="top-actions"><button className="icon-quiet" onClick={()=>notify("Уведомлений пока нет")}><Bell size={18}/><i/></button><button className="icon-quiet" title="Консоль разработчика" onClick={()=>void openConsoleWindow()}><Terminal size={18}/></button><button className="account-chip" onClick={()=>void openSettings()}><div className="steve-avatar">{playerName.slice(0,1).toUpperCase()}</div><span><b>{playerName}</b><small><i/> Offline <ChevronDown size={12}/></small></span></button><button className="icon-quiet" title="Переключить тему" onClick={changeTheme}>{theme==="dark"?<Sun size={17}/>:<Moon size={17}/>}</button><button className="window-control" onMouseDown={e=>e.stopPropagation()} onClick={e=>{e.stopPropagation();void getCurrentWindow().minimize().catch(console.error)}}><Minus size={16}/></button><button className="window-control fixed-window-control" title="Размер окна Genesis фиксирован" aria-label="Размер окна фиксирован" disabled><span className="maximize-icon"/></button><button className="window-control close" onMouseDown={e=>e.stopPropagation()} onClick={e=>{e.stopPropagation();void getCurrentWindow().close().catch(console.error)}}><X size={18}/></button></div>
      </header>
      {page==="home"&&<div className="page-scroll home-page">
        <section className="hero-banner"><div className="hero-shade"/><div className="hero-copy"><div className="hero-kicker"><span/> ТВОЯ ВСЕЛЕННАЯ MINECRAFT</div><h1>ТВОЙ МИР.<br/><em>ТВОИ ПРАВИЛА.</em></h1><p>Погружайся в мир Minecraft с Genesis!</p><div className="launch-controls-row">
          <div className={`launch-progress-card ${launching?"is-active":"is-idle"}`} aria-live="polite">
            <div className="launch-progress-top"><b>{launching ? (launchProgress?.stage ?? "Подготовка") : "ГОТОВ К ЗАПУСКУ"}</b><strong>{launching ? `${launchProgress?.percent ?? 0}%` : ""}</strong></div>
            <div className="launch-progress-track"><span style={{width:`${launching ? (launchProgress?.percent ?? 0) : 0}%`}}/></div>
            <div className="launch-progress-bottom"><span title={launchProgress?.currentFile}>{launching ? (launchProgress?.currentFile ?? "Подготовка Minecraft") : "Выбери версию и нажми PLAY"}</span><b>{launching ? launchSpeedLabel : "Ожидает запуска"}</b></div>
            {launching && (launchProgress?.total ?? 0)>0&&<small>{launchProgress!.completed.toLocaleString("ru-RU")} / {launchProgress!.total.toLocaleString("ru-RU")} файлов</small>}
          </div>
          <div className="version-picker"><Blocks size={18}/><select value={selected} disabled={launching||gameRunning} onChange={e=>setSelected(e.target.value)}><option value="latest">{`Minecraft ${manifest?.latest.release??"Загрузка..."}`}</option>{selected!=="latest"&&!(manifest?.versions??[]).some(v=>v.id===selected)&&<option value={selected}>Minecraft {selected}</option>}{(manifest?.versions??[]).filter(v=>v.type==="release").map(v=><option key={v.id} value={v.id}>Minecraft {v.id}</option>)}</select><ChevronDown size={15}/></div>
          <button className={`play-button ${launching?"is-cancelling":""}`} onClick={()=>void launchSelectedGame()} disabled={gameRunning||(!launching&&!selectedVersion)}>
            {launching?<X size={18}/>:<Play size={18} fill="currentColor"/>}
            {launching?(cancelRequested?"ОТМЕНЯЕМ…":"ОТМЕНА"):gameRunning?"ЗАПУЩЕНА":"PLAY"}
          </button>
        </div>
        <small className="launch-mode-note">Первый запуск скачает игровые файлы. Vanilla · offline.</small>{crash&&!crash.success&&<button className="crash-shortcut" onClick={()=>void openConsoleWindow()}><Activity size={14}/> Диагностика последнего запуска</button>}</div><div className="hero-caption">GENESIS WORLD · BUILD YOUR STORY</div></section>
        <section className="stats-grid"><Stat icon={<Blocks/>} label="Последняя версия" value={manifest?.latest.release??"—"} sub={manifest?"Официальный манифест":"Загрузка манифеста"} tone="green"/><Stat icon={<Puzzle/>} label="Установленные моды" value="—" sub="Менеджер модов ещё не подключён" tone="blue"/><Stat icon={<Clock3/>} label="Время в игре" value="—" sub="Статистика появится позже" tone="purple"/></section>
        <div className="lower-grid"><section className="panel worlds-panel"><div className="panel-heading"><div><span className="red-mark"/> <b>Недавние миры</b></div><button onClick={()=>setPage("profiles")}>Открыть все <ChevronRight size={14}/></button></div><div className="world-cards"><WorldCard image="world-one" title="Выживание" meta="Основной профиль · Vanilla"/><WorldCard image="world-two" title="Новый мир" meta="Профиль для экспериментов"/><WorldCard image="world-three" title="Приключение" meta="Скоро появится"/></div></section><section className="panel news-panel"><div className="panel-heading"><div><span className="red-mark"/><b>Новости</b></div><button onClick={()=>setPage("news")}>Все новости <ChevronRight size={14}/></button></div><div className="news-thumb"/><b className="news-title">Твой следующий мир начинается здесь</b><p>Следи за обновлениями Genesis и Minecraft.</p><span className="news-date">GENESIS · НОВОСТИ</span></section></div>
      </div>}
      {page==="profiles"&&<div className="page-scroll subpage"><div className="page-heading"><div className="eyebrow">ТВОИ ИГРОВЫЕ КОНФИГУРАЦИИ</div><h1>Профили</h1><p>Отдельные игровые окружения для разных приключений.</p></div><div className="profile-grid"><article className="profile-card featured"><div className="profile-cover"/><span className="profile-badge">АКТИВНЫЙ</span><h3>Основной профиль</h3><p>Minecraft {manifest?.latest.release??"—"} · Vanilla</p><div className="profile-meta"><span><Blocks size={14}/> Чистая игра</span><span><HardDrive size={14}/> По умолчанию</span></div><button className="outline-button" onClick={()=>notify("Редактор профиля будет подключён вместе с системой профилей")}>Управление профилем</button></article><article className="profile-card create-profile"><div className="create-plus">+</div><h3>Создать профиль</h3><p>Собери отдельную конфигурацию Minecraft.</p><button className="red-button" onClick={()=>notify("Создание профилей появится в следующем этапе")}>Новый профиль</button></article></div></div>}
      {page==="mods"&&<div className="page-scroll subpage">
        <div className="page-heading"><div className="eyebrow">GENESIS MOD CATALOG</div><h1>Моды</h1><p>Каталог модификаций для выбранного игрового профиля и модпака.</p></div>
        <section className="panel multiplayer-catalog">
          <div className="panel-heading"><b>Каталог модов</b><span>Fabric · Forge · NeoForge · Quilt</span></div>
          <p className="muted-copy">Здесь будут поиск и фильтры по версии Minecraft, загрузчику и категории. Установка должна выполняться в выбранный профиль, не в общую папку .minecraft.</p>
          <div className="info-panel"><Puzzle/><div><b>Следующий этап — подключение Modrinth</b><p>Добавим поиск проектов, карточки модов, проверку совместимости, зависимости, установку, обновление, отключение и удаление.</p></div></div>
        </section>
      </div>}      {page==="fixes"&&<div className="page-scroll subpage"><div className="page-heading"><div className="eyebrow">GENESIS FIX CENTER</div><h1>Исправления</h1><p>Диагностика Minecraft, восстановление файлов и инструменты устранения проблем.</p></div><div className="info-panel"><Info/><div><b>Authlib Fix пока не подтверждён</b><p>Сначала изучим журнал игры и проверим фактические файлы. Автоматически повторять неудачную замену не будем.</p></div></div>
        <section className="panel multiplayer-fix-panel"><div className="multiplayer-fix-heading"><div><span className="eyebrow">AUTHLIB FIX · ЭКСПЕРИМЕНТАЛЬНО</span><h2>Проверка Authlib 2.1.28</h2><p>Предыдущая попытка не устранила проблему. Повторное применение временно приостановлено до проверки логов и исходных файлов.</p></div><span className="status-chip">{multiplayerStatus?.replacementApplied?"Исправление активно":multiplayerStatus?.authlibExists?"Готов к проверке":"Authlib не найдена"}</span></div>
          <div className="multiplayer-path-grid"><div><small>Игровая папка</small><code>{multiplayerStatus?.minecraftRoot??"Проверка…"}</code></div><div><small>Целевая библиотека</small><code>{multiplayerStatus?.authlibPath??"Проверка…"}</code></div><div><small>Резервная копия</small><code>{multiplayerStatus?.backupPath??"Проверка…"}</code></div></div>
          <div className="setting-group authlib-source-field"><label htmlFor="authlib-source">Путь к исправленному файлу (.jar или .zip)</label><div className="java-manual-row"><input id="authlib-source" value={authlibSource} onChange={e=>setAuthlibSource(e.target.value)} placeholder="C:\Users\...\authlib-2.1.28-workaround.zip"/><button className="outline-button" disabled={fixBusy} onClick={()=>void chooseAuthlibFile()}><FolderOpen size={14}/> Выбрать файл</button><button className="outline-button" disabled onClick={()=>void applyAuthlibFix()}>Применение приостановлено</button></div><p className="muted-copy">Укажи файл вручную из Проводника. Genesis не загружает workaround из непроверенных источников. Игра должна быть закрыта.</p></div>
          <div className="multiplayer-action-row"><button className="outline-button" disabled={fixBusy} onClick={()=>void refreshMultiplayerStatus()}><RefreshCw size={14}/> Проверить наличие</button><button className="outline-button" disabled={fixBusy} onClick={()=>void runMultiplayerDiagnostics()}><ShieldCheck size={14}/> Диагностика</button><button className="red-button" disabled={fixBusy} onClick={()=>void rollbackMultiplayerFixes()}>Единый откат</button></div>
          {fixMessage&&<div className="info-panel"><Info/><div className="multiline-message">{fixMessage}</div></div>}
          {fixDiagnostics.length>0&&<div className="diagnostic-list">{fixDiagnostics.map((line,i)=><p key={i}>{line}</p>)}</div>}
          {multiplayerStatus&&<div className="authlib-status-grid"><span>Authlib: <b>{multiplayerStatus.authlibExists?"найдена":"не найдена"}</b></span><span>SHA-1: <code>{multiplayerStatus.authlibSha1??"—"}</code></span><span>SHA-1 backup: <code>{multiplayerStatus.backupSha1??"—"}</code></span><span>Backup: <b>{multiplayerStatus.backupExists?"есть":"нет"}</b></span><span>Мод установлен: <b>{multiplayerStatus.installedMods.length?multiplayerStatus.installedMods.length:"не обнаружен"}</b></span></div>}
        </section>
        <section className="panel multiplayer-catalog"><div className="panel-heading"><b>Multiplayer Mods · каталог ссылок</b><span>Без автозагрузки</span></div><p className="muted-copy">Ссылки ведут на страницы авторов/проектов. Перед установкой проверь loader и версию игры. Наличие проверяется по имени JAR в .minecraft\mods; это предварительная проверка, не аудит кода мода.</p>
          <div className="multiplayer-mod-row"><div><b>MultiOfflineFix</b><small>Minecraft 1.16.5 · Fabric / Forge сборки проекта</small><span>{multiplayerStatus?.installedMods.some(n=>n.toLowerCase().includes("multiofflinefix"))?"Обнаружен в mods":"Не обнаружен по имени файла"}</span></div><a href="https://github.com/MCTeamPotato/MultiOfflineFix/releases" target="_blank" rel="noreferrer">Открыть релизы <ExternalLink size={13}/></a></div>
          <div className="multiplayer-mod-row"><div><b>Offline Multiplayer</b><small>Отдельный Fabric-проект; сверяй совместимость перед установкой</small><span>{multiplayerStatus?.installedMods.some(n=>n.toLowerCase().includes("offline-multiplayer"))?"Обнаружен в mods":"Не обнаружен по имени файла"}</span></div><a href="https://github.com/ChickenPige0n/offline-multiplayer-fabric" target="_blank" rel="noreferrer">Открыть проект <ExternalLink size={13}/></a></div>
          <div className="multiplayer-mod-row"><div><b>ForceAccessServer</b><small>Проект заявляет поддержку Forge/Fabric; проверь README и нужную версию</small><span>{multiplayerStatus?.installedMods.some(n=>n.toLowerCase().includes("forceaccessserver"))?"Обнаружен в mods":"Не обнаружен по имени файла"}</span></div><a href="https://github.com/MrXiaoM/ForceAccessServer" target="_blank" rel="noreferrer">Открыть проект <ExternalLink size={13}/></a></div>
          <div className="multiplayer-mod-row"><div><b>Multiplayer Fix</b><small>Forge / Fabric · 1.16.5 и 1.16.4 (смотри конкретный файл)</small><span>{multiplayerStatus?.installedMods.some(n=>n.toLowerCase().includes("multiplayerfix"))?"Обнаружен в mods":"Не обнаружен по имени файла"}</span></div><a href="https://www.curseforge.com/minecraft/mc-mods/multiplayer-fix/files/all" target="_blank" rel="noreferrer">Открыть файлы <ExternalLink size={13}/></a></div>
        </section>
        <section className="panel offline-start-panel"><div className="eyebrow">OFFLINE-START · ИНСТРУКЦИЯ</div><h2>Временный запуск без интернета</h2><ol><li>Полностью закрой Minecraft.</li><li>Временно отключи интернет и запусти 1.16.5.</li><li>Дождись главного меню, затем восстанови подключение.</li><li>Проверь доступность сетевой игры и чата. Метод нестабилен и не гарантирует результат.</li></ol></section>
        <div className="info-panel"><ShieldCheck/><div><b>Безопасность и откат</b><p>Genesis не меняет настройки Microsoft/Xbox, не отключает проверку сессии и не удаляет моды. Единый откат восстанавливает только оригинальную authlib из проверенной резервной копии и очищает пользовательское поле JVM-аргументов Genesis.</p></div></div>
      </div>}
      {page==="library"&&<div className="page-scroll subpage">
        <div className="page-heading"><div className="eyebrow">GENESIS INSTANCE MANAGER</div><h1>Библиотека</h1><p>Найди установки из TLauncher и других .minecraft. Исходные файлы не изменяются.</p></div>
        <div className="library-toolbar"><div><b>Обнаружение Minecraft</b><span>Стандартные пути Windows и Linux · данные TLauncher находятся в .minecraft</span></div><button className="red-button" onClick={()=>void scanLibrary()} disabled={scanLoading}><RefreshCw size={15} className={scanLoading?"spin":""}/>{scanLoading?"Сканирование…":"Сканировать .minecraft"}</button></div>
        <div className="custom-root-field"><label htmlFor="custom-minecraft-root">Дополнительная папка .minecraft (необязательно)</label><input id="custom-minecraft-root" value={customMinecraftRoot} onChange={e=>setCustomMinecraftRoot(e.target.value)} placeholder="Например: D:\\Games\\.minecraft"/></div>
        {scanReport&&<><div className="library-summary"><span>Папок проверено: <b>{scanReport.rootsScanned.length}</b></span><span>Установок найдено: <b>{scanReport.instances.length}</b></span></div>{scanReport.instances.length===0?<div className="info-panel"><FolderOpen/><div><b>Установки не найдены</b><p>Проверь, что TLauncher уже запускал Minecraft и создал .minecraft/versions.</p></div></div>:<div className="detected-grid">{scanReport.instances.map(item=><article className="detected-card" key={item.id}><div className="detected-card-top"><span className="detected-loader">{item.loader}</span><span className="detected-source">{item.source}</span></div><h3>{item.displayName}</h3><p>{item.sourceRoot}</p><div className="detected-meta"><span>{item.versionId}</span><span>{item.modsCount} модов</span><span>{item.worldsCount} миров</span></div>{item.warnings.length>0&&<small className="detected-warning">{item.warnings[0]}</small>}<button className="outline-button" disabled={importingId===item.id} onClick={()=>void importDetected(item)}>{importingId===item.id?"Импорт…":"Импортировать в Genesis"}</button></article>)}</div>}{scanReport.warnings.map((w,i)=><p className="muted-copy" key={i}>{w}</p>)}</>}
        {imported.length>0&&<section className="panel imported-panel"><div className="panel-heading"><b>Импортировано в Genesis</b><span>{imported.length}</span></div>{imported.map(item=><div className="imported-row" key={item.id}><div><b>{item.name}</b><small>{item.path}</small></div><span className="status-chip"><Check size={13}/> Готово</span></div>)}</section>}
        <div className="info-panel"><ShieldCheck/><div><b>Безопасный импорт</b><p>Копируются файлы выбранной версии и выбранные игровые папки. Оригинальная .minecraft не перемещается и не редактируется. Миры по умолчанию не копируются, чтобы избежать случайного дублирования общих сохранений.</p></div></div>
      </div>}
      {page==="news"&&<div className="page-scroll subpage"><div className="page-heading"><div className="eyebrow">GENESIS NEWSROOM</div><h1>Новости</h1><p>Подборка официальных новостей и обновлений Minecraft.</p></div><article className="feature-news"><div className="feature-news-image"/><div><span className="eyebrow">GENESIS · DEVLOG</span><h2>Твой следующий мир начинается здесь</h2><p>Genesis развивается: библиотека инстансов, просмотр скинов, новости и инструменты производительности. Следи за обновлениями проекта.</p><span className="news-date">ДНЕВНИК РАЗРАБОТКИ</span></div></article><div className="news-grid"><a className="news-card" href="https://www.minecraft.net/en-us/article" target="_blank" rel="noreferrer"><span className="news-card-art news-art-one"><Newspaper size={30}/></span><span className="eyebrow">MINECRAFT.NET</span><h3>Официальные новости Minecraft</h3><p>Анонсы обновлений, события и материалы от команды Minecraft.</p><b>Читать на Minecraft.net <ExternalLink size={13}/></b></a><a className="news-card" href="https://www.minecraft.net/en-us/updates" target="_blank" rel="noreferrer"><span className="news-card-art news-art-two"><Blocks size={30}/></span><span className="eyebrow">GAME UPDATES</span><h3>Обновления игры</h3><p>Информация о релизах, снапшотах и содержимом обновлений.</p><b>Смотреть обновления <ExternalLink size={13}/></b></a><a className="news-card" href="https://www.minecraft.net/en-us/article" target="_blank" rel="noreferrer"><span className="news-card-art news-art-three"><Gamepad2 size={30}/></span><span className="eyebrow">COMMUNITY</span><h3>Истории сообщества</h3><p>Постройки, творческие проекты и истории игроков.</p><b>Открыть материалы <ExternalLink size={13}/></b></a></div><div className="info-panel"><ShieldCheck/><div><b>Источники новостей</b><p>Ссылки ведут на официальный сайт Minecraft. Автоматическая RSS-лента и персональная выдача будут подключены отдельно; здесь не показываются выдуманные заголовки или даты.</p></div></div></div>}
      {page==="skins"&&<div className="page-scroll subpage"><div className="page-heading"><div className="eyebrow">PLAYER IDENTITY</div><h1>Скины игроков</h1><p>Найди публичный профиль Minecraft и посмотри его текущий скин.</p></div><section className="skin-search panel"><div className="skin-search-copy"><div className="skin-orbit"><Shirt size={30}/></div><div><h2>Кто сегодня твой персонаж?</h2><p>Введи точный Minecraft Java ник. Профиль ищется через официальный Mojang API.</p></div></div><form className="skin-form" onSubmit={e=>{e.preventDefault();void lookupSkin()}}><input value={skinName} onChange={e=>setSkinName(e.target.value)} placeholder="Например, Notch" maxLength={16}/><button className="red-button" disabled={skinLoading||!skinName.trim()}>{skinLoading?"Поиск…":"Найти игрока"}<SearchCheck size={15}/></button></form>{skinError&&<div className="error-box">{skinError}</div>}</section>{skinProfile&&<section className="skin-result panel"><div className="skin-render"><img src={skinProfile.skinUrl} alt={`Скин ${skinProfile.name}`} /><span>ТЕКУЩИЙ ОБРАЗ</span></div><div className="skin-details"><div className="skin-player"><img src={skinProfile.avatarUrl} alt=""/><div><h2>{skinProfile.name}</h2><span>Java Edition · Mojang profile</span></div></div><div className="uuid-line"><small>UUID</small><code>{skinProfile.uuid}</code><button className="outline-button" onClick={()=>{void navigator.clipboard.writeText(skinProfile.uuid);notify("UUID скопирован")}}>Копировать</button></div><a className="outline-button" href={`https://namemc.com/profile/${skinProfile.uuid}`} target="_blank" rel="noreferrer">Открыть профиль NameMC <ExternalLink size={14}/></a><p className="muted-copy">Предпросмотр использует Crafatar. Genesis не загружает и не изменяет скин в аккаунте.</p></div></section>}</div>}
      {page==="performance"&&<div className="page-scroll subpage"><div className="page-heading"><div className="eyebrow">LIVE GAME TELEMETRY</div><h1>Мониторинг FPS</h1><p>Компактная панель производительности с автоматическим обновлением.</p></div><section className="fps-hero panel"><div className="fps-heading"><div><span className="eyebrow">ТЕКУЩАЯ СЕССИЯ</span><h2>{telemetry?.connected?"Игра передаёт данные":"Ожидание игры"}</h2></div><span className={`telemetry-state ${telemetry?.connected?"connected":"disconnected"}`}><i/>{telemetry?.connected?"LIVE":"НЕ ПОДКЛЮЧЕНО"}</span></div><div className="fps-main"><div className="fps-value">{telemetry?.fps??"—"}<small>FPS</small></div><div className="fps-substats"><div><span>Время кадра</span><b>{telemetry?.frameTimeMs!=null?`${telemetry.frameTimeMs.toFixed(1)} ms`:"—"}</b></div><div><span>CPU процесса</span><b>{telemetry?.cpuPercent!=null?`${telemetry.cpuPercent.toFixed(1)}%`:"—"}</b></div><div><span>Память</span><b>{telemetry?.memoryMb!=null?`${telemetry.memoryMb} MB`:"—"}</b></div></div></div><div className="fps-footer"><span><Activity size={14}/>{telemetry?.message??"Проверяем telemetry-мост…"}</span><button className="outline-button" onClick={()=>void refreshTelemetry()}><RefreshCw size={14}/> Обновить</button></div></section><div className="info-panel"><Gauge/><div><b>Как подключить игровые показатели</b><p>Монитор читает файл <code>Genesis/telemetry.json</code> в каталоге данных приложения. Его должен обновлять совместимый Minecraft-мод/мост. Без такого источника FPS не подменяется фиктивными значениями. Формат и инструкция находятся в docs/TELEMETRY.md.</p></div></div></div>}
      <footer className="statusbar"><div><span className="online-dot"/> Все системы в порядке</div><div className="status-center"><Download size={15}/> Готов к настройке запуска</div><div className="social-links"><button onClick={()=>notify("Сообщество Genesis скоро появится")}><Gamepad2 size={17}/></button><button onClick={()=>notify("GitHub проекта будет добавлен")}><Globe2 size={17}/></button><button onClick={goSettings}><Settings size={17}/></button></div></footer>
      {toast&&<div className="toast"><Check size={16}/>{toast}</div>}
      <button className="floating-settings" onClick={goSettings} title="Настройки"><Settings size={18}/></button>
    </main>
  </div>;
}
function Stat({icon,label,value,sub,tone}:{icon:ReactNode;label:string;value:string;sub:string;tone:string}) {
  return <article className="stat-card"><div className={`stat-icon ${tone}`}>{icon}</div><div><span>{label}</span><b>{value}</b><small>{sub}</small></div></article>;
}
function WorldCard({image,title,meta}:{image:string;title:string;meta:string}) {
  return <article className="world-card"><div className={`world-image ${image}`}/><div className="world-card-info"><b>{title}</b><span>{meta}</span></div><button title="Дополнительные действия"><MoreHorizontal size={17}/></button></article>;
}
