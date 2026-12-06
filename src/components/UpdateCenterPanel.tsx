import { useEffect, useState } from "react";
import {
  CheckCircle2,
  CloudDownload,
  Lock,
  RefreshCw,
  Rocket,
  ShieldCheck,
  Sparkles,
} from "lucide-react";
import { api } from "../lib/tauriBridge";
import type {
  AppSettings,
  DownloadedUpdate,
  UpdateCheckResult,
  UpdateProgressEvent,
} from "../types/veyra";

interface UpdateCenterPanelProps {
  appVersion: string;
  settings: AppSettings;
  latestCheck: UpdateCheckResult | null;
  onUpdateCheckResult: (res: UpdateCheckResult) => void;
  onSaveSettings: (next: AppSettings) => Promise<void>;
}

export function UpdateCenterPanel({
  appVersion,
  settings,
  latestCheck,
  onUpdateCheckResult,
  onSaveSettings,
}: UpdateCenterPanelProps) {
  const [checking, setChecking] = useState(false);
  const [downloading, setDownloading] = useState(false);
  const [progress, setProgress] = useState<UpdateProgressEvent | null>(null);
  const [downloaded, setDownloaded] = useState<DownloadedUpdate | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void api.listenUpdateProgress((ev) => setProgress(ev)).then((u) => {
      unlisten = u;
    });
    return () => {
      unlisten?.();
    };
  }, []);

  const handleCheck = async () => {
    setChecking(true);
    setError(null);
    setDownloaded(null);
    try {
      const res = await api.checkUpdates(settings.update_channel_url);
      onUpdateCheckResult(res);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setChecking(false);
    }
  };

  const handleDownload = async () => {
    if (!latestCheck?.download_url) return;
    setDownloading(true);
    setError(null);
    setProgress({ stage: "downloading", downloaded_bytes: 0, total_bytes: 0, percent: 0 });
    try {
      const res = await api.downloadUpdate(
        latestCheck.download_url,
        latestCheck.asset_name,
        latestCheck.expected_sha256
      );
      setDownloaded(res);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setDownloading(false);
    }
  };

  const handleInstall = async () => {
    if (!downloaded) return;
    setError(null);
    try {
      await api.installUpdate(downloaded.installer_path);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <div className="space-y-5">
      {/* Hero status card */}
      <section className="glass-panel relative overflow-hidden rounded-3xl p-6">
        <div className="pointer-events-none absolute -top-24 -right-24 h-60 w-60 rounded-full bg-emerald-500/12 blur-3xl" />

        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="flex items-center gap-4">
            <img
              src="/logo.png"
              alt="Veyra"
              className="h-14 w-14 rounded-2xl border border-white/15 shadow-lg shadow-indigo-500/20"
            />
            <div>
              <div className="flex items-center gap-2">
                <h2 className="text-base font-bold text-white">Центр обновлений Veyra</h2>
                <span className="rounded-full border border-indigo-400/35 bg-indigo-500/15 px-2.5 py-0.5 font-mono text-xs font-semibold text-indigo-300">
                  v{appVersion}
                </span>
              </div>
              <p className="mt-1 mb-0 text-xs text-slate-400">
                Заливаешь релиз на GitHub Releases или свой сервер — пользователи обновляются одной кнопкой с проверкой SHA-256.
              </p>
            </div>
          </div>

          <button
            type="button"
            onClick={() => void handleCheck()}
            disabled={checking || downloading}
            className="inline-flex items-center gap-2 rounded-2xl bg-gradient-to-r from-indigo-500 to-emerald-500 px-5 py-2.5 text-xs font-semibold text-white shadow-lg shadow-indigo-500/25 transition hover:brightness-110 disabled:opacity-50"
          >
            <RefreshCw className={`h-4 w-4 ${checking ? "animate-spin" : ""}`} />
            {checking ? "Проверяем сервер..." : "Проверить обновления"}
          </button>
        </div>

        {/* Security badges */}
        <div className="mt-5 grid grid-cols-1 gap-3 sm:grid-cols-3">
          <div className="flex items-center gap-2.5 rounded-2xl border border-white/8 bg-slate-950/60 px-3.5 py-2.5">
            <Lock className="h-4 w-4 shrink-0 text-emerald-400" />
            <div className="text-[11px]">
              <div className="font-semibold text-slate-200">Только HTTPS</div>
              <div className="text-slate-400">Защита от подмены трафика</div>
            </div>
          </div>
          <div className="flex items-center gap-2.5 rounded-2xl border border-white/8 bg-slate-950/60 px-3.5 py-2.5">
            <ShieldCheck className="h-4 w-4 shrink-0 text-indigo-400" />
            <div className="text-[11px]">
              <div className="font-semibold text-slate-200">Проверка SHA-256</div>
              <div className="text-slate-400">Сверка контрольной суммы файла</div>
            </div>
          </div>
          <div className="flex items-center gap-2.5 rounded-2xl border border-white/8 bg-slate-950/60 px-3.5 py-2.5">
            <Sparkles className="h-4 w-4 shrink-0 text-amber-400" />
            <div className="text-[11px]">
              <div className="font-semibold text-slate-200">0% DLL-инъекций</div>
              <div className="text-slate-400">Безопасно для античитов игр</div>
            </div>
          </div>
        </div>
      </section>

      {error && (
        <div className="animate-card-in rounded-2xl border border-rose-500/35 bg-rose-500/10 px-4 py-3 text-xs text-rose-200">
          {error}
        </div>
      )}

      {/* Update check result */}
      {latestCheck && (
        <section className="glass-panel animate-card-in rounded-3xl p-5 space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex items-center gap-2.5">
              {latestCheck.update_available ? (
                <CloudDownload className="h-5 w-5 text-emerald-400" />
              ) : (
                <CheckCircle2 className="h-5 w-5 text-emerald-400" />
              )}
              <div>
                <div className="text-sm font-semibold text-white">
                  {latestCheck.update_available
                    ? `Доступна новая версия v${latestCheck.latest_version}!`
                    : `Установлена актуальная версия v${latestCheck.current_version}`}
                </div>
                {latestCheck.published_at && (
                  <div className="text-[11px] text-slate-400">
                    Дата релиза: {new Date(latestCheck.published_at).toLocaleDateString()}
                  </div>
                )}
              </div>
            </div>

            {latestCheck.update_available && latestCheck.download_url && !downloaded && (
              <button
                type="button"
                onClick={() => void handleDownload()}
                disabled={downloading}
                className="inline-flex items-center gap-2 rounded-xl bg-emerald-500 px-4 py-2 text-xs font-semibold text-slate-950 transition hover:bg-emerald-400 disabled:opacity-50"
              >
                <CloudDownload className="h-4 w-4" />
                {downloading ? "Скачивание..." : "Скачать и проверить SHA-256"}
              </button>
            )}

            {downloaded && (
              <button
                type="button"
                onClick={() => void handleInstall()}
                className="inline-flex items-center gap-2 rounded-xl bg-indigo-500 px-4 py-2 text-xs font-semibold text-white shadow-lg shadow-indigo-500/25 transition hover:bg-indigo-400"
              >
                <Rocket className="h-4 w-4" />
                Установить обновление
              </button>
            )}
          </div>

          {progress && downloading && (
            <div className="space-y-1.5">
              <div className="flex justify-between text-xs text-slate-300">
                <span>
                  {progress.stage === "verifying"
                    ? "Проверяем SHA-256 целостность..."
                    : "Загрузка установщика..."}
                </span>
                <span className="font-mono">{progress.percent}%</span>
              </div>
              <div className="h-2 w-full overflow-hidden rounded-full bg-slate-800">
                <div
                  className="h-full rounded-full bg-gradient-to-r from-indigo-500 to-emerald-400 transition-all duration-200"
                  style={{ width: `${progress.percent}%` }}
                />
              </div>
            </div>
          )}

          {downloaded && (
            <div className="rounded-xl border border-emerald-500/30 bg-emerald-500/10 p-3 text-xs text-emerald-200">
              <div className="font-semibold">
                {downloaded.verified_checksum
                  ? "Контрольная сумма SHA-256 подтверждена!"
                  : "Файл скачан и готов к установке."}
              </div>
              <div className="mt-1 font-mono text-[10px] text-emerald-300/80 break-all">
                SHA-256: {downloaded.sha256}
              </div>
            </div>
          )}

          {latestCheck.release_notes && (
            <div className="rounded-2xl border border-white/8 bg-slate-950/60 p-4 text-xs leading-relaxed text-slate-300 whitespace-pre-wrap">
              {latestCheck.release_notes}
            </div>
          )}
        </section>
      )}

      {/* Server configuration */}
      <section className="glass-panel rounded-3xl p-5 space-y-4">
        <h3 className="text-sm font-semibold text-slate-100">
          Источник обновлений (GitHub Releases или свой сервер)
        </h3>

        <label className="block space-y-1.5">
          <span className="text-xs font-medium text-slate-300">
            URL релиза (GitHub API или JSON-манифест latest.json)
          </span>
          <input
            id="update-channel-url"
            name="update_channel_url"
            type="url"
            value={settings.update_channel_url}
            onChange={(e) =>
              void onSaveSettings({ ...settings, update_channel_url: e.target.value })
            }
            placeholder="https://api.github.com/repos/USERNAME/veyra/releases/latest"
            className="w-full rounded-xl border border-white/10 bg-slate-950/80 px-3.5 py-2.5 font-mono text-xs text-slate-100 outline-none focus:border-indigo-400/60"
          />
        </label>

        <label className="flex cursor-pointer items-center justify-between rounded-xl border border-white/8 bg-white/[0.02] px-3.5 py-2.5">
          <div>
            <div className="text-xs font-medium text-slate-200">
              Автоматически проверять обновления при запуске
            </div>
            <div className="text-[11px] text-slate-400">
              Показывает аккуратный индикатор, если вышла новая версия
            </div>
          </div>
          <input
            id="auto-check-updates"
            name="auto_check_updates"
            type="checkbox"
            checked={settings.auto_check_updates}
            onChange={(e) =>
              void onSaveSettings({ ...settings, auto_check_updates: e.target.checked })
            }
            className="h-4 w-4 accent-indigo-500"
          />
        </label>
      </section>
    </div>
  );
}
