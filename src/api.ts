// Puente tipado con el backend en Rust (src-tauri/src/commands).

import { invoke } from "@tauri-apps/api/core";

export type Category =
  | "taskbar" | "explorer" | "desktop" | "appearance" | "declutter"
  | "latency" | "network" | "system" | "privacy" | "advanced"
  | "gaming" | "vivaldi" | "brave" | "firefox" | "steam";

export interface TweakInfo {
  id: string;
  category: Category;
  name: string;
  description: string;
  risk: "safe" | "advanced";
  restartExplorer: boolean;
  restartPc: boolean;
  needsAdmin: boolean;
  available: boolean;
  unavailableReason: string | null;
}

export interface SetResult { enabled: boolean; restartExplorer: boolean; restartPc: boolean }
export interface Gpu { name: string; vendor: "nvidia" | "amd" | "intel" | "other"; driverVersion: string; driverDate: string }
export interface SystemInfo {
  osName: string; displayVersion: string; build: string; cpu: string; cores: number; ramGb: number; gpus: Gpu[];
}
export interface AppStatus { elevated: boolean; backups: number; restorePointCreated: boolean }

export type Corner = "top-left" | "top-right" | "bottom-left" | "bottom-right";
export interface Settings { checkUpdates: boolean; uiScale: number; overlayCorner: Corner; restorePointCreated: boolean }

export interface PaletteState { color: string | null; taskbar: boolean; borders: boolean; custom: boolean }

export interface CleanCategory { id: string; name: string; description: string; group: "windows" | "apps"; bytes: number; files: number; defaultOn: boolean }
export interface RescueFix { id: string; group: string; name: string; desc: string; reboot: boolean }
export interface BloatApp { id: string; name: string; description: string; installed: boolean }
export interface DnsProvider { id: string; name: string; primary: string; secondary: string; pingMs: number | null }

export interface GameChoice { id: string; label: string }
export interface GamePreset { id: string; label: string; choices: Record<string, string> }
export interface GameOption { id: string; label: string; description: string; choices: GameChoice[] }
export interface GameStatus {
  id: string; name: string; detected: boolean; files: string[]; options: GameOption[];
  current: Record<string, string>; presets: GamePreset[];
  hasBackup: boolean; readOnly: boolean; companions: string[];
}

export interface CpuResult { single: number; multi: number; threads: number }
export interface GpuResult {
  avgFps: number; low1: number; low01: number; stutterPct: number; frames: number; frametimes: number[];
  avgFrametime?: number; minFps?: number; consistency?: number;
}
export interface SystemResult { memGbps: number; diskWriteMbps: number; diskReadMbps: number }
export interface BenchResult { date: string; label: string; score?: number; cpu: CpuResult; gpu: GpuResult; sys?: SystemResult }

export interface Snapshot {
  cpu: number | null; cpuMhz: number | null; gpu: number | null; vramGb: number | null;
  ramUsedGb: number; ramTotalGb: number; tempC: number | null; throttling: boolean;
}

export const api = {
  // Tweaks y perfiles
  listTweaks: () => invoke<TweakInfo[]>("list_tweaks"),
  getStates: () => invoke<Record<string, boolean>>("get_states"),
  setTweak: (id: string, enabled: boolean) => invoke<SetResult>("set_tweak", { id, enabled }),
  revertAll: () => invoke<number>("revert_all"),
  listProfiles: () => invoke<Record<string, string[]>>("list_profiles"),
  restartExplorer: () => invoke<void>("restart_explorer"),

  // App
  systemInfo: () => invoke<SystemInfo>("system_info"),
  appStatus: () => invoke<AppStatus>("app_status"),
  createRestorePoint: () => invoke<void>("create_restore_point"),
  ensureRestorePoint: () => invoke<boolean>("ensure_restore_point"),
  getSettings: () => invoke<Settings>("get_settings"),
  setSettings: (value: Settings) => invoke<void>("set_settings", { value }),
  openDataFolder: () => invoke<void>("open_data_folder"),
  openRepo: () => invoke<void>("open_repo"),
  paletteCurrent: () => invoke<PaletteState>("palette_current"),
  paletteApply: (color: string, taskbar: boolean, borders: boolean) =>
    invoke<void>("palette_apply", { color, taskbar, borders }),
  paletteReset: () => invoke<boolean>("palette_reset"),

  // Monitor y benchmark
  hwSnapshot: () => invoke<Snapshot>("hw_snapshot"),
  toggleOverlay: () => invoke<boolean>("toggle_overlay"),
  benchCpu: () => invoke<CpuResult>("bench_cpu"),
  benchSystem: () => invoke<SystemResult>("bench_system"),
  benchSave: (result: BenchResult) => invoke<BenchResult[]>("bench_save", { result }),
  benchHistory: () => invoke<BenchResult[]>("bench_history"),
  benchClear: () => invoke<void>("bench_clear"),

  // Herramientas
  cleanScan: () => invoke<CleanCategory[]>("clean_scan"),
  cleanRun: (ids: string[], recycleBin: boolean) => invoke<number>("clean_run", { ids, recycleBin }),
  rescueList: () => invoke<RescueFix[]>("rescue_list"),
  rescueRun: (id: string) => invoke<string>("rescue_run", { id }),
  openDriverPage: (vendor: string) => invoke<void>("open_driver_page", { vendor }),
  bloatList: () => invoke<BloatApp[]>("bloat_list"),
  bloatRemove: (ids: string[]) => invoke<string[]>("bloat_remove", { ids }),
  dnsTest: () => invoke<DnsProvider[]>("dns_test"),
  dnsCurrent: () => invoke<string>("dns_current"),
  dnsSet: (id: string) => invoke<void>("dns_set", { id }),
  gamesList: () => invoke<GameStatus[]>("games_list"),
  gameApply: (id: string, choices: Record<string, string>, readOnly: boolean) =>
    invoke<number>("game_apply", { id, choices, readOnly }),
  gameRestore: (id: string) => invoke<number>("game_restore", { id }),
  steamRestartWebhelper: () => invoke<void>("steam_restart_webhelper"),
  steamShutdown: () => invoke<void>("steam_shutdown"),
  appInstalled: (id: string) => invoke<boolean>("app_installed", { id }),
  installApp: (id: string) => invoke<string>("install_app", { id }),
  uninstallApp: (id: string) => invoke<string>("uninstall_app", { id }),
};
