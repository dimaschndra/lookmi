import { invoke } from "@tauri-apps/api/core";

export interface OriginalBackup {
  wallpaper_path: string;
  apps_use_light_theme: number;
  system_uses_light_theme: number;
  enable_transparency: number;
  accent_color: number;
}

export interface BackupStatus {
  exists: boolean;
  path: string;
  backup: OriginalBackup | null;
}

export interface ApplyBasicThemePayload {
  mode: "light" | "dark";
  accentHex: string;
  transparency: boolean;
  wallpaperPath: string | null;
}

export async function getBackupStatus(): Promise<BackupStatus> {
  return invoke<BackupStatus>("get_backup_status");
}

export async function restoreDefaultWindows(): Promise<string> {
  return invoke<string>("restore_default_windows");
}

export async function applyBasicTheme(
  payload: ApplyBasicThemePayload
): Promise<string> {
  return invoke<string>("apply_basic_theme", {
    mode: payload.mode,
    accentHex: payload.accentHex,
    transparency: payload.transparency,
    wallpaperPath: payload.wallpaperPath,
  });
}
