use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    Ar,
    Dock,
    Lens,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TranslateEngine {
    /// Automatic cascade of free engines: Yandex -> Google -> Bing -> Lingva -> MyMemory
    SmartAuto,
    YandexFree,
    GoogleFree,
    BingFree,
    LingvaFree,
    MyMemory,
    DeepL,
    Gemini,
    OpenAiCompatible,
    Ollama,
    LibreTranslate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoiZone {
    pub id: String,
    pub name: String,
    /// Normalized coordinates in [0.0, 1.0] relative to target capture area / screen
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// "dialogue" | "speaker" | "area"
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlossaryEntry {
    pub id: String,
    pub source: String,
    pub target: String,
    pub case_sensitive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameProfile {
    pub id: String,
    pub name: String,
    pub exe_name: String,
    pub display_mode: DisplayMode,
    pub source_lang: String,
    pub target_lang: String,
    pub poll_interval_ms: u64,
    pub debounce_ms: u64,
    pub rois: Vec<RoiZone>,
    pub glossary: Vec<GlossaryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayStyle {
    pub opacity: f64,
    pub blur_px: u32,
    pub font_size: u32,
    pub accent_color: String,
    pub show_original: bool,
    pub text_shadow: bool,
    pub max_width_px: u32,
    #[serde(default = "default_true")]
    pub seamless_replace: bool,
}

impl Default for OverlayStyle {
    fn default() -> Self {
        Self {
            opacity: 0.78,
            blur_px: 14,
            font_size: 16,
            accent_color: "#6366f1".to_string(),
            show_original: false,
            text_shadow: true,
            max_width_px: 720,
            seamless_replace: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub toggle_capture: String,
    pub lens_capture: String,
    pub toggle_interactive: String,
    pub toggle_dashboard: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            toggle_capture: "Alt+T".to_string(),
            lens_capture: "Alt+L".to_string(),
            toggle_interactive: "Alt+I".to_string(),
            toggle_dashboard: "Ctrl+Shift+T".to_string(),
        }
    }
}

fn default_update_url() -> String {
    "https://api.github.com/repos/vampire96426-hash/veyra-/releases/latest".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub active_profile_id: String,
    pub engine: TranslateEngine,
    pub api_key: String,
    pub api_endpoint: String,
    pub model_name: String,
    pub auto_detect_game: bool,
    #[serde(default = "default_update_url")]
    pub update_channel_url: String,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub onboarding_completed: bool,
    pub hotkeys: HotkeyConfig,
    pub style: OverlayStyle,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            active_profile_id: "universal-ar".to_string(),
            engine: TranslateEngine::SmartAuto,
            api_key: String::new(),
            api_endpoint: "http://localhost:11434".to_string(),
            model_name: "gemini-2.5-flash".to_string(),
            auto_detect_game: true,
            update_channel_url: default_update_url(),
            auto_check_updates: true,
            onboarding_completed: false,
            hotkeys: HotkeyConfig::default(),
            style: OverlayStyle::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowInfo {
    pub hwnd: isize,
    pub title: String,
    pub exe_name: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslatedBlock {
    pub id: String,
    pub roi_id: String,
    pub original: String,
    pub translated: String,
    /// Normalized screen/overlay coordinates [0.0, 1.0]
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub speaker: Option<String>,
    pub from_cache: bool,
    pub latency_ms: u64,
    pub timestamp_ms: u64,
    #[serde(default)]
    pub engine_used: String,
    #[serde(default)]
    pub bg_color: Option<String>,
    #[serde(default)]
    pub fg_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationBatchEvent {
    pub profile_id: String,
    pub display_mode: DisplayMode,
    pub blocks: Vec<TranslatedBlock>,
    pub is_lens: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: i64,
    pub profile_name: String,
    pub game_title: String,
    pub original: String,
    pub translated: String,
    pub source_lang: String,
    pub target_lang: String,
    pub engine: String,
    pub from_cache: bool,
    pub created_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStatus {
    pub is_running: bool,
    pub overlay_visible: bool,
    pub interactive_mode: bool,
    pub target_window: Option<WindowInfo>,
    pub active_profile_id: String,
    pub detected_game_title: Option<String>,
    pub detected_exe_name: Option<String>,
    pub cache_hits: u64,
    pub total_translations: u64,
    pub last_latency_ms: u64,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_notes: String,
    pub published_at: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub expected_sha256: Option<String>,
    pub verified_source: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProgressEvent {
    pub stage: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadedUpdate {
    pub installer_path: String,
    pub sha256: String,
    pub verified_checksum: bool,
}
