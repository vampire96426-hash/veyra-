import { useMemo, useState } from "react";
import {
  Check,
  Gamepad2,
  Monitor,
  Plus,
  RefreshCw,
  Search,
  Sparkles,
  X,
} from "lucide-react";
import type { WindowInfo } from "../types/veyra";

interface ProcessPickerModalProps {
  open: boolean;
  windows: WindowInfo[];
  selectedHwnd: number | null;
  autoDetect: boolean;
  refreshing: boolean;
  onClose: () => void;
  onRefresh: () => void;
  onToggleAutoDetect: (enabled: boolean) => void;
  onSelectWindow: (hwnd: number | null) => void;
  onCreateProfileForWindow: (win: WindowInfo) => void;
}

export function ProcessPickerModal({
  open,
  windows,
  selectedHwnd,
  autoDetect,
  refreshing,
  onClose,
  onRefresh,
  onToggleAutoDetect,
  onSelectWindow,
  onCreateProfileForWindow,
}: ProcessPickerModalProps) {
  const [query, setQuery] = useState("");

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return windows;
    return windows.filter(
      (w) =>
        w.title.toLowerCase().includes(q) || w.exe_name.toLowerCase().includes(q)
    );
  }, [windows, query]);

  if (!open) return null;

  return (
    <div
      onClick={onClose}
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/75 p-4 backdrop-blur-md"
    >
      <div
        onClick={(e) => e.stopPropagation()}
        className="glass-panel animate-modal-in flex max-h-[85vh] w-full max-w-2xl flex-col overflow-hidden rounded-3xl shadow-2xl"
      >
        {/* Header */}
        <div className="flex items-center justify-between border-b border-white/10 px-5 py-4">
          <div className="flex items-center gap-2.5">
            <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-indigo-500/20 text-indigo-300">
              <Gamepad2 className="h-5 w-5" />
            </div>
            <div>
              <h2 className="text-sm font-bold text-white">
                Выбор игры и автоопределение процесса
              </h2>
              <p className="mt-0.5 mb-0 text-xs text-slate-400">
                Привяжи переводчик к конкретному окну или доверь автодетекту
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="rounded-xl p-1.5 text-slate-400 transition hover:bg-white/10 hover:text-white"
          >
            <X className="h-5 w-5" />
          </button>
        </div>

        {/* Auto-detect toggle & search */}
        <div className="space-y-3 border-b border-white/10 bg-slate-950/40 px-5 py-3.5">
          <label className="flex cursor-pointer items-center justify-between gap-3 rounded-2xl border border-indigo-400/25 bg-indigo-500/10 px-4 py-3 transition hover:bg-indigo-500/15">
            <div className="flex items-center gap-3">
              <Sparkles className="h-4 w-4 shrink-0 text-indigo-300" />
              <div>
                <div className="text-xs font-semibold text-white">
                  Умное автоопределение активной игры (.exe)
                </div>
                <div className="text-[11px] text-slate-300/80">
                  Автоматически подхватывает игру в фокусе и переключает её профиль + глоссарий
                </div>
              </div>
            </div>
            <input
              id="modal-autodetect"
              name="modal_autodetect"
              type="checkbox"
              checked={autoDetect}
              onChange={(e) => onToggleAutoDetect(e.target.checked)}
              className="h-4 w-4 accent-indigo-500"
            />
          </label>

          <div className="flex items-center gap-2">
            <div className="relative flex-1">
              <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-500" />
              <input
                id="process-search"
                name="process_search"
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Найти окно по названию или .exe (Minecraft, Fate, BG3...)"
                className="w-full rounded-xl border border-white/10 bg-slate-900/90 py-2 pr-3 pl-9 text-xs text-slate-100 placeholder-slate-500 outline-none focus:border-indigo-400/60"
              />
            </div>
            <button
              type="button"
              onClick={onRefresh}
              className="inline-flex items-center gap-1.5 rounded-xl border border-white/10 bg-white/5 px-3 py-2 text-xs font-medium text-slate-200 transition hover:bg-white/10"
            >
              <RefreshCw className={`h-3.5 w-3.5 ${refreshing ? "animate-spin" : ""}`} />
              Обновить
            </button>
          </div>
        </div>

        {/* List */}
        <div className="flex-1 space-y-2 overflow-y-auto p-5">
          <button
            type="button"
            onClick={() => {
              onSelectWindow(null);
              onClose();
            }}
            className={`flex w-full items-center justify-between rounded-2xl border p-3.5 text-left transition ${
              selectedHwnd === null
                ? "border-emerald-400/50 bg-emerald-500/10"
                : "border-white/8 bg-white/[0.02] hover:border-white/15 hover:bg-white/[0.05]"
            }`}
          >
            <div className="flex items-center gap-3">
              <div className="rounded-xl bg-slate-800/80 p-2 text-emerald-300">
                <Monitor className="h-4 w-4" />
              </div>
              <div>
                <div className="text-xs font-semibold text-white">
                  Весь основной экран / Автодетект активного окна
                </div>
                <div className="text-[11px] text-slate-400">
                  Универсальный вариант — работает с любой запущенной игрой
                </div>
              </div>
            </div>
            {selectedHwnd === null && (
              <span className="inline-flex items-center gap-1 rounded-full bg-emerald-500/20 px-2.5 py-1 text-[11px] font-semibold text-emerald-300">
                <Check className="h-3 w-3" /> Выбрано
              </span>
            )}
          </button>

          {filtered.length === 0 ? (
            <div className="rounded-2xl border border-dashed border-white/10 p-8 text-center text-xs text-slate-500">
              Подходящих открытых окон не найдено. Запусти игру в оконном режиме или «без рамки» и нажми «Обновить».
            </div>
          ) : (
            filtered.map((win) => {
              const selected = selectedHwnd === win.hwnd;
              return (
                <div
                  key={win.hwnd}
                  className={`flex flex-wrap items-center justify-between gap-3 rounded-2xl border p-3.5 transition ${
                    selected
                      ? "border-indigo-400/60 bg-indigo-500/12"
                      : "border-white/8 bg-white/[0.02] hover:border-white/18 hover:bg-white/[0.04]"
                  }`}
                >
                  <button
                    type="button"
                    onClick={() => {
                      onSelectWindow(win.hwnd);
                      onClose();
                    }}
                    className="flex min-w-0 flex-1 items-center gap-3 text-left"
                  >
                    <div className="rounded-xl bg-indigo-500/15 p-2 text-indigo-300">
                      <Gamepad2 className="h-4 w-4" />
                    </div>
                    <div className="min-w-0">
                      <div className="truncate text-xs font-semibold text-slate-100">
                        {win.title}
                      </div>
                      <div className="mt-0.5 flex flex-wrap items-center gap-2 text-[11px] text-slate-400">
                        <span className="font-mono text-emerald-300/90">
                          {win.exe_name || "process"}
                        </span>
                        <span>•</span>
                        <span>
                          {win.width}×{win.height}
                        </span>
                      </div>
                    </div>
                  </button>

                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      onClick={() => {
                        onCreateProfileForWindow(win);
                        onClose();
                      }}
                      title="Создать отдельный профиль и привязать к этому .exe"
                      className="inline-flex items-center gap-1 rounded-xl border border-white/10 bg-white/5 px-2.5 py-1.5 text-[11px] font-medium text-slate-200 transition hover:bg-indigo-500/25 hover:text-white"
                    >
                      <Plus className="h-3 w-3" />
                      Профиль
                    </button>
                    <button
                      type="button"
                      onClick={() => {
                        onSelectWindow(win.hwnd);
                        onClose();
                      }}
                      className={`rounded-xl px-3 py-1.5 text-[11px] font-semibold transition ${
                        selected
                          ? "bg-indigo-500 text-white"
                          : "bg-white/10 text-slate-100 hover:bg-indigo-500 hover:text-white"
                      }`}
                    >
                      {selected ? "Активно" : "Выбрать"}
                    </button>
                  </div>
                </div>
              );
            })
          )}
        </div>
      </div>
    </div>
  );
}
