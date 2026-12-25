#[cfg(windows)]
use std::ffi::OsStr;
#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;

#[cfg(windows)]
use windows::Win32::Foundation::{LPARAM, WPARAM};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, SystemParametersInfoW, HWND_BROADCAST, SMTO_ABORTIFHUNG,
    SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER, WM_SETTINGCHANGE,
};

/// Apply wallpaper immediately using Win32 SystemParametersInfoW.
/// Updates user profile and broadcasts change without restarting explorer.exe.
#[cfg(windows)]
pub fn set_wallpaper(path: &str) -> Result<(), String> {
    let wide: Vec<u16> = OsStr::new(path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_ptr() as *mut std::ffi::c_void),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| format!("Failed to set wallpaper via SystemParametersInfoW: {e}"))?;
    }

    Ok(())
}

#[cfg(not(windows))]
pub fn set_wallpaper(_path: &str) -> Result<(), String> {
    Err("Wallpaper customization is only supported on Windows.".to_string())
}

/// Notify Windows shell, UWP/WinUI apps, and DWM that theme/color settings have changed.
#[cfg(windows)]
pub fn broadcast_theme_change(argb_color: Option<u32>) {
    const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x0320;

    let param: Vec<u16> = OsStr::new("ImmersiveColorSet")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut result: usize = 0;
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(param.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            1000,
            Some(&mut result),
        );

        if let Some(argb) = argb_color {
            let _ = SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_DWMCOLORIZATIONCOLORCHANGED,
                WPARAM(argb as usize),
                LPARAM(1),
                SMTO_ABORTIFHUNG,
                1000,
                Some(&mut result),
            );
        }
    }
}

#[cfg(not(windows))]
pub fn broadcast_theme_change(_argb_color: Option<u32>) {}
