import { useState } from "react";
import {
  Crosshair,
  Eye,
  Layers,
  MessageSquareText,
  Monitor,
  Plus,
  Send,
  Sparkles,
  Zap,
} from "lucide-react";
import { api } from "../lib/tauriBridge";
import type {
  AppSettings,
  DisplayMode,
  GameProfile,
  PipelineStatus,
  RoiZone,
  TranslatedBlock,
} from "../types/veyra";
import { QuickStartBanner } from "./QuickStartBanner";
import { RoiZoneLayer } from "./RoiZoneLayer";
import { TranslationCard } from "./TranslationCard";

interface LivePanelProps {
  profile: GameProfile;
  profiles: GameProfile[];
  settings: AppSettings;
  status: PipelineStatus | null;
  liveBlocks: TranslatedBlock[];
  onSelectProfile: (id: string) => void;
  onSaveProfile: (next: GameProfile) => Promise<void>;
  onSaveSettings: (next: AppSettings) => Promise<void>;
  onOpenProcessPicker: () => void;
  onToggleCapture: () => void;
  onTestResult: (block: TranslatedBlock) => void;
}

const MODE_CARDS: Array<{
  id: DisplayMode;
  title: string;
  subtitle: string;
  icon: typeof Layers;
}> = [
  {
    id: "ar",
    title: "AR-Проекция",
    subtitle: "Компактные плашки рядом с текстом (Minecraft, RPG, меню)",
    icon: Layers,
  },
  {
    id: "dock",
    title: "VN Панель диалогов",
    subtitle: "Аккуратная лента субтитров внизу с именем персонажа",
    icon: MessageSquareText,
  },
  {
    id: "lens",
    title: "Снайпер / Линза",
    subtitle: "Только по хоткею Alt+L рядом с курсором — ничего лишнего",
    icon: Crosshair,
  },
];

