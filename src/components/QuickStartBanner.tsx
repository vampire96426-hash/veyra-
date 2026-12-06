import { CheckCircle2, Crosshair, Gamepad2, Play, Sparkles, X } from "lucide-react";

interface QuickStartBannerProps {
  isRunning: boolean;
  hasTargetWindow: boolean;
  autoDetect: boolean;
  onOpenPicker: () => void;
  onToggleCapture: () => void;
  onOpenZones: () => void;
  onDismiss: () => void;
}

export function QuickStartBanner({
  isRunning,
  hasTargetWindow,
  autoDetect,
  onOpenPicker,
  onToggleCapture,
  onOpenZones,
  onDismiss,
}: QuickStartBannerProps) {
  const step1Done = hasTargetWindow || autoDetect;

  return (
    <section className="glass-panel animate-card-in relative overflow-hidden rounded-2xl p-4 sm:p-5">
      <div className="pointer-events-none absolute -top-20 -right-20 h-48 w-48 rounded-full bg-indigo-500/15 blur-3xl" />

      <div className="mb-3.5 flex items-start justify-between gap-3">
        <div className="flex items-center gap-2.5">
          <div className="flex h-8 w-8 items-center justify-center rounded-xl bg-gradient-to-br from-indigo-500/30 to-emerald-500/30 text-indigo-300 ring-1 ring-white/10">
            <Sparkles className="h-4 w-4" />
          </div>
          <div>
            <h2 className="text-sm font-semibold text-white">
              Быстрый старт за 3 шага — работает сразу, без ключей и консоли
            </h2>
            <p className="mt-0.5 mb-0 text-xs text-slate-400">
              Игры запускай в режиме «Окно без рамки» или «В окне» — клики мыши проходят сквозь оверлей.
            </p>
          </div>
        </div>
        <button
          type="button"
          onClick={onDismiss}
          title="Скрыть подсказку"
          className="rounded-lg p-1.5 text-slate-400 transition hover:bg-white/10 hover:text-white"
        >
          <X className="h-4 w-4" />
        </button>
      </div>

      <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
        {/* Step 1 */}
        <button
          type="button"
          onClick={onOpenPicker}
          className="group flex items-start gap-3 rounded-xl border border-white/10 bg-slate-950/60 p-3 text-left transition-all duration-200 hover:-translate-y-0.5 hover:border-indigo-400/50 hover:bg-indigo-500/10"
        >
          <div
            className={`mt-0.5 flex h-7 w-7 shrink-0 items-center justify-center rounded-lg text-xs font-bold ${
              step1Done
                ? "bg-emerald-500/20 text-emerald-300"
                : "bg-indigo-500/20 text-indigo-300"
            }`}
          >
            {step1Done ? <CheckCircle2 className="h-4 w-4" /> : "1"}
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-1.5 text-xs font-semibold text-slate-100">
              <Gamepad2 className="h-3.5 w-3.5 text-indigo-300" />
              Выбери игру или Автодетект
            </div>
            <p className="mt-1 mb-0 text-[11px] leading-relaxed text-slate-400">
              {autoDetect
                ? "Автоопределение включено — можно просто переключиться в игру."
                : "Укажи процесс игры из списка открытых окон."}
            </p>
          </div>
        </button>

        {/* Step 2 */}
        <button
          type="button"
          onClick={onToggleCapture}
          className="group flex items-start gap-3 rounded-xl border border-white/10 bg-slate-950/60 p-3 text-left transition-all duration-200 hover:-translate-y-0.5 hover:border-emerald-400/50 hover:bg-emerald-500/10"
        >
          <div
            className={`mt-0.5 flex h-7 w-7 shrink-0 items-center justify-center rounded-lg text-xs font-bold ${
              isRunning
                ? "bg-emerald-500/25 text-emerald-300"
                : "bg-indigo-500/20 text-indigo-300"
            }`}
          >
            {isRunning ? <CheckCircle2 className="h-4 w-4" /> : "2"}
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-1.5 text-xs font-semibold text-slate-100">
              <Play className="h-3.5 w-3.5 text-emerald-300" />
              Нажми «Старт» (Alt+T)
            </div>
            <p className="mt-1 mb-0 text-[11px] leading-relaxed text-slate-400">
              Бесплатный каскад (Google / Bing / Яндекс / Lingva) начнёт переводить сам.
            </p>
          </div>
        </button>

        {/* Step 3 */}
        <button
          type="button"
          onClick={onOpenZones}
          className="group flex items-start gap-3 rounded-xl border border-white/10 bg-slate-950/60 p-3 text-left transition-all duration-200 hover:-translate-y-0.5 hover:border-amber-400/50 hover:bg-amber-500/10"
        >
          <div className="mt-0.5 flex h-7 w-7 shrink-0 items-center justify-center rounded-lg bg-amber-500/20 text-xs font-bold text-amber-300">
            3
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-1.5 text-xs font-semibold text-slate-100">
              <Crosshair className="h-3.5 w-3.5 text-amber-300" />
              Подгони рамку (Alt+I) или Линзу (Alt+L)
            </div>
            <p className="mt-1 mb-0 text-[11px] leading-relaxed text-slate-400">
              Перетяни зону на диалоги/квесты прямо поверх игры и вернись в игру по Alt+I.
            </p>
          </div>
        </button>
      </div>
    </section>
  );
}
