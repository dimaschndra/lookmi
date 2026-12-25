import { useEffect } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  applyBasicTheme,
  getBackupStatus,
  restoreDefaultWindows,
} from "./lib/tauri";
import { useThemeStore } from "./store/useThemeStore";

export default function App() {
  const {
    mode,
    accentHex,
    transparency,
    wallpaperPath,
    backupStatus,
    loading,
    message,
    setMode,
    setAccentHex,
    setTransparency,
    setWallpaperPath,
    setBackupStatus,
    setLoading,
    setMessage,
  } = useThemeStore();

  const refreshBackupStatus = async () => {
    try {
      const status = await getBackupStatus();
      setBackupStatus(status);
    } catch (err) {
      setMessage({
        type: "error",
        text: `Gagal membaca status backup: ${String(err)}`,
      });
    }
  };

  useEffect(() => {
    void refreshBackupStatus();
  }, []);

  const handlePickWallpaper = async () => {
    try {
      const selected = await open({
        multiple: false,
        title: "Pilih Gambar Wallpaper",
        filters: [
          {
            name: "Images",
            extensions: ["png", "jpg", "jpeg", "bmp", "webp"],
          },
        ],
      });
      if (typeof selected === "string") {
        setWallpaperPath(selected);
      }
    } catch (err) {
      setMessage({
        type: "error",
        text: `Gagal membuka dialog file: ${String(err)}`,
      });
    }
  };

  const handleApply = async () => {
    setLoading(true);
    setMessage(null);
    try {
      const res = await applyBasicTheme({
        mode,
        accentHex,
        transparency,
        wallpaperPath,
      });
      setMessage({ type: "success", text: res });
      await refreshBackupStatus();
    } catch (err) {
      setMessage({ type: "error", text: String(err) });
    } finally {
      setLoading(false);
    }
  };

  const handleRestore = async () => {
    setLoading(true);
    setMessage(null);
    try {
      const res = await restoreDefaultWindows();
      setMessage({ type: "success", text: res });
    } catch (err) {
      setMessage({ type: "error", text: String(err) });
    } finally {
      setLoading(false);
    }
  };

  return (
    <main className="min-h-screen bg-slate-950 text-slate-100 flex items-center justify-center p-6">
      <div className="w-full max-w-xl rounded-2xl border border-slate-800 bg-slate-900/80 p-6 shadow-xl space-y-6">
        {/* Header */}
        <header className="flex items-center justify-between border-b border-slate-800 pb-4">
          <div>
            <h1 className="text-xl font-semibold tracking-tight">
              Lookmi v1.0
            </h1>
            <p className="text-xs text-slate-400">
              Tahap 1 — Fondasi, Auto-Backup &amp; Tema Dasar
            </p>
          </div>
          <span className="rounded-full bg-slate-800 px-3 py-1 text-xs font-medium text-slate-300">
            Safe HKCU Mode
          </span>
        </header>

        {/* Backup Status */}
        <section className="rounded-xl border border-slate-800 bg-slate-950/60 p-4">
          <div className="flex items-center justify-between">
            <span className="text-sm font-medium text-slate-200">
              Status Safety Backup
            </span>
            {backupStatus?.exists ? (
              <span className="inline-flex items-center gap-1.5 rounded-full bg-emerald-500/15 px-2.5 py-0.5 text-xs font-medium text-emerald-400">
                <span className="h-1.5 w-1.5 rounded-full bg-emerald-400" />
                Tersimpan
              </span>
            ) : (
              <span className="inline-flex items-center gap-1.5 rounded-full bg-amber-500/15 px-2.5 py-0.5 text-xs font-medium text-amber-400">
                <span className="h-1.5 w-1.5 rounded-full bg-amber-400" />
                Belum Tersimpan
              </span>
            )}
          </div>
          <p className="mt-1.5 text-xs text-slate-400 break-all">
            {backupStatus?.path ?? "%APPDATA%\\Lookmi\\original_backup.json"}
          </p>
        </section>

        {/* Controls */}
        <section className="space-y-4">
          {/* Light / Dark Mode */}
          <div className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/40 p-4">
            <div>
              <p className="text-sm font-medium">Mode Windows</p>
              <p className="text-xs text-slate-400">
                AppsUseLightTheme &amp; SystemUsesLightTheme
              </p>
            </div>
            <div className="flex rounded-lg bg-slate-800 p-1">
              <button
                type="button"
                onClick={() => setMode("light")}
                className={`rounded-md px-3 py-1.5 text-xs font-medium transition ${
                  mode === "light"
                    ? "bg-slate-100 text-slate-950"
                    : "text-slate-300 hover:text-white"
                }`}
              >
                Light
              </button>
              <button
                type="button"
                onClick={() => setMode("dark")}
                className={`rounded-md px-3 py-1.5 text-xs font-medium transition ${
                  mode === "dark"
                    ? "bg-slate-100 text-slate-950"
                    : "text-slate-300 hover:text-white"
                }`}
              >
                Dark
              </button>
            </div>
          </div>

          {/* Accent Color */}
          <div className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/40 p-4">
            <div>
              <p className="text-sm font-medium">Warna Aksen</p>
              <p className="text-xs text-slate-400">
                HKCU\SOFTWARE\Microsoft\Windows\DWM\AccentColor
              </p>
            </div>
            <div className="flex items-center gap-2.5">
              <span className="font-mono text-xs uppercase text-slate-300">
                {accentHex}
              </span>
              <input
                type="color"
                value={accentHex}
                onChange={(e) => setAccentHex(e.target.value)}
                aria-label="Pilih warna aksen"
                className="h-9 w-12 cursor-pointer rounded-md border border-slate-700 bg-transparent p-0.5"
              />
            </div>
          </div>

          {/* Transparency */}
          <div className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/40 p-4">
            <div>
              <p className="text-sm font-medium">Efek Transparansi</p>
              <p className="text-xs text-slate-400">EnableTransparency</p>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={transparency}
              onClick={() => setTransparency(!transparency)}
              className={`relative inline-flex h-6 w-11 items-center rounded-full transition ${
                transparency ? "bg-blue-500" : "bg-slate-700"
              }`}
            >
              <span
                className={`inline-block h-4 w-4 transform rounded-full bg-white transition ${
                  transparency ? "translate-x-6" : "translate-x-1"
                }`}
              />
            </button>
          </div>

          {/* Wallpaper Picker */}
          <div className="rounded-xl border border-slate-800 bg-slate-950/40 p-4 space-y-2.5">
            <div className="flex items-center justify-between">
              <div>
                <p className="text-sm font-medium">Wallpaper</p>
                <p className="text-xs text-slate-400">
                  Opsional — kosongkan untuk mempertahankan wallpaper sekarang
                </p>
              </div>
              <div className="flex items-center gap-2">
                {wallpaperPath && (
                  <button
                    type="button"
                    onClick={() => setWallpaperPath(null)}
                    className="rounded-lg border border-slate-700 px-2.5 py-1.5 text-xs text-slate-300 hover:bg-slate-800"
                  >
                    Hapus
                  </button>
                )}
                <button
                  type="button"
                  onClick={handlePickWallpaper}
                  className="rounded-lg bg-slate-800 px-3 py-1.5 text-xs font-medium text-slate-100 hover:bg-slate-700"
                >
                  Pilih Gambar
                </button>
              </div>
            </div>
            {wallpaperPath && (
              <p className="truncate rounded-md bg-slate-900 px-2.5 py-1.5 font-mono text-xs text-slate-300">
                {wallpaperPath}
              </p>
            )}
          </div>
        </section>

        {/* Feedback Banner */}
        {message && (
          <div
            className={`rounded-xl border px-4 py-3 text-xs ${
              message.type === "success"
                ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
                : "border-rose-500/30 bg-rose-500/10 text-rose-300"
            }`}
          >
            {message.text}
          </div>
        )}

        {/* Action Buttons */}
        <footer className="flex flex-col sm:flex-row gap-3 pt-2">
          <button
            type="button"
            disabled={loading}
            onClick={handleApply}
            className="flex-1 rounded-xl bg-blue-600 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-blue-500 disabled:opacity-50"
          >
            {loading ? "Memproses..." : "Apply"}
          </button>
          <button
            type="button"
            disabled={loading || !backupStatus?.exists}
            onClick={handleRestore}
            className="flex-1 rounded-xl bg-red-600 px-4 py-2.5 text-sm font-semibold text-white transition hover:bg-red-500 disabled:opacity-50"
          >
            1-Click Restore Default
          </button>
        </footer>
      </div>
    </main>
  );
}
