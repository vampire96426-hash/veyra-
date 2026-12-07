import type { OverlayStyle } from "../types/veyra";

interface TranslationCardProps {
  translated: string;
  original?: string;
  speaker?: string | null;
  style: OverlayStyle;
  compact?: boolean;
  replaceInPlace?: boolean;
  bgColor?: string | null;
  fgColor?: string | null;
  boxWidthPx?: number;
  boxHeightPx?: number;
  badgeText?: string;
  className?: string;
}

function hexToRgba(hex: string, alpha: number): string {
  const clean = hex.replace("#", "");
  if (clean.length !== 6) return `rgba(99, 102, 241, ${alpha})`;
  const r = parseInt(clean.slice(0, 2), 16);
  const g = parseInt(clean.slice(2, 4), 16);
  const b = parseInt(clean.slice(4, 6), 16);
  if (Number.isNaN(r) || Number.isNaN(g) || Number.isNaN(b)) {
    return `rgba(99, 102, 241, ${alpha})`;
  }
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

function fitSeamlessFontSize(
  text: string,
  boxW?: number,
  boxH?: number,
  preferredMax = 18
): number {
  if (!boxW || !boxH || boxW <= 20 || boxH <= 12) {
    return Math.min(preferredMax, 15);
  }
  const len = Math.max(1, text.length);
  // Estimate optimal font size so text fills ~85% of box area comfortably
  const area = boxW * boxH * 0.85;
  const approxPx = Math.sqrt(area / (len * 0.62));
  return Math.round(Math.max(11, Math.min(preferredMax, approxPx, boxH * 0.72)));
}

export function TranslationCard({
  translated,
  original,
  speaker,
  style,
  compact = false,
  replaceInPlace = false,
  bgColor,
  fgColor,
  boxWidthPx,
  boxHeightPx,
  badgeText,
  className = "",
}: TranslationCardProps) {
  const useSeamless =
    replaceInPlace && style.seamless_replace !== false && Boolean(bgColor) && Boolean(fgColor);

  if (useSeamless && bgColor && fgColor) {
    const fittedSize = fitSeamlessFontSize(
      translated,
      boxWidthPx,
      boxHeightPx,
      Math.max(15, style.font_size + 2)
    );
    return (
      <div
        className={`animate-card-in flex h-full w-full items-center rounded-[4px] px-1 py-0.5 ${className}`}
        style={{
          backgroundColor: bgColor,
          color: fgColor,
          boxShadow: `0 0 8px 5px ${bgColor}`,
        }}
      >
        <p
          className="m-0 w-full leading-[1.24] font-medium whitespace-pre-wrap break-words"
          style={{
            fontSize: `${fittedSize}px`,
          }}
        >
          {translated}
        </p>
      </div>
    );
  }

  const bgAlpha = replaceInPlace
    ? Math.max(0.88, Math.min(0.96, style.opacity + 0.12))
    : Math.max(0, Math.min(0.95, style.opacity));
  const accentGlow = hexToRgba(style.accent_color, 0.3);
  const accentBorder = hexToRgba(style.accent_color, 0.45);

  return (
    <div
      className={`animate-card-in rounded-xl border transition-all duration-200 ${
        replaceInPlace
          ? "px-2.5 py-1.5"
          : compact
          ? "px-3 py-1.5"
          : "px-5 py-3.5"
      } ${className}`}
      style={{
        backgroundColor: `rgba(9, 12, 20, ${bgAlpha})`,
        backdropFilter: style.blur_px > 0 ? `blur(${style.blur_px}px)` : "none",
        WebkitBackdropFilter: style.blur_px > 0 ? `blur(${style.blur_px}px)` : "none",
        borderColor: replaceInPlace ? accentBorder : "rgba(255, 255, 255, 0.13)",
        boxShadow: replaceInPlace
          ? `0 6px 20px -4px rgba(0, 0, 0, 0.78), 0 0 14px -6px ${accentGlow}`
          : `0 12px 32px -8px rgba(0, 0, 0, 0.65), 0 0 0 1px rgba(255,255,255,0.03), 0 0 22px -10px ${accentGlow}`,
        maxWidth: replaceInPlace ? "100%" : `${style.max_width_px}px`,
      }}
    >
      {(speaker || badgeText) && (
        <div className="mb-1.5 flex items-center gap-2">
          {speaker && (
            <span
              className="inline-flex items-center rounded-md px-2 py-0.5 text-xs font-semibold tracking-wide text-white"
              style={{
                backgroundColor: hexToRgba(style.accent_color, 0.25),
                border: `1px solid ${accentBorder}`,
              }}
            >
              {speaker}
            </span>
          )}
          {badgeText && (
            <span className="ml-auto text-[10px] font-medium uppercase tracking-wider text-slate-400">
              {badgeText}
            </span>
          )}
        </div>
      )}

      <p
        className="m-0 leading-snug font-medium text-slate-50 whitespace-pre-wrap break-words"
        style={{
          fontSize: `${
            replaceInPlace
              ? Math.max(12, Math.min(style.font_size, 15))
              : compact
              ? Math.max(12, style.font_size - 2)
              : style.font_size
          }px`,
          textShadow: style.text_shadow
            ? "0 1px 4px rgba(0,0,0,0.9), 0 0 10px rgba(0,0,0,0.6)"
            : "none",
        }}
      >
        {translated}
      </p>

      {style.show_original && original && !replaceInPlace && (
        <p
          className="mt-1.5 mb-0 border-t border-white/10 pt-1 text-xs leading-snug text-slate-400 whitespace-pre-wrap break-words"
          style={{
            textShadow: style.text_shadow ? "0 1px 2px rgba(0,0,0,0.85)" : "none",
          }}
        >
          {original}
        </p>
      )}
    </div>
  );
}
