import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppSettings,
  DownloadedUpdate,
  GameProfile,
  HistoryItem,
  PipelineStatus,
  TranslatedBlock,
  TranslationBatchEvent,
  UpdateCheckResult,
  UpdateProgressEvent,
  WindowInfo,
} from "../types/veyra";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const DEFAULT_SETTINGS: AppSettings = {
  active_profile_id: "universal-ar",
  engine: "smart_auto",
  api_key: "",
  api_endpoint: "http://localhost:11434",
  model_name: "gemini-2.5-flash",
  auto_detect_game: true,
  update_channel_url: "https://api.github.com/repos/vampire96426-hash/veyra-/releases/latest",
  auto_check_updates: true,
  onboarding_completed: false,
  hotkeys: {
    toggle_capture: "Alt+T",
    lens_capture: "Alt+L",
    toggle_interactive: "Alt+I",
    toggle_dashboard: "Ctrl+Shift+T",
  },
  style: {
    opacity: 0.78,
    blur_px: 14,
    font_size: 16,
    accent_color: "#6366f1",
    show_original: false,
    text_shadow: true,
    max_width_px: 720,
    seamless_replace: true,
  },
};

export const DEFAULT_PROFILES: GameProfile[] = [
  {
    id: "universal-ar",
    name: "Универсальный AR (RPG / Экшн)",
    exe_name: "",
    display_mode: "ar",
    source_lang: "en-US",
    target_lang: "ru",
    poll_interval_ms: 280,
    debounce_ms: 120,
    rois: [
      {
        id: "ar-main",
        name: "Основная зона экрана",
        x: 0.14,
        y: 0.12,
        width: 0.72,
        height: 0.72,
        role: "area",
      },
    ],
    glossary: [{ id: "g-hp", source: "HP", target: "HP", case_sensitive: true }],
  },
  {
    id: "visual-novel",
    name: "Визуальные новеллы (VN Dock)",
    exe_name: "",
    display_mode: "dock",
    source_lang: "ja",
    target_lang: "ru",
    poll_interval_ms: 220,
    debounce_ms: 160,
    rois: [
      {
        id: "vn-speaker",
        name: "Имя персонажа",
        x: 0.16,
        y: 0.67,
        width: 0.22,
        height: 0.06,
        role: "speaker",
      },
      {
        id: "vn-dialogue",
        name: "Окно диалога",
        x: 0.16,
        y: 0.74,
        width: 0.68,
        height: 0.21,
        role: "dialogue",
      },
    ],
    glossary: [],
  },
  {
    id: "minecraft-lens",
    name: "Minecraft / Инвентарь и моды (Линза)",
    exe_name: "javaw.exe",
    display_mode: "lens",
    source_lang: "en-US",
    target_lang: "ru",
    poll_interval_ms: 350,
    debounce_ms: 80,
    rois: [
      {
        id: "mc-area",
        name: "Квесты и описания",
        x: 0.2,
        y: 0.15,
        width: 0.6,
        height: 0.65,
        role: "area",
      },
    ],
    glossary: [
      { id: "g-creeper", source: "Creeper", target: "Крипер", case_sensitive: false },
      { id: "g-redstone", source: "Redstone", target: "Редстоун", case_sensitive: false },
    ],
  },
  {
    id: "strategy-hud",
    name: "Стратегии / Карточки / Субтитры",
    exe_name: "",
    display_mode: "dock",
    source_lang: "en-US",
    target_lang: "ru",
    poll_interval_ms: 260,
    debounce_ms: 100,
    rois: [
      {
        id: "strat-sub",
        name: "Нижние субтитры / описания",
        x: 0.18,
        y: 0.78,
        width: 0.64,
        height: 0.16,
        role: "dialogue",
      },
    ],
    glossary: [],
  },
];

