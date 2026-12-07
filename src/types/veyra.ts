export type DisplayMode = "ar" | "dock" | "lens";

export type TranslateEngine =
  | "smart_auto"
  | "yandex_free"
  | "google_free"
  | "bing_free"
  | "lingva_free"
  | "my_memory"
  | "deep_l"
  | "gemini"
  | "open_ai_compatible"
  | "ollama"
  | "libre_translate";

export interface RoiZone {
  id: string;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  role: "dialogue" | "speaker" | "area" | string;
}

export interface GlossaryEntry {
  id: string;
  source: string;
  target: string;
  case_sensitive: boolean;
}

export interface GameProfile {
  id: string;
  name: string;
  exe_name: string;
  display_mode: DisplayMode;
  source_lang: string;
  target_lang: string;
  poll_interval_ms: number;
  debounce_ms: number;
  rois: RoiZone[];
  glossary: GlossaryEntry[];
}

export interface OverlayStyle {
  opacity: number;
  blur_px: number;
  font_size: number;
  accent_color: string;
  show_original: boolean;
  text_shadow: boolean;
  max_width_px: number;
  seamless_replace?: boolean;
}

export interface HotkeyConfig {
  toggle_capture: string;
  lens_capture: string;
  toggle_interactive: string;
  toggle_dashboard: string;
}

export interface AppSettings {
  active_profile_id: string;
  engine: TranslateEngine;
  api_key: string;
  api_endpoint: string;
  model_name: string;
  auto_detect_game: boolean;
  update_channel_url: string;
  auto_check_updates: boolean;
  onboarding_completed: boolean;
  hotkeys: HotkeyConfig;
  style: OverlayStyle;
}

export interface WindowInfo {
  hwnd: number;
  title: string;
  exe_name: string;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface TranslatedBlock {
  id: string;
  roi_id: string;
  original: string;
  translated: string;
  x: number;
  y: number;
  width: number;
  height: number;
  speaker: string | null;
  from_cache: boolean;
  latency_ms: number;
  timestamp_ms: number;
  engine_used?: string;
  bg_color?: string | null;
  fg_color?: string | null;
}

export interface TranslationBatchEvent {
  profile_id: string;
  display_mode: DisplayMode;
  blocks: TranslatedBlock[];
  is_lens: boolean;
}

export interface HistoryItem {
  id: number;
  profile_name: string;
  game_title: string;
  original: string;
  translated: string;
  source_lang: string;
  target_lang: string;
  engine: string;
  from_cache: boolean;
  created_at: number;
}

export interface PipelineStatus {
  is_running: boolean;
  overlay_visible: boolean;
  interactive_mode: boolean;
  target_window: WindowInfo | null;
  active_profile_id: string;
  detected_game_title: string | null;
  detected_exe_name: string | null;
  cache_hits: number;
  total_translations: number;
  last_latency_ms: number;
  last_error: string | null;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  release_notes: string;
  published_at: string;
  download_url: string | null;
  asset_name: string | null;
  expected_sha256: string | null;
  verified_source: boolean;
}

export interface UpdateProgressEvent {
  stage: "downloading" | "verifying" | "ready" | string;
  downloaded_bytes: number;
  total_bytes: number;
  percent: number;
}

export interface DownloadedUpdate {
  installer_path: string;
  sha256: string;
  verified_checksum: boolean;
}
