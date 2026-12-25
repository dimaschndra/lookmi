import { create } from "zustand";
import type { BackupStatus } from "../lib/tauri";

interface ThemeTestState {
  mode: "light" | "dark";
  accentHex: string;
  transparency: boolean;
  wallpaperPath: string | null;
  backupStatus: BackupStatus | null;
  loading: boolean;
  message: { type: "success" | "error"; text: string } | null;

  setMode: (mode: "light" | "dark") => void;
  setAccentHex: (hex: string) => void;
  setTransparency: (enabled: boolean) => void;
  setWallpaperPath: (path: string | null) => void;
  setBackupStatus: (status: BackupStatus | null) => void;
  setLoading: (loading: boolean) => void;
  setMessage: (msg: { type: "success" | "error"; text: string } | null) => void;
}

export const useThemeStore = create<ThemeTestState>((set) => ({
  mode: "dark",
  accentHex: "#3b82f6",
  transparency: true,
  wallpaperPath: null,
  backupStatus: null,
  loading: false,
  message: null,

  setMode: (mode) => set({ mode }),
  setAccentHex: (accentHex) => set({ accentHex }),
  setTransparency: (transparency) => set({ transparency }),
  setWallpaperPath: (wallpaperPath) => set({ wallpaperPath }),
  setBackupStatus: (backupStatus) => set({ backupStatus }),
  setLoading: (loading) => set({ loading }),
  setMessage: (message) => set({ message }),
}));
