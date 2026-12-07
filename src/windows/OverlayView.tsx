import { useEffect, useState } from "react";
import { Lock, Plus, ScanEye, Sparkles } from "lucide-react";
import { RoiZoneLayer } from "../components/RoiZoneLayer";
import { TranslationCard } from "../components/TranslationCard";
import { api } from "../lib/tauriBridge";
import type {
  AppSettings,
  GameProfile,
  PipelineStatus,
  RoiZone,
  TranslatedBlock,
} from "../types/veyra";

export function OverlayView() {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [profiles, setProfiles] = useState<GameProfile[]>([]);
  const [status, setStatus] = useState<PipelineStatus | null>(null);
  const [blocks, setBlocks] = useState<TranslatedBlock[]>([]);
  const [isLensBurst, setIsLensBurst] = useState(false);

  const loadAll = async () => {
    const [st, s, p] = await Promise.all([
      api.getStatus(),
      api.getSettings(),
      api.listProfiles(),
    ]);
    setStatus(st);
    setSettings(s);
    setProfiles(p);
  };

  useEffect(() => {
    void loadAll();
    const unlisteners: Array<() => void> = [];

    void api.listenStatus((nextStatus) => setStatus(nextStatus)).then((u) => unlisteners.push(u));
    void api.listenSettings((nextSettings) => setSettings(nextSettings)).then((u) => unlisteners.push(u));
    void api.listenProfiles(() => void api.listProfiles().then(setProfiles)).then((u) => unlisteners.push(u));
    void api
      .listenTranslations((batch) => {
        setBlocks(batch.blocks);
        setIsLensBurst(batch.is_lens);
      })
      .then((u) => unlisteners.push(u));

    return () => {
      unlisteners.forEach((fn) => fn());
    };
  }, []);

  // Auto-hide Lens burst after 8s and stale AR cards after 15s
  useEffect(() => {
    if (blocks.length === 0) return;
    const ttl = isLensBurst ? 8000 : 15000;
    const timer = window.setTimeout(() => {
      setBlocks([]);
      setIsLensBurst(false);
    }, ttl);
    return () => window.clearTimeout(timer);
  }, [isLensBurst, blocks]);

  const activeProfile =
    profiles.find((p) => p.id === (status?.active_profile_id ?? settings?.active_profile_id)) ??
    profiles[0] ??
    null;

  const isDemoInteractive =
    typeof window !== "undefined" &&
    !("__TAURI_INTERNALS__" in window) &&
    new URLSearchParams(window.location.search).get("interactive") === "1";
  const interactive = (status?.interactive_mode ?? false) || isDemoInteractive;

  const style = settings?.style ?? {
    opacity: 0.78,
    blur_px: 14,
    font_size: 16,
    accent_color: "#6366f1",
    show_original: false,
    text_shadow: true,
    max_width_px: 720,
    seamless_replace: true,
  };

  const handleUpdateRois = async (nextRois: RoiZone[]) => {
    if (!activeProfile) return;
    const updated = { ...activeProfile, rois: nextRois };
    setProfiles((prev) => prev.map((p) => (p.id === updated.id ? updated : p)));
    await api.saveProfile(updated);
  };

  const handleAddZone = () => {
    if (!activeProfile) return;
    const newZone: RoiZone = {
      id: `zone-${Date.now()}`,
      name: `Зона ${activeProfile.rois.length + 1}`,
      x: 0.25,
      y: 0.25,
      width: 0.45,
      height: 0.18,
      role: activeProfile.display_mode === "dock" ? "dialogue" : "area",
    };
    void handleUpdateRois([...activeProfile.rois, newZone]);
  };

  const activeBlocks: TranslatedBlock[] =
    blocks.length > 0
      ? blocks
      : interactive
      ? [
          {
            id: "preview-overlay",
            roi_id: "preview",
            original: "Forgive me for saying so, but you seem a little old to not yet be a master.",
            translated: "Прошу прощения, но вы кажетесь немного староваты, чтобы ещё не стать мастером.",
            x: 0.28,
            y: 0.74,
            width: 0.44,
            height: 0.1,
            speaker: activeProfile?.display_mode === "dock" ? "Хранитель" : null,
            from_cache: true,
            latency_ms: 12,
            timestamp_ms: Date.now(),
            bg_color: "#e6dfd3",
            fg_color: "#221c16",
          },
        ]
      : [];

  const displayMode = isLensBurst ? "lens" : activeProfile?.display_mode ?? "ar";
  const viewW = typeof window !== "undefined" ? window.innerWidth : 1920;
  const viewH = typeof window !== "undefined" ? window.innerHeight : 1080;

  return (
    <div
      className={`relative h-screen w-screen overflow-hidden ${
        interactive ? "bg-slate-950/25 ring-2 ring-inset ring-indigo-500/50" : "bg-transparent"
      }`}
    >
      {/* Subtle non-intrusive live status dot when click-through is active */}
      {!interactive && status?.is_running && (
        <div className="pointer-events-none fixed top-3 right-3 z-40 flex items-center gap-1.5 rounded-full border border-white/10 bg-slate-950/60 px-2.5 py-1 text-[11px] text-slate-300 backdrop-blur-md">
          <span className="h-2 w-2 rounded-full bg-emerald-400 animate-pulse-soft" />
          <span>Veyra</span>
          <span className="text-slate-500">• Alt+I зоны</span>
        </div>
      )}

      {/* Interactive ROI editor toolbar */}
      {interactive && (
        <div className="fixed top-3 left-1/2 z-50 flex -translate-x-1/2 items-center gap-2 whitespace-nowrap rounded-2xl border border-white/15 bg-slate-950/92 px-3.5 py-2 shadow-2xl backdrop-blur-xl">
          <div className="flex items-center gap-2 pr-2 text-xs font-medium text-indigo-300">
            <ScanEye className="h-4 w-4" />
            <span>Настройка зон ({activeProfile?.name ?? "Профиль"})</span>
          </div>
          <button
            type="button"
            onClick={handleAddZone}
            className="inline-flex items-center gap-1.5 rounded-lg border border-indigo-400/30 bg-indigo-500/20 px-3 py-1.5 text-xs font-medium text-indigo-200 transition hover:bg-indigo-500/30"
          >
            <Plus className="h-3.5 w-3.5" />
            Добавить зону
          </button>
          <button
            type="button"
            onClick={() => void api.setOverlayInteractive(false)}
            className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-500 px-3.5 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-emerald-400"
          >
            <Lock className="h-3.5 w-3.5" />
            Готово (В игру • Alt+I)
          </button>
        </div>
      )}

      {/* ROI capture zone overlay in interactive mode */}
      {interactive && activeProfile && (
        <div className="absolute inset-0 z-30">
          <RoiZoneLayer rois={activeProfile.rois} onChange={handleUpdateRois} editable />
        </div>
      )}

      {/* Translated text rendering layer */}
      <div className="pointer-events-none relative z-20 h-full w-full">
        {displayMode === "dock" && activeBlocks.length > 0 && (
          <div className="absolute inset-x-0 bottom-8 flex justify-center px-6">
            <TranslationCard
              translated={activeBlocks.map((b) => b.translated).join("\n")}
              original={activeBlocks.map((b) => b.original).join("\n")}
              speaker={activeBlocks.find((b) => b.speaker)?.speaker}
              style={style}
              badgeText={
                activeBlocks[0]?.from_cache
                  ? "КЭШ"
                  : `${activeBlocks[0]?.latency_ms ?? 0} мс`
              }
              className="w-full"
            />
          </div>
        )}

        {displayMode === "ar" &&
          activeBlocks.map((block) => {
            const boxW = Math.max(48, block.width * viewW);
            const boxH = Math.max(20, block.height * viewH);
            return (
              <div
                key={block.id}
                style={{
                  left: `calc(${block.x * 100}% - 4px)`,
                  top: `calc(${block.y * 100}% - 3px)`,
                  width: `calc(${block.width * 100}% + 10px)`,
                  minHeight: `calc(${block.height * 100}% + 6px)`,
                }}
                className="absolute"
              >
                <TranslationCard
                  translated={block.translated}
                  original={block.original}
                  style={style}
                  replaceInPlace
                  bgColor={block.bg_color}
                  fgColor={block.fg_color}
                  boxWidthPx={boxW}
                  boxHeightPx={boxH}
                />
              </div>
            );
          })}

        {displayMode === "lens" && activeBlocks.length > 0 && (
          <div
            style={{
              left: `${Math.min(62, Math.max(4, activeBlocks[0].x * 100))}%`,
              top: `${Math.min(74, Math.max(6, activeBlocks[0].y * 100))}%`,
            }}
            className="absolute"
          >
            <TranslationCard
              translated={activeBlocks[0].translated}
              original={activeBlocks[0].original}
              style={style}
              badgeText="Линза"
            />
          </div>
        )}

        {interactive && blocks.length === 0 && (
          <div className="fixed bottom-4 left-4 flex items-center gap-2 rounded-xl border border-white/10 bg-slate-950/85 px-3 py-2 text-xs text-slate-300 backdrop-blur-md">
            <Sparkles className="h-3.5 w-3.5 text-indigo-400" />
            <span>Перетащите рамки на области текста игры (диалоги, квесты, имя персонажа)</span>
          </div>
        )}
      </div>
    </div>
  );
}
