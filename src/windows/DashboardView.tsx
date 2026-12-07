import { useEffect, useState } from "react";
import {
  Activity,
  BookOpen,
  CloudDownload,
  Crosshair,
  Eye,
  EyeOff,
  Gamepad2,
  HelpCircle,
  History,
  Play,
  Settings,
  Square,
} from "lucide-react";
import { GlossaryPanel } from "../components/GlossaryPanel";
import { HistoryPanel } from "../components/HistoryPanel";
import { LivePanel } from "../components/LivePanel";
import { ProcessPickerModal } from "../components/ProcessPickerModal";
import { ProfilesPanel } from "../components/ProfilesPanel";
import { SettingsPanel } from "../components/SettingsPanel";
import { UpdateCenterPanel } from "../components/UpdateCenterPanel";
import { api, DEFAULT_PROFILES, DEFAULT_SETTINGS } from "../lib/tauriBridge";
import type {
  AppSettings,
  GameProfile,
  HistoryItem,
  PipelineStatus,
  TranslatedBlock,
  UpdateCheckResult,
  WindowInfo,
} from "../types/veyra";

type TabId = "live" | "profiles" | "glossary" | "history" | "settings" | "updates";

const NAV_ITEMS: Array<{ id: TabId; label: string; icon: typeof Activity }> = [
  { id: "live", label: "Live и режимы", icon: Activity },
  { id: "profiles", label: "Профили игр", icon: Gamepad2 },
  { id: "glossary", label: "Глоссарий", icon: BookOpen },
  { id: "history", label: "История", icon: History },
  { id: "settings", label: "Настройки и стиль", icon: Settings },
  { id: "updates", label: "Обновления", icon: CloudDownload },
];

