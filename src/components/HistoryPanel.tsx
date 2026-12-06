import { useMemo, useState } from "react";
import { Check, Copy, Search, Trash2 } from "lucide-react";
import type { HistoryItem } from "../types/veyra";

interface HistoryPanelProps {
  items: HistoryItem[];
  onClear: () => Promise<void>;
}

export function HistoryPanel({ items, onClear }: HistoryPanelProps) {
  const [query, setQuery] = useState("");
  const [copiedId, setCopiedId] = useState<number | null>(null);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return items;
    return items.filter(
      (i) =>
        i.original.toLowerCase().includes(q) ||
        i.translated.toLowerCase().includes(q) ||
        i.game_title.toLowerCase().includes(q)
    );
  }, [items, query]);

  const handleCopy = async (item: HistoryItem) => {
    try {
      await navigator.clipboard.writeText(`${item.translated}\n(${item.original})`);
      setCopiedId(item.id);
      window.setTimeout(() => setCopiedId(null), 1500);
    } catch {
      // Clipboard may be unavailable in restricted contexts
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="relative min-w-[220px] flex-1">
          <Search className="pointer-events-none absolute top-1/2 left-3 h-4 w-4 -translate-y-1/2 text-slate-500" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Поиск по оригиналу, переводу или игре..."
            className="w-full rounded-xl border border-white/10 bg-slate-900/60 py-2 pr-3 pl-9 text-xs text-slate-100 placeholder-slate-500 outline-none focus:border-indigo-400/60"
          />
        </div>
        <button
          type="button"
          onClick={() => void onClear()}
          disabled={items.length === 0}
          className="inline-flex items-center gap-1.5 rounded-xl border border-rose-500/25 bg-rose-500/10 px-3 py-2 text-xs font-medium text-rose-300 transition hover:bg-rose-500/20 disabled:opacity-40"
        >
          <Trash2 className="h-3.5 w-3.5" />
          Очистить историю
        </button>
      </div>

      <div className="space-y-2.5">
        {filtered.length === 0 ? (
          <div className="rounded-2xl border border-dashed border-white/10 p-10 text-center text-xs text-slate-500">
            История переводов пуста.
          </div>
        ) : (
          filtered.map((item) => (
            <div
              key={item.id}
              className="rounded-2xl border border-white/8 bg-slate-900/50 p-3.5 transition hover:border-white/15"
            >
              <div className="mb-1.5 flex flex-wrap items-center justify-between gap-2 text-[11px] text-slate-400">
                <div className="flex items-center gap-2">
                  <span className="font-medium text-indigo-300">{item.game_title}</span>
                  <span>•</span>
                  <span>{item.engine}</span>
                  {item.from_cache && (
                    <span className="rounded bg-emerald-500/15 px-1.5 py-0.5 text-[10px] text-emerald-300">
                      КЭШ
                    </span>
                  )}
                </div>
                <div className="flex items-center gap-2">
                  <span>{new Date(item.created_at).toLocaleTimeString()}</span>
                  <button
                    type="button"
                    onClick={() => void handleCopy(item)}
                    className="rounded-lg p-1 text-slate-400 hover:bg-white/10 hover:text-slate-100"
                    title="Копировать"
                  >
                    {copiedId === item.id ? (
                      <Check className="h-3.5 w-3.5 text-emerald-400" />
                    ) : (
                      <Copy className="h-3.5 w-3.5" />
                    )}
                  </button>
                </div>
              </div>
              <div className="text-sm font-medium text-slate-100">{item.translated}</div>
              <div className="mt-1 text-xs text-slate-400">{item.original}</div>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
