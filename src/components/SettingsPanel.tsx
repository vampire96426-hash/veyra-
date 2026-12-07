import { Keyboard, Palette, ShieldCheck, Sparkles } from "lucide-react";
import type { AppSettings, TranslateEngine } from "../types/veyra";
import { TranslationCard } from "./TranslationCard";

interface SettingsPanelProps {
  settings: AppSettings;
  onSaveSettings: (next: AppSettings) => Promise<void>;
}

const ACCENT_PRESETS = ["#6366f1", "#10b981", "#f59e0b", "#ec4899", "#06b6d4"];

export function SettingsPanel({ settings, onSaveSettings }: SettingsPanelProps) {
  const updateStyle = (patch: Partial<AppSettings["style"]>) => {
    void onSaveSettings({
      ...settings,
      style: { ...settings.style, ...patch },
    });
  };

  const needsApiKey =
    settings.engine === "deep_l" ||
    settings.engine === "gemini" ||
    settings.engine === "open_ai_compatible";
  const needsEndpoint =
    settings.engine === "ollama" ||
    settings.engine === "libre_translate" ||
    settings.engine === "open_ai_compatible";
  const needsModel =
    settings.engine === "gemini" ||
    settings.engine === "ollama" ||
    settings.engine === "open_ai_compatible";

  const handleEngineChange = (nextEngine: TranslateEngine) => {
    let nextModel = settings.model_name;
    let nextEndpoint = settings.api_endpoint;

    if (nextEngine === "ollama") {
      if (!nextModel || nextModel === "gemini-2.5-flash" || nextModel === "deepseek/deepseek-chat") {
        nextModel = "qwen2.5:7b";
      }
      if (!nextEndpoint || !nextEndpoint.includes("11434")) {
        nextEndpoint = "http://localhost:11434";
      }
    } else if (nextEngine === "gemini") {
      if (!nextModel || nextModel === "qwen2.5:7b" || nextModel === "deepseek/deepseek-chat") {
        nextModel = "gemini-2.5-flash";
      }
    } else if (nextEngine === "open_ai_compatible") {
      if (!nextModel || nextModel === "gemini-2.5-flash" || nextModel === "qwen2.5:7b") {
        nextModel = "deepseek/deepseek-chat";
      }
      if (!nextEndpoint || nextEndpoint.includes("11434") || nextEndpoint.includes("5000")) {
        nextEndpoint = "https://openrouter.ai/api/v1";
      }
    } else if (nextEngine === "libre_translate") {
      if (!nextEndpoint || nextEndpoint.includes("11434")) {
        nextEndpoint = "http://localhost:5000";
      }
    }

    void onSaveSettings({
      ...settings,
      engine: nextEngine,
      model_name: nextModel,
      api_endpoint: nextEndpoint,
    });
  };

  return (
    <div className="grid grid-cols-1 gap-5 xl:grid-cols-12">
      {/* Translation Engine & General */}
      <div className="xl:col-span-6 space-y-5">
        <section className="glass-panel rounded-2xl p-5 space-y-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Sparkles className="h-4 w-4 text-indigo-400" />
              <h2 className="text-sm font-semibold text-slate-100">
                Движок перевода
              </h2>
            </div>
            <span className="inline-flex items-center gap-1 rounded-full bg-emerald-500/15 px-2.5 py-0.5 text-[10px] font-semibold text-emerald-300">
              <ShieldCheck className="h-3 w-3" /> Авто-резерв
            </span>
          </div>

          <label className="block space-y-1.5">
            <span className="text-xs font-medium text-slate-300">Провайдер</span>
            <select
              id="engine-select"
              name="engine"
              value={settings.engine}
              onChange={(e) => handleEngineChange(e.target.value as TranslateEngine)}
              className="w-full rounded-xl border border-white/10 bg-slate-950/90 px-3 py-2.5 text-sm text-slate-100 outline-none focus:border-indigo-400/60"
            >
              <optgroup label="Бесплатные (работают сразу, без ключей)">
                <option value="smart_auto">
                  ★ Умный Авто-режим (Автоматический подбор движка)
                </option>
                <option value="yandex_free">Яндекс Переводчик</option>
                <option value="google_free">Google Translate</option>
                <option value="bing_free">Microsoft Translator</option>
                <option value="lingva_free">Lingva Translate</option>
                <option value="my_memory">MyMemory</option>
              </optgroup>
              <optgroup label="Нейросети с контекстом диалогов и API">
                <option value="gemini">Gemini Flash (Контекстный перевод)</option>
                <option value="open_ai_compatible">
                  OpenAI-совместимый API (OpenRouter / DeepSeek / LM Studio)
                </option>
                <option value="deep_l">DeepL API</option>
                <option value="ollama">Ollama (Локально на ПК)</option>
                <option value="libre_translate">LibreTranslate (Свой сервер)</option>
              </optgroup>
            </select>
          </label>

          <p className="m-0 rounded-xl border border-white/8 bg-slate-950/50 px-3 py-2 text-[11px] leading-relaxed text-slate-400">
            Умный авто-режим автоматически подбирает доступный движок перевода, чтобы игровой текст и диалоги переводились без задержек и сбоев.
          </p>

          {needsApiKey && (
            <label className="block space-y-1.5">
              <span className="text-xs font-medium text-slate-300">
                API Ключ {settings.engine === "open_ai_compatible" ? "(для LM Studio можно оставить пустым)" : ""}
              </span>
              <input
                id="api-key-input"
                name="api_key"
                type="password"
                autoComplete="off"
                value={settings.api_key}
                onChange={(e) =>
                  void onSaveSettings({ ...settings, api_key: e.target.value })
                }
                placeholder="Вставьте API ключ (хранится только локально)..."
                className="w-full rounded-xl border border-white/10 bg-slate-950/80 px-3 py-2 text-sm text-slate-100 outline-none focus:border-indigo-400/60"
              />
            </label>
          )}

          {needsEndpoint && (
            <label className="block space-y-1.5">
              <span className="text-xs font-medium text-slate-300">URL сервера / API</span>
              <input
                id="api-endpoint-input"
                name="api_endpoint"
                type="text"
                value={settings.api_endpoint}
                onChange={(e) =>
                  void onSaveSettings({ ...settings, api_endpoint: e.target.value })
                }
                placeholder="http://localhost:11434"
                className="w-full rounded-xl border border-white/10 bg-slate-950/80 px-3 py-2 font-mono text-sm text-slate-100 outline-none focus:border-indigo-400/60"
              />
            </label>
          )}

          {needsModel && (
            <label className="block space-y-1.5">
              <span className="text-xs font-medium text-slate-300">Модель</span>
              <input
                id="model-name-input"
                name="model_name"
                type="text"
                value={settings.model_name}
                onChange={(e) =>
                  void onSaveSettings({ ...settings, model_name: e.target.value })
                }
                placeholder={
                  settings.engine === "gemini"
                    ? "gemini-2.5-flash"
                    : settings.engine === "open_ai_compatible"
                    ? "deepseek/deepseek-chat"
                    : "qwen2.5:7b"
                }
                className="w-full rounded-xl border border-white/10 bg-slate-950/80 px-3 py-2 font-mono text-sm text-slate-100 outline-none focus:border-indigo-400/60"
              />
            </label>
          )}

          <label className="flex items-center justify-between rounded-xl border border-white/8 bg-white/[0.02] px-3.5 py-2.5 cursor-pointer">
            <div>
              <div className="text-xs font-medium text-slate-200">
                Автовыбор профиля по .exe игры
              </div>
              <div className="text-[11px] text-slate-400">
                Автоматически переключает профиль, когда окно игры в фокусе
              </div>
            </div>
            <input
              id="auto-detect-game-checkbox"
              name="auto_detect_game"
              type="checkbox"
              checked={settings.auto_detect_game}
              onChange={(e) =>
                void onSaveSettings({ ...settings, auto_detect_game: e.target.checked })
              }
              className="h-4 w-4 accent-indigo-500"
            />
          </label>
        </section>

        {/* Hotkeys */}
        <section className="glass-panel rounded-2xl p-5 space-y-3">
          <div className="flex items-center gap-2">
            <Keyboard className="h-4 w-4 text-emerald-400" />
            <h2 className="text-sm font-semibold text-slate-100">Глобальные хоткеи</h2>
          </div>
          <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 text-xs">
            {[
              ["Старт / Пауза захвата", settings.hotkeys.toggle_capture],
              ["Линза под курсором", settings.hotkeys.lens_capture],
              ["Редактор зон поверх игры", settings.hotkeys.toggle_interactive],
              ["Показать / скрыть панель", settings.hotkeys.toggle_dashboard],
            ].map(([label, key]) => (
              <div
                key={label}
                className="flex items-center justify-between rounded-xl border border-white/8 bg-slate-950/60 px-3 py-2"
              >
                <span className="text-slate-300">{label}</span>
                <kbd className="rounded-md border border-white/15 bg-white/8 px-2 py-0.5 font-mono text-[11px] text-indigo-300">
                  {key}
                </kbd>
              </div>
            ))}
          </div>
        </section>
      </div>

      {/* Overlay appearance + live preview */}
      <div className="xl:col-span-6 space-y-5">
        <section className="glass-panel rounded-2xl p-5 space-y-4">
          <div className="flex items-center gap-2">
            <Palette className="h-4 w-4 text-indigo-400" />
            <h2 className="text-sm font-semibold text-slate-100">
              Внешний вид оверлея и Live-превью
            </h2>
          </div>

          <div className="relative flex min-h-36 items-center justify-center overflow-hidden rounded-xl border border-white/10 bg-[linear-gradient(135deg,#1e1b4b_0%,#0f172a_48%,#064e3b_100%)] p-4">
            <TranslationCard
              translated="Древний механизм активирован. Нажмите [E], чтобы войти в портал."
              original="Ancient mechanism activated. Press [E] to enter the portal."
              speaker="Хранитель врат"
              style={settings.style}
              badgeText="LIVE ПРЕВЬЮ"
            />
          </div>

          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <label className="space-y-1">
              <div className="flex justify-between text-xs text-slate-300">
                <span>Прозрачность фона</span>
                <span className="font-mono">{Math.round(settings.style.opacity * 100)}%</span>
              </div>
              <input
                id="style-opacity"
                name="style_opacity"
                type="range"
                min={0}
                max={0.95}
                step={0.05}
                value={settings.style.opacity}
                onChange={(e) => updateStyle({ opacity: Number(e.target.value) })}
                className="w-full accent-indigo-500"
              />
            </label>

            <label className="space-y-1">
              <div className="flex justify-between text-xs text-slate-300">
                <span>Размытие (Blur)</span>
                <span className="font-mono">{settings.style.blur_px} px</span>
              </div>
              <input
                id="style-blur"
                name="style_blur"
                type="range"
                min={0}
                max={24}
                step={2}
                value={settings.style.blur_px}
                onChange={(e) => updateStyle({ blur_px: Number(e.target.value) })}
                className="w-full accent-indigo-500"
              />
            </label>

            <label className="space-y-1">
              <div className="flex justify-between text-xs text-slate-300">
                <span>Размер шрифта</span>
                <span className="font-mono">{settings.style.font_size} px</span>
              </div>
              <input
                id="style-font-size"
                name="style_font_size"
                type="range"
                min={12}
                max={28}
                step={1}
                value={settings.style.font_size}
                onChange={(e) => updateStyle({ font_size: Number(e.target.value) })}
                className="w-full accent-indigo-500"
              />
            </label>

            <label className="space-y-1">
              <div className="flex justify-between text-xs text-slate-300">
                <span>Макс. ширина</span>
                <span className="font-mono">{settings.style.max_width_px} px</span>
              </div>
              <input
                id="style-max-width"
                name="style_max_width"
                type="range"
                min={360}
                max={1100}
                step={40}
                value={settings.style.max_width_px}
                onChange={(e) => updateStyle({ max_width_px: Number(e.target.value) })}
                className="w-full accent-indigo-500"
              />
            </label>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3 pt-1">
            <div className="flex items-center gap-2">
              <span className="text-xs text-slate-300">Акцент:</span>
              {ACCENT_PRESETS.map((color) => (
                <button
                  key={color}
                  type="button"
                  aria-label={`Цвет ${color}`}
                  onClick={() => updateStyle({ accent_color: color })}
                  className={`h-6 w-6 rounded-full border-2 transition ${
                    settings.style.accent_color === color
                      ? "scale-110 border-white"
                      : "border-transparent opacity-75 hover:opacity-100"
                  }`}
                  style={{ backgroundColor: color }}
                />
              ))}
            </div>

            <div className="flex flex-wrap items-center gap-4 text-xs text-slate-300">
              <label className="flex items-center gap-1.5 cursor-pointer">
                <input
                  id="style-seamless-replace"
                  name="style_seamless_replace"
                  type="checkbox"
                  checked={settings.style.seamless_replace !== false}
                  onChange={(e) => updateStyle({ seamless_replace: e.target.checked })}
                  className="accent-indigo-500"
                />
                Нативная замена текста (стиль Lookupper)
              </label>
              <label className="flex items-center gap-1.5 cursor-pointer">
                <input
                  id="style-show-original"
                  name="style_show_original"
                  type="checkbox"
                  checked={settings.style.show_original}
                  onChange={(e) => updateStyle({ show_original: e.target.checked })}
                  className="accent-indigo-500"
                />
                Показывать оригинал
              </label>
              <label className="flex items-center gap-1.5 cursor-pointer">
                <input
                  id="style-text-shadow"
                  name="style_text_shadow"
                  type="checkbox"
                  checked={settings.style.text_shadow}
                  onChange={(e) => updateStyle({ text_shadow: e.target.checked })}
                  className="accent-indigo-500"
                />
                Тень текста
              </label>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
}
