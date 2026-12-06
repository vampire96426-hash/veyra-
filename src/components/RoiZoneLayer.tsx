import { useRef, useState } from "react";
import { Move, Trash2 } from "lucide-react";
import type { RoiZone } from "../types/veyra";

interface RoiZoneLayerProps {
  rois: RoiZone[];
  onChange: (next: RoiZone[]) => void;
  editable: boolean;
  compact?: boolean;
}

type DragAction = {
  id: string;
  kind: "move" | "resize";
  startX: number;
  startY: number;
  orig: RoiZone;
};

const ROLE_STYLES: Record<string, { border: string; bg: string; label: string }> = {
  dialogue: {
    border: "border-indigo-400/80",
    bg: "bg-indigo-500/15",
    label: "Диалог",
  },
  speaker: {
    border: "border-amber-400/80",
    bg: "bg-amber-500/15",
    label: "Имя",
  },
  area: {
    border: "border-emerald-400/80",
    bg: "bg-emerald-500/12",
    label: "Область",
  },
};

export function RoiZoneLayer({
  rois,
  onChange,
  editable,
  compact = false,
}: RoiZoneLayerProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [drag, setDrag] = useState<DragAction | null>(null);

  const clamp = (val: number, min: number, max: number) =>
    Math.min(max, Math.max(min, val));

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (!drag || !containerRef.current || !editable) return;
    const rect = containerRef.current.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    const dx = (e.clientX - drag.startX) / rect.width;
    const dy = (e.clientY - drag.startY) / rect.height;

    const updated = rois.map((zone) => {
      if (zone.id !== drag.id) return zone;
      if (drag.kind === "move") {
        return {
          ...zone,
          x: clamp(drag.orig.x + dx, 0, 1 - zone.width),
          y: clamp(drag.orig.y + dy, 0, 1 - zone.height),
        };
      }
      return {
        ...zone,
        width: clamp(drag.orig.width + dx, 0.08, 1 - zone.x),
        height: clamp(drag.orig.height + dy, 0.05, 1 - zone.y),
      };
    });
    onChange(updated);
  };

  const handlePointerUp = () => {
    setDrag(null);
  };

  return (
    <div
      ref={containerRef}
      onPointerMove={handlePointerMove}
      onPointerUp={handlePointerUp}
      onPointerLeave={handlePointerUp}
      className="relative h-full w-full select-none overflow-hidden"
    >
      {rois.map((roi) => {
        const theme = ROLE_STYLES[roi.role] ?? ROLE_STYLES.area;
        return (
          <div
            key={roi.id}
            onPointerDown={(e) => {
              if (!editable) return;
              e.stopPropagation();
              (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
              setDrag({
                id: roi.id,
                kind: "move",
                startX: e.clientX,
                startY: e.clientY,
                orig: { ...roi },
              });
            }}
            style={{
              left: `${roi.x * 100}%`,
              top: `${roi.y * 100}%`,
              width: `${roi.width * 100}%`,
              height: `${roi.height * 100}%`,
            }}
            className={`absolute rounded-lg border-2 ${theme.border} ${theme.bg} transition-shadow ${
              editable ? "cursor-move shadow-[0_0_20px_rgba(99,102,241,0.25)]" : ""
            }`}
          >
            {/* Header label */}
            <div
              className={`flex items-center justify-between gap-1.5 rounded-t-md bg-slate-950/85 px-2 ${
                compact ? "py-0.5 text-[10px]" : "py-1 text-xs"
              } text-slate-200 backdrop-blur-md`}
            >
              <span className="flex items-center gap-1 truncate font-medium">
                <Move className="h-3 w-3 shrink-0 opacity-70" />
                <span className="truncate">{roi.name}</span>
              </span>

              {editable && (
                <div className="flex items-center gap-1" onPointerDown={(e) => e.stopPropagation()}>
                  {!compact && (
                    <select
                      id={`roi-role-${roi.id}`}
                      name="roi_role"
                      aria-label="Роль зоны"
                      value={roi.role}
                      onChange={(e) => {
                        onChange(
                          rois.map((z) =>
                            z.id === roi.id ? { ...z, role: e.target.value } : z
                          )
                        );
                      }}
                      className="rounded border border-white/15 bg-slate-900 px-1.5 py-0.5 text-[11px] text-slate-200 outline-none"
                    >
                      <option value="area">Область</option>
                      <option value="dialogue">Диалог</option>
                      <option value="speaker">Имя</option>
                    </select>
                  )}
                  {rois.length > 1 && (
                    <button
                      type="button"
                      title="Удалить зону"
                      onClick={() => onChange(rois.filter((z) => z.id !== roi.id))}
                      className="rounded p-0.5 text-rose-400 hover:bg-rose-500/20"
                    >
                      <Trash2 className="h-3 w-3" />
                    </button>
                  )}
                </div>
              )}
            </div>

            {/* Resize handle */}
            {editable && (
              <div
                title="Потяните для изменения размера"
                onPointerDown={(e) => {
                  e.stopPropagation();
                  (e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId);
                  setDrag({
                    id: roi.id,
                    kind: "resize",
                    startX: e.clientX,
                    startY: e.clientY,
                    orig: { ...roi },
                  });
                }}
                className="absolute right-0 bottom-0 h-4 w-4 cursor-nwse-resize rounded-tl-md bg-white/80 hover:bg-indigo-400"
              />
            )}
          </div>
        );
      })}
    </div>
  );
}
