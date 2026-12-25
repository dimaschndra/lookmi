use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use winreg::enums::*;
use winreg::RegKey;

use crate::windows_api;

const DESKTOP_SUBKEY: &str = r"Control Panel\Desktop";
const PERSONALIZE_SUBKEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const DWM_SUBKEY: &str = r"SOFTWARE\Microsoft\Windows\DWM";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OriginalBackup {
    pub wallpaper_path: String,
    pub apps_use_light_theme: u32,
    pub system_uses_light_theme: u32,
    pub enable_transparency: u32,
    pub accent_color: u32,
    #[serde(default)]
    pub colorization_color: Option<u32>,
    #[serde(default)]
    pub colorization_afterglow: Option<u32>,
    #[serde(default)]
    pub dwm_color_prevalence: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupStatus {
    pub exists: bool,
    pub path: String,
    pub backup: Option<OriginalBackup>,
}

/// Returns `%APPDATA%\Lookmi\original_backup.json` and ensures `%APPDATA%\Lookmi` exists.
pub fn get_backup_path() -> Result<PathBuf, String> {
    let appdata = dirs::config_dir()
        .ok_or_else(|| "Could not resolve %APPDATA% directory.".to_string())?;
    let lookmi_dir = appdata.join("Lookmi");
    fs::create_dir_all(&lookmi_dir)
        .map_err(|e| format!("Failed to create Lookmi config directory: {e}"))?;
    Ok(lookmi_dir.join("original_backup.json"))
}

fn read_current_windows_settings() -> Result<OriginalBackup, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let wallpaper_path = hkcu
        .open_subkey(DESKTOP_SUBKEY)
        .and_then(|key| key.get_value::<String, _>("WallPaper"))
        .unwrap_or_default();

    let (apps_use_light_theme, system_uses_light_theme, enable_transparency) =
        match hkcu.open_subkey(PERSONALIZE_SUBKEY) {
            Ok(key) => (
                key.get_value::<u32, _>("AppsUseLightTheme").unwrap_or(1),
                key.get_value::<u32, _>("SystemUsesLightTheme").unwrap_or(1),
                key.get_value::<u32, _>("EnableTransparency").unwrap_or(1),
            ),
            Err(_) => (1, 1, 1),
        };

    let (accent_color, colorization_color, colorization_afterglow, dwm_color_prevalence) =
        match hkcu.open_subkey(DWM_SUBKEY) {
            Ok(key) => (
                key.get_value::<u32, _>("AccentColor").unwrap_or(0xFFD77800),
                key.get_value::<u32, _>("ColorizationColor").ok(),
                key.get_value::<u32, _>("ColorizationAfterglow").ok(),
                key.get_value::<u32, _>("ColorPrevalence").ok(),
            ),
            Err(_) => (0xFFD77800, None, None, None),
        };

    Ok(OriginalBackup {
        wallpaper_path,
        apps_use_light_theme,
        system_uses_light_theme,
        enable_transparency,
        accent_color,
        colorization_color,
        colorization_afterglow,
        dwm_color_prevalence,
    })
}

/// Runs automatically on first app launch.
/// Creates `%APPDATA%\Lookmi\original_backup.json` if it does not already exist.
pub fn init_first_run_backup() -> Result<BackupStatus, String> {
    let path = get_backup_path()?;

    if path.exists() {
        let content = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read existing backup: {e}"))?;
        let backup: OriginalBackup = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse existing backup JSON: {e}"))?;

        return Ok(BackupStatus {
            exists: true,
            path: path.to_string_lossy().to_string(),
            backup: Some(backup),
        });
    }

    let snapshot = read_current_windows_settings()?;
    let json = serde_json::to_string_pretty(&snapshot)
        .map_err(|e| format!("Failed to serialize backup JSON: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Failed to write original_backup.json: {e}"))?;

    Ok(BackupStatus {
        exists: true,
        path: path.to_string_lossy().to_string(),
        backup: Some(snapshot),
    })
}

/// Guardrail (Rule 5): Ensure `original_backup.json` exists before any Registry write.
pub fn ensure_backup_exists() -> Result<(), String> {
    let path = get_backup_path()?;
    if !path.exists() {
        init_first_run_backup()?;
    }
    Ok(())
}

#[tauri::command]
pub fn get_backup_status() -> Result<BackupStatus, String> {
    let path = get_backup_path()?;
    if !path.exists() {
        return Ok(BackupStatus {
            exists: false,
            path: path.to_string_lossy().to_string(),
            backup: None,
        });
    }

    let content =
        fs::read_to_string(&path).map_err(|e| format!("Failed to read original_backup.json: {e}"))?;
    let backup: OriginalBackup = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse original_backup.json: {e}"))?;

    Ok(BackupStatus {
        exists: true,
        path: path.to_string_lossy().to_string(),
        backup: Some(backup),
    })
}

#[tauri::command]
pub fn restore_default_windows() -> Result<String, String> {
    let path = get_backup_path()?;
    if !path.exists() {
        return Err("original_backup.json not found. Cannot restore.".to_string());
    }

    let content =
        fs::read_to_string(&path).map_err(|e| format!("Failed to read original_backup.json: {e}"))?;
    let backup: OriginalBackup = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse original_backup.json: {e}"))?;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    // Restore Light/Dark mode & Transparency
    let (personalize_key, _) = hkcu
        .create_subkey(PERSONALIZE_SUBKEY)
        .map_err(|e| format!("Failed to open Personalize registry key: {e}"))?;
    personalize_key
        .set_value("AppsUseLightTheme", &backup.apps_use_light_theme)
        .map_err(|e| format!("Failed to restore AppsUseLightTheme: {e}"))?;
    personalize_key
        .set_value("SystemUsesLightTheme", &backup.system_uses_light_theme)
        .map_err(|e| format!("Failed to restore SystemUsesLightTheme: {e}"))?;
    personalize_key
        .set_value("EnableTransparency", &backup.enable_transparency)
        .map_err(|e| format!("Failed to restore EnableTransparency: {e}"))?;

    // Restore Accent Color & DWM Colorization
    let (dwm_key, _) = hkcu
        .create_subkey(DWM_SUBKEY)
        .map_err(|e| format!("Failed to open DWM registry key: {e}"))?;
    dwm_key
        .set_value("AccentColor", &backup.accent_color)
        .map_err(|e| format!("Failed to restore AccentColor: {e}"))?;
    if let Some(colorization) = backup.colorization_color {
        let _ = dwm_key.set_value("ColorizationColor", &colorization);
    }
    if let Some(afterglow) = backup.colorization_afterglow {
        let _ = dwm_key.set_value("ColorizationAfterglow", &afterglow);
    }
    if let Some(prevalence) = backup.dwm_color_prevalence {
        let _ = dwm_key.set_value("ColorPrevalence", &prevalence);
    }

    // Restore Wallpaper
    if !backup.wallpaper_path.is_empty() {
        windows_api::set_wallpaper(&backup.wallpaper_path)?;
    }

    // Broadcast change to refresh Windows UI immediately
    windows_api::broadcast_theme_change(backup.colorization_color);

    Ok("Pengaturan asli Windows berhasil dikembalikan dari original_backup.json.".to_string())
}