export function DashboardView() {
  const [tab, setTab] = useState<TabId>("live");
  const [appVersion, setAppVersion] = useState("0.2.3");
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [profiles, setProfiles] = useState<GameProfile[]>([]);
  const [windows, setWindows] = useState<WindowInfo[]>([]);
  const [status, setStatus] = useState<PipelineStatus | null>(null);
  const [history, setHistory] = useState<HistoryItem[]>([]);
  const [cacheCount, setCacheCount] = useState<number>(0);
  const [liveBlocks, setLiveBlocks] = useState<TranslatedBlock[]>([]);
  const [refreshingWindows, setRefreshingWindows] = useState(false);
  const [pickerOpen, setPickerOpen] = useState(false);
  const [updateCheck, setUpdateCheck] = useState<UpdateCheckResult | null>(null);
  const [bootError, setBootError] = useState<string | null>(null);

  const loadInitial = async () => {
    setBootError(null);
    try {
      const results = await Promise.allSettled([
        api.getAppVersion(),
        api.getSettings(),
        api.listProfiles(),
        api.listWindows(),
        api.getStatus(),
        api.listHistory(100),
        api.getCacheCount(),
      ]);

      const ver = results[0].status === "fulfilled" ? results[0].value : "0.2.2";
      const s =
        results[1].status === "fulfilled"
          ? results[1].value
          : structuredClone(DEFAULT_SETTINGS);
      const p =
        results[2].status === "fulfilled" && results[2].value.length > 0
          ? results[2].value
          : structuredClone(DEFAULT_PROFILES);
      const w = results[3].status === "fulfilled" ? results[3].value : [];
      const st = results[4].status === "fulfilled" ? results[4].value : null;
      const h = results[5].status === "fulfilled" ? results[5].value : [];
      const cc = results[6].status === "fulfilled" ? results[6].value : 0;

      const failed = results.find((r) => r.status === "rejected") as
        | PromiseRejectedResult
        | undefined;
      if (failed) {
        setBootError(String(failed.reason));
      }

      setAppVersion(ver);
      setSettings(s);
      setProfiles(p);
      setWindows(w);
      setStatus(st);
      setHistory(h);
      setCacheCount(cc);

      if (s.auto_check_updates && s.update_channel_url) {
        void api
          .checkUpdates(s.update_channel_url)
          .then(setUpdateCheck)
          .catch(() => {
            // Silent on offline startup
          });
      }
    } catch (err) {
      setBootError(err instanceof Error ? err.message : String(err));
      setSettings(structuredClone(DEFAULT_SETTINGS));
      setProfiles(structuredClone(DEFAULT_PROFILES));
    }
  };

  useEffect(() => {
    void loadInitial();
    const unlisteners: Array<() => void> = [];

    void api.listenStatus((st) => setStatus(st)).then((u) => unlisteners.push(u));
    void api.listenSettings((s) => setSettings(s)).then((u) => unlisteners.push(u));
    void api
      .listenProfiles(() => void api.listProfiles().then(setProfiles))
      .then((u) => unlisteners.push(u));
    void api
      .listenTranslations((batch) => {
        setLiveBlocks((prev) => [...batch.blocks, ...prev].slice(0, 20));
        void api.listHistory(100).then(setHistory);
        void api.getCacheCount().then(setCacheCount);
      })
      .then((u) => unlisteners.push(u));

    return () => {
      unlisteners.forEach((fn) => fn());
    };
  }, []);

  const handleRefreshWindows = async () => {
    setRefreshingWindows(true);
    try {
      setWindows(await api.listWindows());
    } finally {
      setRefreshingWindows(false);
    }
  };

  const handleSaveSettings = async (next: AppSettings) => {
    setSettings(next);
    await api.saveSettings(next);
  };

  const handleSaveProfile = async (next: GameProfile) => {
    setProfiles((prev) => {
      const idx = prev.findIndex((p) => p.id === next.id);
      if (idx >= 0) {
        const copy = [...prev];
        copy[idx] = next;
        return copy;
      }
      return [...prev, next];
    });
    await api.saveProfile(next);
  };

  const handleDeleteProfile = async (id: string) => {
    await api.deleteProfile(id);
    const remaining = profiles.filter((p) => p.id !== id);
    setProfiles(remaining);
    if (settings && settings.active_profile_id === id && remaining[0]) {
      await handleSaveSettings({
        ...settings,
        active_profile_id: remaining[0].id,
      });
    }
  };

  const handleCreateProfileForWindow = async (win: WindowInfo) => {
    const newProfile: GameProfile = {
      id: `game-${Date.now()}`,
      name: win.title.slice(0, 36),
      exe_name: win.exe_name,
      display_mode: "ar",
      source_lang: "en-US",
      target_lang: "ru",
      poll_interval_ms: 260,
      debounce_ms: 120,
      rois: [
        {
          id: `roi-${Date.now()}`,
          name: "Основная зона",
          x: 0.14,
          y: 0.14,
          width: 0.72,
          height: 0.72,
          role: "area",
        },
      ],
      glossary: [],
    };
    await handleSaveProfile(newProfile);
    if (settings) {
      await handleSaveSettings({ ...settings, active_profile_id: newProfile.id });
    }
    const nextStatus = await api.setTargetWindow(win.hwnd);
    setStatus(nextStatus);
  };

  const activeProfile =
    profiles.find((p) => p.id === settings?.active_profile_id) ?? profiles[0] ?? null;

  if (!settings || !activeProfile) {
    return (
      <div className="flex h-screen w-screen items-center justify-center bg-[#07090f] text-sm text-slate-400">
        Загрузка Veyra...
      </div>
    );
  }

  const activeGameLabel =
    status?.target_window?.title ??
    (settings.auto_detect_game && status?.detected_game_title
      ? `Авто: ${status.detected_game_title}`
      : "Весь экран / Автодетект");

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-[#07090f] text-slate-100 md:flex-row">
      {/* Subtle animated ambient glow */}
      <div className="animate-ambient pointer-events-none fixed inset-0 bg-[radial-gradient(circle_at_12%_12%,_rgba(99,102,241,0.14),_transparent_42%),radial-gradient(circle_at_88%_88%,_rgba(16,185,129,0.10),_transparent_42%)]" />

      {/* Sidebar */}
      <aside className="relative z-10 flex shrink-0 flex-col border-b border-white/8 bg-slate-950/75 backdrop-blur-2xl md:w-64 md:border-r md:border-b-0">
        <div className="flex items-center justify-between px-4 py-3.5 md:px-5 md:py-5">
          <div className="flex items-center gap-3">
            <img
              src="/logo.png"
              alt="Veyra Logo"
              className="h-9 w-9 rounded-xl border border-white/15 object-cover shadow-lg shadow-indigo-500/20"
            />
            <div>
              <div className="flex items-center gap-1.5">
                <span className="text-sm font-bold tracking-tight text-white">Veyra</span>
                <span className="rounded bg-white/8 px-1.5 py-0.5 font-mono text-[10px] text-slate-300">
                  v{appVersion}
                </span>
              </div>
              <div className="text-[11px] text-slate-400">Universal Game Overlay</div>
            </div>
          </div>

          <span
            className={`inline-flex items-center gap-1.5 rounded-full px-2 py-0.5 text-[10px] font-semibold md:hidden ${
              status?.is_running
                ? "bg-emerald-500/20 text-emerald-300"
                : "bg-slate-800 text-slate-400"
            }`}
          >
            <span
              className={`h-1.5 w-1.5 rounded-full ${
                status?.is_running ? "bg-emerald-400 animate-pulse-soft" : "bg-slate-500"
              }`}
            />
            {status?.is_running ? "LIVE" : "ПАУЗА"}
          </span>
        </div>

        <nav className="flex flex-wrap gap-1 px-3 pb-2.5 md:flex-1 md:flex-col md:flex-nowrap md:px-3 md:pb-4">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = tab === item.id;
            const hasUpdateDot =
              item.id === "updates" && Boolean(updateCheck?.update_available);
            return (
              <button
                key={item.id}
                type="button"
                onClick={() => setTab(item.id)}
                className={`flex shrink-0 items-center justify-between rounded-xl px-3 py-2.5 text-xs font-medium transition-all duration-150 ${
                  active
                    ? "bg-indigo-500/18 text-white border border-indigo-400/35 shadow-sm"
                    : "text-slate-400 border border-transparent hover:bg-white/[0.045] hover:text-slate-200"
                }`}
              >
                <span className="flex items-center gap-2.5">
                  <Icon className={`h-4 w-4 ${active ? "text-indigo-300" : ""}`} />
                  <span>{item.label}</span>
                </span>
                {hasUpdateDot && (
                  <span className="h-2 w-2 rounded-full bg-emerald-400 animate-pulse-soft" />
                )}
              </button>
            );
          })}
        </nav>

        {/* Bottom stats */}
        <div className="hidden border-t border-white/8 p-4 text-[11px] text-slate-400 md:block space-y-1.5">
          <div className="flex items-center justify-between">
            <span>Статус</span>
            <span
              className={`inline-flex items-center gap-1.5 font-semibold ${
                status?.is_running ? "text-emerald-400" : "text-slate-400"
              }`}
            >
              <span
                className={`h-1.5 w-1.5 rounded-full ${
                  status?.is_running ? "bg-emerald-400 animate-pulse-soft" : "bg-slate-500"
                }`}
              />
              {status?.is_running ? "Захват активен" : "Ожидание"}
            </span>
          </div>
          <div className="flex items-center justify-between">
            <span>Строк в кэше</span>
            <span className="font-mono text-slate-200">{cacheCount}</span>
          </div>
          <div className="flex items-center justify-between">
            <span>Попаданий в кэш</span>
            <span className="font-mono text-emerald-400">{status?.cache_hits ?? 0}</span>
          </div>
          <div className="flex items-center justify-between">
            <span>Задержка OCR+Перевод</span>
            <span className="font-mono text-slate-200">{status?.last_latency_ms ?? 0} мс</span>
          </div>
        </div>
      </aside>

      {/* Main Content */}
      <div className="relative z-10 flex min-w-0 flex-1 flex-col overflow-hidden">
        {/* Top Command Header */}
        <header className="flex flex-wrap items-center justify-between gap-3 border-b border-white/8 bg-slate-950/45 px-4 py-3 backdrop-blur-xl md:px-6">
          <div className="flex min-w-0 flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() => {
                void handleRefreshWindows();
                setPickerOpen(true);
              }}
              className="group flex max-w-[290px] items-center gap-2 rounded-xl border border-white/12 bg-slate-900/90 px-3 py-1.5 text-left text-xs transition hover:border-indigo-400/50 hover:bg-indigo-500/10"
            >
              <Gamepad2 className="h-4 w-4 shrink-0 text-indigo-400" />
              <span className="truncate font-medium text-slate-100">{activeGameLabel}</span>
              <span className="ml-auto shrink-0 rounded-md bg-white/8 px-1.5 py-0.5 text-[10px] text-slate-300 group-hover:bg-indigo-500/30">
                Выбрать
              </span>
            </button>

            <button
              type="button"
              title="Показать подсказку быстрого старта"
              onClick={() => {
                setTab("live");
                void handleSaveSettings({ ...settings, onboarding_completed: false });
              }}
              className="rounded-xl border border-white/10 bg-white/5 p-1.5 text-slate-400 transition hover:bg-white/10 hover:text-white"
            >
              <HelpCircle className="h-3.5 w-3.5" />
            </button>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() => void api.triggerLensCapture()}
              title="Мгновенный перевод под курсором (Alt+L)"
              className="inline-flex items-center gap-1.5 rounded-xl border border-white/10 bg-white/5 px-3 py-1.5 text-xs font-medium text-slate-200 transition hover:bg-white/10"
            >
              <Crosshair className="h-3.5 w-3.5 text-amber-400" />
              Линза
            </button>

            <button
              type="button"
              onClick={() =>
                void api.setOverlayVisible(!status?.overlay_visible).then(setStatus)
              }
              className="inline-flex items-center gap-1.5 rounded-xl border border-white/10 bg-white/5 px-3 py-1.5 text-xs font-medium text-slate-200 transition hover:bg-white/10"
            >
              {status?.overlay_visible ? (
                <>
                  <EyeOff className="h-3.5 w-3.5 text-slate-400" />
                  Скрыть оверлей
                </>
              ) : (
                <>
                  <Eye className="h-3.5 w-3.5 text-indigo-300" />
                  Показать оверлей
                </>
              )}
            </button>

            <button
              type="button"
              onClick={() =>
                void api.setCaptureRunning(!status?.is_running).then(setStatus)
              }
              className={`inline-flex items-center gap-1.5 rounded-xl px-4 py-1.5 text-xs font-semibold transition-all duration-200 shadow-lg ${
                status?.is_running
                  ? "bg-rose-500 text-white hover:bg-rose-400 shadow-rose-500/25"
                  : "bg-emerald-500 text-slate-950 hover:bg-emerald-400 shadow-emerald-500/25"
              }`}
            >
              {status?.is_running ? (
                <>
                  <Square className="h-3.5 w-3.5 fill-current" />
                  Стоп (Alt+T)
                </>
              ) : (
                <>
                  <Play className="h-3.5 w-3.5 fill-current" />
                  Старт (Alt+T)
                </>
              )}
            </button>
          </div>
        </header>

        {(status?.last_error || bootError) && (
          <div className="mx-4 mt-3 rounded-xl border border-rose-500/30 bg-rose-500/10 px-4 py-2 text-xs text-rose-300 md:mx-6">
            {bootError ? `Восстановление конфигурации: ${bootError}` : `Ошибка пайплайна: ${status?.last_error}`}
          </div>
        )}

        {/* Scrollable Workspace with smooth tab transition */}
        <main className="flex-1 overflow-y-auto p-4 md:p-6">
          <div key={tab} className="animate-tab-enter">
            {tab === "live" && (
              <LivePanel
                profile={activeProfile}
                profiles={profiles}
                settings={settings}
                status={status}
                liveBlocks={liveBlocks}
                onSelectProfile={(id) =>
                  void handleSaveSettings({ ...settings, active_profile_id: id })
                }
                onSaveProfile={handleSaveProfile}
                onSaveSettings={handleSaveSettings}
                onOpenProcessPicker={() => {
                  void handleRefreshWindows();
                  setPickerOpen(true);
                }}
                onToggleCapture={() =>
                  void api.setCaptureRunning(!status?.is_running).then(setStatus)
                }
                onTestResult={(block) => {
                  setLiveBlocks((prev) => [block, ...prev].slice(0, 20));
                  void api.listHistory(100).then(setHistory);
                  void api.getCacheCount().then(setCacheCount);
                }}
              />
            )}

            {tab === "profiles" && (
              <ProfilesPanel
                profiles={profiles}
                activeProfileId={activeProfile.id}
                onSelectProfile={(id) =>
                  void handleSaveSettings({ ...settings, active_profile_id: id })
                }
                onSaveProfile={handleSaveProfile}
                onDeleteProfile={handleDeleteProfile}
              />
            )}

            {tab === "glossary" && (
              <GlossaryPanel profile={activeProfile} onSaveProfile={handleSaveProfile} />
            )}

            {tab === "history" && (
              <HistoryPanel
                items={history}
                onClear={async () => {
                  await api.clearHistory();
                  setHistory([]);
                }}
              />
            )}

            {tab === "settings" && (
              <SettingsPanel settings={settings} onSaveSettings={handleSaveSettings} />
            )}

            {tab === "updates" && (
              <UpdateCenterPanel
                appVersion={appVersion}
                settings={settings}
                latestCheck={updateCheck}
                onUpdateCheckResult={setUpdateCheck}
                onSaveSettings={handleSaveSettings}
              />
            )}
          </div>
        </main>
      </div>

      {/* Visual Process & Auto-detect Modal */}
      <ProcessPickerModal
        open={pickerOpen}
        windows={windows}
        selectedHwnd={status?.target_window?.hwnd ?? null}
        autoDetect={settings.auto_detect_game}
        refreshing={refreshingWindows}
        onClose={() => setPickerOpen(false)}
        onRefresh={() => void handleRefreshWindows()}
        onToggleAutoDetect={(enabled) =>
          void handleSaveSettings({ ...settings, auto_detect_game: enabled })
        }
        onSelectWindow={(hwnd) => void api.setTargetWindow(hwnd).then(setStatus)}
        onCreateProfileForWindow={(win) => void handleCreateProfileForWindow(win)}
      />
    </div>
  );
}
