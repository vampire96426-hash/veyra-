import { Plus, Trash2 } from "lucide-react";
import type { DisplayMode, GameProfile } from "../types/veyra";

interface ProfilesPanelProps {
  profiles: GameProfile[];
  activeProfileId: string;
  onSelectProfile: (id: string) => void;
  onSaveProfile: (profile: GameProfile) => Promise<void>;
  onDeleteProfile: (id: string) => Promise<void>;
}

export function ProfilesPanel({
  profiles,
  activeProfileId,
  onSelectProfile,
  onSaveProfile,
  onDeleteProfile,
}: ProfilesPanelProps) {
  const active = profiles.find((p) => p.id === activeProfileId) ?? profiles[0] ?? null;

  const handleCreate = async () => {
    const newProfile: GameProfile = {
      id: `profile-${Date.now()}`,
      name: "Новая игра",
      exe_name: "",
      display_mode: "ar",
      source_lang: "en-US",
      target_lang: "ru",
      poll_interval_ms: 280,
      debounce_ms: 120,
      rois: [
        {
          id: `roi-${Date.now()}`,
          name: "Основная зона",
          x: 0.15,
          y: 0.65,
          width: 0.7,
          height: 0.25,
          role: "area",
        },
      ],
      glossary: [],
    };
    await onSaveProfile(newProfile);
    onSelectProfile(newProfile.id);
  };

  if (!active) return null;

  return (
    <div className="grid grid-cols-1 gap-5 lg:grid-cols-12">
      {/* Profile list */}
      <div className="lg:col-span-4 space-y-2.5">
        <div className="flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-200">Профили игр</h2>
          <button
            type="button"
            onClick={() => void handleCreate()}
            className="inline-flex items-center gap-1 rounded-xl bg-indigo-500/20 px-2.5 py-1.5 text-xs font-medium text-indigo-200 border border-indigo-400/30 hover:bg-indigo-500/30"
          >
            <Plus className="h-3.5 w-3.5" />
            Создать
          </button>
        </div>

        <div className="space-y-2">
          {profiles.map((p) => {
            const selected = p.id === active.id;
            return (
              <div
                key={p.id}
                onClick={() => onSelectProfile(p.id)}
                className={`cursor-pointer rounded-2xl border p-3 transition ${
                  selected
                    ? "border-indigo-400/60 bg-indigo-500/12"
                    : "border-white/8 bg-white/[0.025] hover:border-white/18"
                }`}
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0">
                    <div className="truncate text-sm font-semibold text-slate-100">
                      {p.name}
                    </div>
                    <div className="mt-1 flex flex-wrap items-center gap-1.5 text-[11px] text-slate-400">
                      <span className="rounded bg-white/8 px-1.5 py-0.5 uppercase">
                        {p.display_mode}
                      </span>
                      <span>
                        {p.source_lang} → {p.target_lang}
                      </span>
                      {p.exe_name && (
                        <span className="truncate text-emerald-400/90 font-mono">
                          {p.exe_name}
                        </span>
                      )}
                    </div>
                  </div>
                  {profiles.length > 1 && (
                    <button
                      type="button"
                      title="Удалить профиль"
                      onClick={(e) => {
                        e.stopPropagation();
                        void onDeleteProfile(p.id);
                      }}
                      className="rounded-lg p-1.5 text-slate-500 hover:bg-rose-500/15 hover:text-rose-400"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </div>

      {/* Editor */}
      <div className="lg:col-span-8 rounded-2xl border border-white/10 bg-slate-900/50 p-5 backdrop-blur-md space-y-4">
        <h3 className="text-sm font-semibold text-slate-100">Настройки профиля</h3>

        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <label className="block space-y-1.5">
            <span className="text-xs font-medium text-slate-300">Название профиля</span>
            <input
              type="text"
              value={active.name}
              onChange={(e) => void onSaveProfile({ ...active, name: e.target.value })}
              className="w-full rounded-xl border border-white/10 bg-slate-950/80 px-3 py-2 text-sm text-slate-100 outline-none focus:border-indigo-400/60"
            />
          </label>

          <label className="block space-y-1.5">
            <span className="text-xs font-medium text-slate-300">
              Процесс игры (.exe для автовыбора)
            </span>
            <input
              type="text"
              value={active.exe_name}
              placeholder="например: javaw.exe или Fate.exe"
              onChange={(e) => void onSaveProfile({ ...active, exe_name: e.target.value })}
              className="w-full rounded-xl border border-white/10 bg-slate-950/80 px-3 py-2 font-mono text-sm text-slate-100 placeholder-slate-600 outline-none focus:border-indigo-400/60"
            />
          </label>

          <label className="block space-y-1.5">
            <span className="text-xs font-medium text-slate-300">Язык оригинала (OCR)</span>
            <select
              value={active.source_lang}
              onChange={(e) => void onSaveProfile({ ...active, source_lang: e.target.value })}
              className="w-full rounded-xl border border-white/10 bg-slate-950/90 px-3 py-2 text-sm text-slate-100 outline-none focus:border-indigo-400/60"
            >
              <option value="en-US">Английский (en-US)</option>
              <option value="ja">Японский (ja)</option>
              <option value="zh-Hans">Китайский упрощённый (zh-Hans)</option>
              <option value="ko">Корейский (ko)</option>
              <option value="de">Немецкий (de)</option>
              <option value="fr">Французский (fr)</option>
              <option value="auto">Авто (языки системы)</option>
            </select>
          </label>

          <label className="block space-y-1.5">
            <span className="text-xs font-medium text-slate-300">Язык перевода</span>
            <select
              value={active.target_lang}
              onChange={(e) => void onSaveProfile({ ...active, target_lang: e.target.value })}
              className="w-full rounded-xl border border-white/10 bg-slate-950/90 px-3 py-2 text-sm text-slate-100 outline-none focus:border-indigo-400/60"
            >
              <option value="ru">Русский (ru)</option>
              <option value="uk">Украинский (uk)</option>
              <option value="en">Английский (en)</option>
            </select>
          </label>

          <label className="block space-y-1.5">
            <span className="text-xs font-medium text-slate-300">Режим оверлея</span>
            <select
              value={active.display_mode}
              onChange={(e) =>
                void onSaveProfile({
                  ...active,
                  display_mode: e.target.value as DisplayMode,
                })
              }
              className="w-full rounded-xl border border-white/10 bg-slate-950/90 px-3 py-2 text-sm text-slate-100 outline-none focus:border-indigo-400/60"
            >
              <option value="ar">AR-Проекция (плашки над текстом)</option>
              <option value="dock">VN Панель диалогов</option>
              <option value="lens">Снайпер / Линза по хоткею</option>
            </select>
          </label>

          <div className="grid grid-cols-2 gap-3">
            <label className="block space-y-1.5">
              <span className="text-xs font-medium text-slate-300">
                Опрос ({active.poll_interval_ms} мс)
              </span>
              <input
                type="range"
                min={140}
                max={1000}
                step={20}
                value={active.poll_interval_ms}
                onChange={(e) =>
                  void onSaveProfile({
                    ...active,
                    poll_interval_ms: Number(e.target.value),
                  })
                }
                className="w-full accent-indigo-500"
              />
            </label>

            <label className="block space-y-1.5">
              <span className="text-xs font-medium text-slate-300">
                Пауза печати ({active.debounce_ms} мс)
              </span>
              <input
                type="range"
                min={0}
                max={400}
                step={20}
                value={active.debounce_ms}
                onChange={(e) =>
                  void onSaveProfile({
                    ...active,
                    debounce_ms: Number(e.target.value),
                  })
                }
                className="w-full accent-indigo-500"
              />
            </label>
          </div>
        </div>
      </div>
    </div>
  );
}