let mockSettings: AppSettings = structuredClone(DEFAULT_SETTINGS);
let mockProfiles: GameProfile[] = structuredClone(DEFAULT_PROFILES);
let mockStatus: PipelineStatus = {
  is_running: false,
  overlay_visible: false,
  interactive_mode: false,
  target_window: null,
  active_profile_id: "universal-ar",
  detected_game_title: "Minecraft 1.21.4 — Create Mod",
  detected_exe_name: "javaw.exe",
  cache_hits: 18,
  total_translations: 34,
  last_latency_ms: 36,
  last_error: null,
};
let mockHistory: HistoryItem[] = [
  {
    id: 1,
    profile_name: "Minecraft / Инвентарь и моды (Линза)",
    game_title: "Minecraft 1.21.4 — Create Mod",
    original: "Right-click with a Wrench to rotate the Mechanical Press.",
    translated: "Нажмите ПКМ гаечным ключом, чтобы повернуть Механический пресс.",
    source_lang: "en-US",
    target_lang: "ru",
    engine: "Yandex",
    from_cache: true,
    created_at: Date.now() - 120_000,
  },
  {
    id: 2,
    profile_name: "Визуальные новеллы (VN Dock)",
    game_title: "Steins;Gate",
    original: "エル・プサイ・コングルゥ。",
    translated: "Эль Псай Конгру.",
    source_lang: "ja",
    target_lang: "ru",
    engine: "Bing",
    from_cache: false,
    created_at: Date.now() - 45_000,
  },
];

