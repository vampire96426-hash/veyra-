import { useState } from "react";
import { BookOpen, Plus, Trash2 } from "lucide-react";
import type { GameProfile, GlossaryEntry } from "../types/veyra";

interface GlossaryPanelProps {
  profile: GameProfile;
  onSaveProfile: (next: GameProfile) => Promise<void>;
}

export function GlossaryPanel({ profile, onSaveProfile }: GlossaryPanelProps) {
  const [source, setSource] = useState("");
  const [target, setTarget] = useState("");
  const [caseSensitive, setCaseSensitive] = useState(false);

  const handleAdd = (e: React.FormEvent) => {
    e.preventDefault();
    if (!source.trim() || !target.trim()) return;
    const entry: GlossaryEntry = {
      id: `term-${Date.now()}`,
      source: source.trim(),
      target: target.trim(),
      case_sensitive: caseSensitive,
    };
    void onSaveProfile({
      ...profile,
      glossary: [...profile.glossary, entry],
    });
    setSource("");
    setTarget("");
  };

  const handleDelete = (id: string) => {
    void onSaveProfile({
      ...profile,
      glossary: profile.glossary.filter((g) => g.id !== id),
    });
  };

  return (
    <div className="space-y-4">
      <div className="rounded-2xl border border-white/10 bg-slate-900/50 p-4 backdrop-blur-md">
        <div className="mb-3 flex items-center gap-2">
          <BookOpen className="h-4 w-4 text-indigo-400" />
          <h2 className="text-sm font-semibold text-slate-100">
            Глоссарий профиля «{profile.name}»
          </h2>
        </div>
        <p className="mb-4 text-xs text-slate-400">
          Термины подставляются до или во время перевода, чтобы названия предметов, имена персонажей и игровые сокращения (например, <code className="text-slate-200">Creeper → Крипер</code>) переводились точно.
        </p>

        <form onSubmit={handleAdd} className="flex flex-wrap items-center gap-2.5">
          <input
            type="text"
            value={source}
            onChange={(e) => setSource(e.target.value)}
            placeholder="Оригинал (напр. Redstone)"
            className="min-w-[160px] flex-1 rounded-xl border border-white/10 bg-slate-950/80 px-3 py-2 text-xs text-slate-100 placeholder-slate-500 outline-none focus:border-indigo-400/60"
          />
          <input
            type="text"
            value={target}
            onChange={(e) => setTarget(e.target.value)}
            placeholder="Перевод (напр. Редстоун)"
            className="min-w-[160px] flex-1 rounded-xl border border-white/10 bg-slate-950/80 px-3 py-2 text-xs text-slate-100 placeholder-slate-500 outline-none focus:border-indigo-400/60"
          />
          <label className="flex items-center gap-1.5 text-xs text-slate-300 cursor-pointer select-none px-1">
            <input
              type="checkbox"
              checked={caseSensitive}
              onChange={(e) => setCaseSensitive(e.target.checked)}
              className="rounded accent-indigo-500"
            />
            Регистр
          </label>
          <button
            type="submit"
            className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-500 px-3.5 py-2 text-xs font-semibold text-white transition hover:bg-indigo-400"
          >
            <Plus className="h-3.5 w-3.5" />
            Добавить
          </button>
        </form>
      </div>

      <div className="overflow-hidden rounded-2xl border border-white/10 bg-slate-900/40">
        {profile.glossary.length === 0 ? (
          <div className="p-8 text-center text-xs text-slate-500">
            В этом профиле пока нет правил глоссария.
          </div>
        ) : (
          <table className="w-full text-left text-xs">
            <thead className="border-b border-white/10 bg-white/[0.02] text-slate-400">
              <tr>
                <th className="px-4 py-2.5 font-medium">Оригинал</th>
                <th className="px-4 py-2.5 font-medium">Перевод</th>
                <th className="px-4 py-2.5 font-medium">Регистр</th>
                <th className="px-4 py-2.5 text-right font-medium">Действие</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-white/5">
              {profile.glossary.map((item) => (
                <tr key={item.id} className="hover:bg-white/[0.02]">
                  <td className="px-4 py-2.5 font-mono text-slate-200">{item.source}</td>
                  <td className="px-4 py-2.5 text-emerald-300 font-medium">{item.target}</td>
                  <td className="px-4 py-2.5 text-slate-400">
                    {item.case_sensitive ? "Учитывается" : "Любой"}
                  </td>
                  <td className="px-4 py-2.5 text-right">
                    <button
                      type="button"
                      onClick={() => handleDelete(item.id)}
                      className="rounded-lg p-1 text-slate-400 hover:bg-rose-500/15 hover:text-rose-400"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