export function LivePanel({
  profile,
  profiles,
  settings,
  status,
  liveBlocks,
  onSelectProfile,
  onSaveProfile,
  onSaveSettings,
  onOpenProcessPicker,
  onToggleCapture,
  onTestResult,
}: LivePanelProps) {
  const [testInput, setTestInput] = useState("Right-click with a Wrench to rotate the gear.");
  const [testing, setTesting] = useState(false);
  const [testOutput, setTestOutput] = useState<TranslatedBlock | null>(null);
  const [testError, setTestError] = useState<string | null>(null);

  const handleModeChange = (mode: DisplayMode) => {
    void onSaveProfile({ ...profile, display_mode: mode });
  };

  const handleRoisChange = (rois: RoiZone[]) => {
    void onSaveProfile({ ...profile, rois });
  };

  const handleAddZone = () => {
    const newZone: RoiZone = {
      id: `zone-${Date.now()}`,
      name: `Зона ${profile.rois.length + 1}`,
      x: 0.22,
      y: 0.25,
      width: 0.5,
      height: 0.18,
      role: profile.display_mode === "dock" ? "dialogue" : "area",
    };
    handleRoisChange([...profile.rois, newZone]);
  };

  const handleTestTranslate = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!testInput.trim()) return;
    setTesting(true);
    setTestError(null);
    try {
      const res = await api.testTranslate(testInput.trim());
      setTestOutput(res);
      onTestResult(res);
    } catch (err) {
      setTestError(err instanceof Error ? err.message : String(err));
    } finally {
      setTesting(false);
    }
  };

  return (
    <div className="space-y-5">
      {/* Friendly 3-step onboarding card */}
      {!settings.onboarding_completed && (
        <QuickStartBanner
          isRunning={status?.is_running ?? false}
          hasTargetWindow={Boolean(status?.target_window)}
          autoDetect={settings.auto_detect_game}
          onOpenPicker={onOpenProcessPicker}
          onToggleCapture={onToggleCapture}
          onOpenZones={() => void api.setOverlayInteractive(true)}
          onDismiss={() =>
            void onSaveSettings({ ...settings, onboarding_completed: true })
          }
        />
      )}

      {/* 1-click Profile Preset Switcher */}
      <section className="flex flex-wrap items-center gap-2">
        <span className="inline-flex items-center gap-1.5 text-xs font-medium text-slate-400 mr-1">
          <Zap className="h-3.5 w-3.5 text-emerald-400" />
          Быстрый пресет:
        </span>
        {profiles.map((p) => {
          const isActive = p.id === profile.id;
          return (
            <button
              key={p.id}
              type="button"
              onClick={() => onSelectProfile(p.id)}
              className={`rounded-full px-3 py-1 text-xs font-medium transition-all duration-200 ${
                isActive
                  ? "bg-indigo-500 text-white shadow-md shadow-indigo-500/25"
                  : "border border-white/10 bg-white/[0.03] text-slate-300 hover:border-white/20 hover:bg-white/[0.07]"
              }`}
            >
              {p.name}
            </button>
          );
        })}
      </section>

      {/* Mode selector */}
      <section>
        <div className="mb-2.5 flex items-center justify-between">
          <h2 className="text-sm font-semibold tracking-wide text-slate-200">
            Режим отображения поверх игры
          </h2>
          <span className="text-xs text-slate-400">
            Движок:{" "}
            <strong className="text-emerald-300">
              {settings.engine === "smart_auto"
                ? "Умный авто-каскад (бесплатно)"
                : settings.engine}
            </strong>
          </span>
        </div>

        <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
          {MODE_CARDS.map((card) => {
            const Icon = card.icon;
            const active = profile.display_mode === card.id;
            return (
              <button
                key={card.id}
                type="button"
                onClick={() => handleModeChange(card.id)}
                className={`group flex flex-col items-start rounded-2xl border p-3.5 text-left transition-all duration-200 hover:-translate-y-0.5 ${
                  active
                    ? "border-indigo-400/60 bg-indigo-500/12 shadow-[0_0_26px_-8px_rgba(99,102,241,0.55)]"
                    : "border-white/8 bg-white/[0.025] hover:border-white/18 hover:bg-white/[0.05]"
                }`}
              >
                <div className="mb-2 flex w-full items-center justify-between">
                  <div
                    className={`rounded-xl p-2 transition-transform duration-200 group-hover:scale-105 ${
                      active
                        ? "bg-indigo-500/25 text-indigo-300"
                        : "bg-slate-800/80 text-slate-400 group-hover:text-slate-200"
                    }`}
                  >
                    <Icon className="h-4 w-4" />
                  </div>
                  {active && (
                    <span className="rounded-full bg-indigo-500/25 px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wider text-indigo-300">
                      Активен
                    </span>
                  )}
                </div>
                <div className="text-sm font-semibold text-slate-100">{card.title}</div>
                <p className="mt-1 mb-0 text-xs leading-relaxed text-slate-400">
                  {card.subtitle}
                </p>
              </button>
            );
          })}
        </div>
      </section>

      {/* Interactive ROI canvas + Live feed */}
      <div className="grid grid-cols-1 gap-5 xl:grid-cols-12">
        {/* Mini 16:9 ROI preview */}
        <section className="glass-panel xl:col-span-7 rounded-2xl p-4">
          <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
            <div>
              <h3 className="text-sm font-semibold text-slate-100">
                Зоны захвата текста (ROI)
              </h3>
              <p className="mt-0.5 mb-0 text-xs text-slate-400">
                Двигай рамки прямо здесь или открой настройку поверх игры ({settings.hotkeys.toggle_interactive})
              </p>
            </div>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={handleAddZone}
                className="inline-flex items-center gap-1 rounded-xl border border-white/12 bg-white/5 px-2.5 py-1.5 text-xs font-medium text-slate-200 transition hover:bg-white/10"
              >
                <Plus className="h-3.5 w-3.5" />
                Зона
              </button>
              <button
                type="button"
                onClick={() => void api.setOverlayInteractive(!status?.interactive_mode)}
                className={`inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 text-xs font-medium transition ${
                  status?.interactive_mode
                    ? "bg-emerald-500 text-slate-950"
                    : "bg-indigo-500/20 text-indigo-200 border border-indigo-400/35 hover:bg-indigo-500/30"
                }`}
              >
                <Eye className="h-3.5 w-3.5" />
                {status?.interactive_mode ? "Заблокировать зоны" : "Поверх игры"}
              </button>
            </div>
          </div>

          <div className="relative aspect-video w-full overflow-hidden rounded-xl border border-white/10 bg-[radial-gradient(ellipse_at_top,_rgba(99,102,241,0.16),_rgba(7,9,15,0.96))]">
            <div className="pointer-events-none absolute inset-0 flex flex-col items-center justify-center text-slate-600/60">
              <Monitor className="h-9 w-9 mb-1.5" />
              <span className="text-xs font-medium">
                {status?.target_window?.title ??
                  status?.detected_game_title ??
                  "Экран игры (16:9 превью)"}
              </span>
            </div>
            <RoiZoneLayer
              rois={profile.rois}
              onChange={handleRoisChange}
              editable
              compact
            />
          </div>
        </section>

        {/* Live translation tester & stream */}
        <section className="glass-panel xl:col-span-5 flex flex-col rounded-2xl p-4">
          <div className="mb-3 flex items-center justify-between">
            <h3 className="flex items-center gap-1.5 text-sm font-semibold text-slate-100">
              <Sparkles className="h-4 w-4 text-indigo-400" />
              Проверка перевода и живой поток
            </h3>
            <span className="text-[11px] font-mono text-slate-400">
              {profile.source_lang} → {profile.target_lang}
            </span>
          </div>

          <form onSubmit={handleTestTranslate} className="mb-3 flex gap-2">
            <input
              id="test-translate-input"
              name="test_translate_text"
              type="text"
              value={testInput}
              onChange={(e) => setTestInput(e.target.value)}
              placeholder="Введите фразу из игры для теста..."
              className="min-w-0 flex-1 rounded-xl border border-white/10 bg-slate-950/80 px-3 py-2 text-xs text-slate-100 placeholder-slate-500 outline-none focus:border-indigo-400/60"
            />
            <button
              type="submit"
              disabled={testing}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-xl bg-indigo-500 px-3 py-2 text-xs font-semibold text-white transition hover:bg-indigo-400 disabled:opacity-50"
            >
              <Send className="h-3.5 w-3.5" />
              {testing ? "..." : "Тест"}
            </button>
          </form>

          {testError && (
            <div className="mb-3 rounded-xl border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-xs text-rose-300">
              {testError}
            </div>
          )}

          <div className="flex-1 space-y-2.5 overflow-y-auto pr-1 max-h-60">
            {testOutput && (
              <TranslationCard
                translated={testOutput.translated}
                original={testOutput.original}
                style={{ ...settings.style, show_original: true }}
                compact
                badgeText={
                  testOutput.from_cache
                    ? "КЭШ • 0 мс"
                    : `${testOutput.engine_used ?? "OK"} • ${testOutput.latency_ms} мс`
                }
              />
            )}

            {liveBlocks.length > 0 ? (
              liveBlocks.map((b) => (
                <TranslationCard
                  key={`${b.id}-${b.timestamp_ms}`}
                  translated={b.translated}
                  original={b.original}
                  speaker={b.speaker}
                  style={{ ...settings.style, show_original: true }}
                  compact
                  badgeText={
                    b.from_cache
                      ? "КЭШ"
                      : `${b.engine_used ?? "OK"} • ${b.latency_ms} мс`
                  }
                />
              ))
            ) : (
              !testOutput && (
                <div className="flex h-36 flex-col items-center justify-center rounded-xl border border-dashed border-white/10 px-4 text-center text-xs text-slate-500">
                  Выбери игру сверху и нажми «Старт» — или проверь перевод любой фразой выше.
                </div>
              )
            )}
          </div>
        </section>
      </div>
    </div>
  );
}
