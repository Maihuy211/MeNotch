export type TabId = "control" | "apps" | "present" | "media" | "ai";

export type AccentTone = "neutral" | "sky" | "emerald" | "amber" | "violet" | "rose";

export interface RemoteConfig {
  mode?: "lan" | "4g";
  lanWsUrl?: string;
  lastHost?: string;
  via?: "qr" | "lan_discover";
  room?: string;
  secret?: string;
  relay?: string;
  invite?: string;
  deviceId?: string;
  deviceToken?: string;
}

export interface DiscoveredLaptop {
  host: string;
  ip: string;
  port: number;
  version: string;
}

export interface AudioOutputDevice {
  id: string;
  name: string;
  is_default: boolean;
}

export interface AudioAppSession {
  id: string;
  pid: number;
  name: string;
  volume: number;
  muted: boolean;
}

export interface LiveAgentSession {
  name: string;
  pid: number;
  ram_mb: number;
  uptime_secs: number;
}

export interface RunningAppInfo {
  pid: number;
  title: string;
  process_name: string;
  ram_mb: number;
  is_foreground: boolean;
  is_minimized: boolean;
}

export interface LaunchableApp {
  key: string;
  label: string;
}

export interface WallpaperEntry {
  name: string;
  path: string;
}

export interface SkillItem {
  trigger: string;
  name: string;
  description?: string;
  deterministic?: boolean;
}

export interface LaptopSnapshot {
  brightness_pct: number;
  master_volume: number;
  master_muted: boolean;
  mic_muted: boolean;
  windows_dark_mode: boolean;
  desktop_icons_visible: boolean;
  wifi_on: boolean | null;
  bluetooth_on: boolean | null;
  power_mode: string;
  power_mode_label: string;
  projection: string;
  projection_label: string;
  dnd: boolean;
  stealth_shield: boolean;
  keep_awake: boolean;
  night_light: boolean;
  ambient_sound: string;
  battery_percent: number | null;
  is_charging: boolean;
  cpu_percent: number | null;
  ram_percent: number | null;
  ram_used_gb?: number;
  ram_total_gb?: number;
  net_down_kbps?: number;
  net_up_kbps?: number;
  media_title: string;
  media_artist: string;
  media_source: string;
  media_playing: boolean;
  active_output: string;
  audio_outputs: AudioOutputDevice[];
  audio_sessions: AudioAppSession[];
  live_agents: LiveAgentSession[];
  scheduled_label: string;
}

export interface ChatMessage {
  id: string;
  role: "user" | "bot";
  text: string;
}

export interface ScreenPeekFrame {
  dataUri: string;
  width: number;
  height: number;
  cursorX?: number;
  cursorY?: number;
  timeLabel: string;
}

export const DEFAULT_LAUNCHABLES: LaunchableApp[] = [
  { key: "chrome", label: "Chrome" },
  { key: "edge", label: "Edge" },
  { key: "vscode", label: "VS Code" },
  { key: "terminal", label: "Terminal" },
  { key: "explorer", label: "Explorer" },
  { key: "spotify", label: "Spotify" },
  { key: "powerpoint", label: "PowerPoint" },
  { key: "calc", label: "Máy tính" },
  { key: "notepad", label: "Notepad" },
  { key: "taskmgr", label: "Task Mgr" },
  { key: "settings", label: "Cài đặt Win" },
];

export const DEFAULT_SNAPSHOT: LaptopSnapshot = {
  brightness_pct: 80,
  master_volume: 0.5,
  master_muted: false,
  mic_muted: false,
  windows_dark_mode: true,
  desktop_icons_visible: true,
  wifi_on: null,
  bluetooth_on: null,
  power_mode: "balanced",
  power_mode_label: "Cân bằng",
  projection: "internal",
  projection_label: "Chỉ máy",
  dnd: false,
  stealth_shield: false,
  keep_awake: false,
  night_light: false,
  ambient_sound: "off",
  battery_percent: null,
  is_charging: false,
  cpu_percent: null,
  ram_percent: null,
  media_title: "",
  media_artist: "",
  media_source: "",
  media_playing: false,
  active_output: "Loa mặc định",
  audio_outputs: [],
  audio_sessions: [],
  live_agents: [],
  scheduled_label: "",
};