export const api = {
  async getAppVersion(): Promise<string> {
    if (!isTauriRuntime()) return "0.2.4";
    return invoke("get_app_version");
  },
  async getSettings(): Promise<AppSettings> {
    if (!isTauriRuntime()) return structuredClone(mockSettings);
    return invoke("get_settings");
  },
  async saveSettings(settings: AppSettings): Promise<void> {
    if (!isTauriRuntime()) {
      mockSettings = structuredClone(settings);
      mockStatus.active_profile_id = settings.active_profile_id;
      return;
    }
    return invoke("save_settings", { settings });
  },
  async listProfiles(): Promise<GameProfile[]> {
    if (!isTauriRuntime()) return structuredClone(mockProfiles);
    return invoke("list_profiles");
  },
  async saveProfile(profile: GameProfile): Promise<void> {
    if (!isTauriRuntime()) {
      const idx = mockProfiles.findIndex((p) => p.id === profile.id);
      if (idx >= 0) mockProfiles[idx] = structuredClone(profile);
      else mockProfiles.push(structuredClone(profile));
      return;
    }
    return invoke("save_profile", { profile });
  },
  async deleteProfile(id: string): Promise<void> {
    if (!isTauriRuntime()) {
      mockProfiles = mockProfiles.filter((p) => p.id !== id);
      return;
    }
    return invoke("delete_profile", { id });
  },
  async listWindows(): Promise<WindowInfo[]> {
    if (!isTauriRuntime()) {
      return [
        {
          hwnd: 101,
          title: "Minecraft 1.21.4 — Create Mod",
          exe_name: "javaw.exe",
          x: 0,
          y: 0,
          width: 1920,
          height: 1080,
        },
        {
          hwnd: 202,
          title: "Fate/stay night REMASTERED",
          exe_name: "Fate.exe",
          x: 0,
          y: 0,
          width: 1920,
          height: 1080,
        },
        {
          hwnd: 303,
          title: "Baldur's Gate 3 (Borderless)",
          exe_name: "bg3_dx11.exe",
          x: 0,
          y: 0,
          width: 2560,
          height: 1440,
        },
      ];
    }
    return invoke("list_windows");
  },
  async setTargetWindow(hwnd: number | null): Promise<PipelineStatus> {
    if (!isTauriRuntime()) {
      const wins = await api.listWindows();
      mockStatus.target_window = wins.find((w) => w.hwnd === hwnd) ?? null;
      return structuredClone(mockStatus);
    }
    return invoke("set_target_window", { hwnd });
  },
  async getStatus(): Promise<PipelineStatus> {
    if (!isTauriRuntime()) return structuredClone(mockStatus);
    return invoke("get_status");
  },
  async setCaptureRunning(running: boolean): Promise<PipelineStatus> {
    if (!isTauriRuntime()) {
      mockStatus.is_running = running;
      if (running) mockStatus.overlay_visible = true;
      return structuredClone(mockStatus);
    }
    return invoke("set_capture_running", { running });
  },
  async setOverlayVisible(visible: boolean): Promise<PipelineStatus> {
    if (!isTauriRuntime()) {
      mockStatus.overlay_visible = visible;
      return structuredClone(mockStatus);
    }
    return invoke("set_overlay_visible", { visible });
  },
  async setOverlayInteractive(interactive: boolean): Promise<PipelineStatus> {
    if (!isTauriRuntime()) {
      mockStatus.interactive_mode = interactive;
      if (interactive) mockStatus.overlay_visible = true;
      return structuredClone(mockStatus);
    }
    return invoke("set_overlay_interactive", { interactive });
  },
  async triggerLensCapture(): Promise<void> {
    if (!isTauriRuntime()) return;
    return invoke("trigger_lens_capture");
  },
  async listHistory(limit = 100): Promise<HistoryItem[]> {
    if (!isTauriRuntime()) return structuredClone(mockHistory.slice(0, limit));
    return invoke("list_history", { limit });
  },
  async clearHistory(): Promise<void> {
    if (!isTauriRuntime()) {
      mockHistory = [];
      return;
    }
    return invoke("clear_history");
  },
  async getCacheCount(): Promise<number> {
    if (!isTauriRuntime()) return 184;
    return invoke("get_cache_count");
  },
  async testTranslate(text: string): Promise<TranslatedBlock> {
    if (!isTauriRuntime()) {
      const item: TranslatedBlock = {
        id: `test-${Date.now()}`,
        roi_id: "manual-test",
        original: text,
        translated: `[Авто-каскад: Яндекс/Google] ${text}`,
        x: 0.2,
        y: 0.74,
        width: 0.6,
        height: 0.16,
        speaker: "Система",
        from_cache: false,
        latency_ms: 34,
        timestamp_ms: Date.now(),
        engine_used: "Yandex",
      };
      mockHistory.unshift({
        id: Date.now(),
        profile_name: "Демо",
        game_title: "Предпросмотр",
        original: text,
        translated: item.translated,
        source_lang: "en-US",
        target_lang: "ru",
        engine: "Yandex",
        from_cache: false,
        created_at: Date.now(),
      });
      return item;
    }
    return invoke("test_translate", { text });
  },
  async checkUpdates(customUrl?: string): Promise<UpdateCheckResult> {
    if (!isTauriRuntime()) {
      await new Promise((r) => setTimeout(r, 450));
      return {
        current_version: "0.2.0",
        latest_version: "0.2.0",
        update_available: false,
        release_notes:
          "Вы используете самую свежую версию Veyra v0.2.0.\n• Умный авто-каскад бесплатных переводчиков (Google / Bing / Яндекс / Lingva)\n• Автоопределение игр по .exe и быстрый мастер запуска\n• Проверка целостности обновлений по SHA-256",
        published_at: new Date().toISOString(),
        download_url: null,
        asset_name: null,
        expected_sha256: null,
        verified_source: true,
      };
    }
    return invoke("check_updates", { customUrl });
  },
  async downloadUpdate(
    downloadUrl: string,
    assetName?: string | null,
    expectedSha256?: string | null
  ): Promise<DownloadedUpdate> {
    if (!isTauriRuntime()) {
      await new Promise((r) => setTimeout(r, 600));
      return {
        installer_path: "C:\\Temp\\VeyraUpdate\\Veyra_Setup.exe",
        sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        verified_checksum: true,
      };
    }
    return invoke("download_update", { downloadUrl, assetName, expectedSha256 });
  },
  async installUpdate(installerPath: string): Promise<void> {
    if (!isTauriRuntime()) return;
    return invoke("install_update", { installerPath });
  },

  async listenStatus(cb: (status: PipelineStatus) => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) return () => {};
    return listen<PipelineStatus>("pipeline-status", (e) => cb(e.payload));
  },
  async listenTranslations(cb: (batch: TranslationBatchEvent) => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) return () => {};
    return listen<TranslationBatchEvent>("translation-batch", (e) => cb(e.payload));
  },
  async listenSettings(cb: (settings: AppSettings) => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) return () => {};
    return listen<AppSettings>("settings-updated", (e) => cb(e.payload));
  },
  async listenProfiles(cb: () => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) return () => {};
    return listen("profiles-updated", () => cb());
  },
  async listenUpdateProgress(cb: (ev: UpdateProgressEvent) => void): Promise<UnlistenFn> {
    if (!isTauriRuntime()) return () => {};
    return listen<UpdateProgressEvent>("update-progress", (e) => cb(e.payload));
  },
};
