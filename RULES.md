## WINDOWS SAFETY GUARDRAILS (STRICT — DO NOT VIOLATE)

Kamu WAJIB mematuhi batasan keamanan Windows berikut selama mengembangkan Lookmi. Jika sebuah fitur terasa butuh melanggar aturan ini, BERHENTI dan diskusikan alternatif amannya terlebih dahulu:

1. **DILARANG Memodifikasi File Sistem & DLL:**
   - JANGAN PERNAH menyentuh, mem-patch, mengganti, atau menulis ke `C:\Windows`, `C:\Windows\System32`, `uxtheme.dll`, `themeui.dll`, `explorer.exe`, atau file sistem OS lainnya.
   - JANGAN PERNAH menyarankan atau membuat script untuk mematikan Windows Defender, UAC, atau mengubah izin sistem (*takeown* / *icacls*).

2. **Batasan Ketat Windows Registry (Hanya `HKCU`):**
   - HANYA boleh menulis di `HKEY_CURRENT_USER` (`HKCU`) pada key personalisasi yang aman:
     - `HKCU\Control Panel\Desktop` (Wallpaper)
     - `HKCU\Control Panel\Cursors` (Kursor)
     - `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize` (Light/Dark & Transparansi)
     - `HKCU\SOFTWARE\Microsoft\Windows\DWM` (Warna Aksen)
     - `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\CLSID` (Ikon Sistem)
   - DILARANG KERAS menulis ke `HKEY_LOCAL_MACHINE` (`HKLM`), `Winlogon`, `Policies`, atau key startup/registry lain di luar daftar di atas.

3. **Tanpa Hak Administrator (Standard User Only):**
   - Aplikasi WAJIB berjalan dengan hak akses user biasa (*asInvoker*). JANGAN PERNAH menambahkan manifest `requireAdministrator` atau memicu prompt UAC.

4. **DILARANG Menghapus atau Menimpa File Asli User:**
   - Semua file olahan (cache `.ico`, salinan wallpaper, `original_backup.json`, dan konfigurasi) WAJIB disimpan terisolasi di `%APPDATA%\Lookmi\`.
   - JANGAN PERNAH menghapus file wallpaper asli, shortcut `.lnk` asli, atau folder user.
   - JANGAN PERNAH menjalankan perintah `taskkill /f /im explorer.exe` secara otomatis; gunakan Win32 API resmi (`SystemParametersInfoW` dan `SHChangeNotify`) untuk me-refresh tampilan.

5. **Wajib Backup-Before-Write & Anti-Hilang Taskbar:**
   - Setiap fungsi yang mengubah Registry atau `.lnk` WAJIB mengecek apakah `%APPDATA%\Lookmi\original_backup.json` sudah ada. Jika belum ada, hentikan eksekusi dan buat backup terlebih dahulu.
   - Untuk Custom Taskbar (Beta), WAJIB ada cleanup handler di `RunEvent::Exit` dan `panic::set_hook` yang memanggil `ShowWindow(Shell_TrayWnd, SW_SHOW)` agar taskbar asli Windows tidak pernah hilang permanen.

6. **Wajib Mode Uji Aman untuk Icon Engine:**
   - Selama tahap pengembangan, default target folder untuk modifikasi `.lnk` WAJIB diarahkan ke folder uji terpisah (misal `C:\TestDesktop`) dan TIDAK langsung menyentuh `%USERPROFILE%\Desktop` kecuali user secara eksplisit mengaktifkan opsi Desktop asli.