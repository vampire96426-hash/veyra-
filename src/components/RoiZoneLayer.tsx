import { useEffect, useRef, useState } from "react";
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

const ROLE_STYLES: Record<string, { border: string; bg: string }> = {
  dialogue: {
    border: "border-indigo-400/85",
    bg: "bg-indigo-500/15",
  },
  speaker: {
    border: "border-amber-400/85",
    bg: "bg-amber-500/15",
  },
  area: {
    border: "border-emerald-400/85",
    bg: "bg-emerald-500/12",
  },
};

export function RoiZoneLayer({
  rois,
  onChange,
  editable,
  compact = false,
}: RoiZoneLayerProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const dragRef = useRef<DragAction | null>(null);
  const onChangeRef = useRef(onChange);
  onChangeRef.current = onChange;

  const [draggingId, setDraggingId] = useState<string | null>(null);
  const [localRois, setLocalRois] = useState<RoiZone[]>(rois);
  const localRoisRef = useRef<RoiZone[]>(rois);

  // Sync external prop updates only when not actively dragging
  useEffect(() => {
    if (!dragRef.current) {
      setLocalRois(rois);
      localRoisRef.current = rois;
    }
  }, [rois]);

  useEffect(() => {
    const clamp = (val: number, min: number, max: number) =>
      Math.min(max, Math.max(min, val));

    const handleMove = (e: PointerEvent) => {
      const drag = dragRef.current;
      const container = containerRef.current;
      if (!drag || !container) return;

      const rect = container.getBoundingClientRect();
      if (rect.width <= 0 || rect.height <= 0) return;

      const dx = (e.clientX - drag.startX) / rect.width;
      const dy = (e.clientY - drag.startY) / rect.height;

      const updated = localRoisRef.current.map((zone) => {
        if (zone.id !== drag.id) return zone;
        if (drag.kind === "move") {
          return {
            ...zone,
            x: clamp(drag.orig.x + dx, 0, Math.max(0, 1 - drag.orig.width)),
            y: clamp(drag.orig.y + dy, 0, Math.max(0, 1 - drag.orig.height)),
          };
        }
        return {
          ...zone,
          width: clamp(drag.orig.width + dx, 0.08, 1 - drag.orig.x),
          height: clamp(drag.orig.height + dy, 0.05, 1 - drag.orig.y),
        };
      });

      localRoisRef.current = updated;
      setLocalRois(updated);
    };

    const handleUp = () => {
      if (!dragRef.current) return;
      dragRef.current = null;
      setDraggingId(null);
      onChangeRef.current(localRoisRef.current);
    };

    window.addEventListener("pointermove", handleMove);
    window.addEventListener("pointerup", handleUp);
    window.addEventListener("pointercancel", handleUp);
    return () => {
      window.removeEventListener("pointermove", handleMove);
      window.removeEventListener("pointerup", handleUp);
      window.removeEventListener("pointercancel", handleUp);
    };
  }, []);

  const beginDrag = (
    e: React.PointerEvent,
    zone: RoiZone,
    kind: "move" | "resize"
  ) => {
    if (!editable) return;
    e.preventDefault();
    e.stopPropagation();
    dragRef.current = {
      id: zone.id,
      kind,
      startX: e.clientX,
      startY: e.clientY,
      orig: { ...zone },
    };
    setDraggingId(zone.id);
  };

  return (
    <div
      ref={containerRef}
      className="relative h-full w-full touch-none select-none overflow-hidden"
    >
      {localRois.map((roi) => {
        const theme = ROLE_STYLES[roi.role] ?? ROLE_STYLES.area;
        const isDraggingThis = draggingId === roi.id;
        return (
          <div
            key={roi.id}
            onPointerDown={(e) => beginDrag(e, roi, "move")}
            style={{
              left: `${roi.x * 100}%`,
              top: `${roi.y * 100}%`,
              width: `${roi.width * 100}%`,
              height: `${roi.height * 100}%`,
            }}
            className={`absolute rounded-lg border-2 ${theme.border} ${theme.bg} ${
              isDraggingThis
                ? "z-40 shadow-[0_0_28px_rgba(99,102,241,0.5)]"
                : "transition-[box-shadow] duration-150"
            } ${editable ? "cursor-move" : ""}`}
          >
            {/* Header label */}
            <div
              className={`flex items-center justify-between gap-1.5 rounded-t-md bg-slate-950/90 px-2 ${
                compact ? "py-0.5 text-[10px]" : "py-1 text-xs"
              } text-slate-200 backdrop-blur-md`}
            >
              <span className="flex items-center gap-1 truncate font-medium">
                <Move className="h-3 w-3 shrink-0 opacity-70" />
                <span className="truncate">{roi.name}</span>
              </span>

              {editable && (
                <div
                  className="flex items-center gap-1"
                  onPointerDown={(e) => e.stopPropagation()}
                >
                  {!compact && (
                    <select
                      id={`roi-role-${roi.id}`}
                      name="roi_role"
                      aria-label="Роль зоны"
                      value={roi.role}
                      onChange={(e) => {
                        const next = localRoisRef.current.map((z) =>
                          z.id === roi.id ? { ...z, role: e.target.value } : z
                        );
                        localRoisRef.current = next;
                        setLocalRois(next);
                        onChange(next);
                      }}
                      className="rounded border border-white/15 bg-slate-900 px-1.5 py-0.5 text-[11px] text-slate-200 outline-none"
                    >
                      <option value="area">Область</option>
                      <option value="dialogue">Диалог</option>
                      <option value="speaker">Имя</option>
                    </select>
                  )}
                  {localRois.length > 1 && (
                    <button
                      type="button"
                      title="Удалить зону"
                      onClick={() => {
                        const next = localRoisRef.current.filter((z) => z.id !== roi.id);
                        localRoisRef.current = next;
                        setLocalRois(next);
                        onChange(next);
                      }}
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
                onPointerDown={(e) => beginDrag(e, roi, "resize")}
                className="absolute right-0 bottom-0 h-5 w-5 cursor-nwse-resize rounded-tl-md bg-white/85 shadow hover:bg-indigo-400"
              />
            )}
          </div>
        );
      })}
    </div>
  );
}
