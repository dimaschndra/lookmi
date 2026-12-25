use winreg::enums::*;
use winreg::RegKey;

use crate::commands::backup;
use crate::windows_api;

const PERSONALIZE_SUBKEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const DWM_SUBKEY: &str = r"SOFTWARE\Microsoft\Windows\DWM";

/// Parses `#RRGGBB` into `(abgr_u32, dwm_argb_u32)` for Windows DWM.
fn parse_hex_colors(hex: &str) -> Result<(u32, u32), String> {
    let cleaned = hex.trim().trim_start_matches('#');
    if cleaned.len() != 6 {
        return Err(format!("Invalid hex color '{hex}'. Expected #RRGGBB."));
    }

    let r = u32::from_str_radix(&cleaned[0..2], 16)
        .map_err(|_| format!("Invalid red component in '{hex}'"))?;
    let g = u32::from_str_radix(&cleaned[2..4], 16)
        .map_err(|_| format!("Invalid green component in '{hex}'"))?;
    let b = u32::from_str_radix(&cleaned[4..6], 16)
        .map_err(|_| format!("Invalid blue component in '{hex}'"))?;

    let abgr = 0xFF00_0000 | (b << 16) | (g << 8) | r;
    let dwm_argb = 0xC400_0000 | (r << 16) | (g << 8) | b;
    Ok((abgr, dwm_argb))
}

#[tauri::command]
pub fn apply_basic_theme(
    mode: String,
    accent_hex: String,
    transparency: bool,
    wallpaper_path: Option<String>,
) -> Result<String, String> {
    // Guardrail (Rule 5): Always verify backup exists before modifying Registry
    backup::ensure_backup_exists()?;

    let light_value: u32 = match mode.to_lowercase().as_str() {
        "light" => 1,
        "dark" => 0,
        _ => return Err(format!("Invalid mode '{mode}'. Use 'light' or 'dark'.")),
    };

    let transparency_value: u32 = if transparency { 1 } else { 0 };
    let (accent_abgr, dwm_argb) = parse_hex_colors(&accent_hex)?;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    // 1. Light/Dark Mode & Transparency (HKCU\...\Themes\Personalize)
    let (personalize_key, _) = hkcu
        .create_subkey(PERSONALIZE_SUBKEY)
        .map_err(|e| format!("Failed to open Personalize registry key: {e}"))?;
    personalize_key
        .set_value("AppsUseLightTheme", &light_value)
        .map_err(|e| format!("Failed to set AppsUseLightTheme: {e}"))?;
    personalize_key
        .set_value("SystemUsesLightTheme", &light_value)
        .map_err(|e| format!("Failed to set SystemUsesLightTheme: {e}"))?;
    personalize_key
        .set_value("EnableTransparency", &transparency_value)
        .map_err(|e| format!("Failed to set EnableTransparency: {e}"))?;

    // 2. Accent Color & DWM Frame Colorization (HKCU\SOFTWARE\Microsoft\Windows\DWM)
    let (dwm_key, _) = hkcu
        .create_subkey(DWM_SUBKEY)
        .map_err(|e| format!("Failed to open DWM registry key: {e}"))?;
    dwm_key
        .set_value("AccentColor", &accent_abgr)
        .map_err(|e| format!("Failed to set AccentColor: {e}"))?;
    let _ = dwm_key.set_value("ColorizationColor", &dwm_argb);
    let _ = dwm_key.set_value("ColorizationAfterglow", &dwm_argb);
    let _ = dwm_key.set_value("ColorPrevalence", &1u32);

    // 3. Wallpaper via SystemParametersInfoW (if provided)
    if let Some(ref path) = wallpaper_path {
        let trimmed = path.trim();
        if !trimmed.is_empty() {
            windows_api::set_wallpaper(trimmed)?;
        }
    }

    // 4. Broadcast WM_SETTINGCHANGE & WM_DWMCOLORIZATIONCOLORCHANGED immediately
    windows_api::broadcast_theme_change(Some(dwm_argb));

    Ok("Tema berhasil diterapkan ke Windows!".to_string())
}
