# Lookmi v1.0 — Windows Desktop Customizer Blueprint

**Lookmi** ("Look at me") adalah aplikasi kustomisasi tampilan desktop Windows yang ringan, aman, dan ekspresif. Dibangun menggunakan **Tauri v2 (React + TypeScript + Rust)** dan didistribusikan melalui **GitHub Releases** (`.exe` / `.msi`).

---

## 1. Filosofi Produk & UX
- **Safe Customization:** Tidak melakukan *deep patching* file sistem Windows (`uxtheme.dll`). Semua perubahan menggunakan Windows Registry, Win32 API resmi, dan overlay ringan.
- **Modular 1-Click Apply:** Setiap tema dapat diterapkan secara penuh atau sebagian (user bebas memilih apakah ingin mengubah Wallpaper, Icon Pack, Warna Aksen, atau Kursor).
- **Dynamic UI:** Tampilan jendela aplikasi Lookmi (Full Settings, Peeking Sidebar, dan Custom Taskbar) ikut berubah gaya mengikuti tema yang sedang aktif.

---

## 2. Daftar Fitur Inti (MVP v1.0)

### A. 4 Tema Bawaan (Style Engine)
Setiap tema memiliki varian **Light/Dark**, pilihan **Warna Aksen** (preset, *color picker*, atau *auto-pick* dari wallpaper), dan opsi **Wallpaper** (bawaan tema, pertahankan wallpaper sekarang, atau *upload* sendiri):
1. **Liquid Glass:** Efek kaca transparan (*frosted glassmorphism*), *border* berkilau, dan bias warna adaptif mengikuti wallpaper.
2. **Hand-drawn:** Tekstur kertas buku sketsa, garis tinta sedikit bergelombang, font tulisan tangan, dan aksen warna stabilo.
3. **Pixel Art:** Nuansa retro 16-bit / Cozy RPG dengan *border* kotak tajam, warna cerah, dan estetika *inventory slot*.
4. **Pop Manga:** Wallpaper tetap berwarna, namun UI dan bingkai ikon menggunakan gaya panel komik hitam-putih (*halftone* & *speed lines*) dengan *hard-shadow* miring berwarna aksen pilihan user.

### B. Peeking Sidebar (Akses Cepat Khas Lookmi)
- Posisi dapat diatur di pinggir **Kanan, Kiri, atau Atas** layar.
- **Idle:** Hanya garis tipis/ujung ikon yang menyatu di tepi layar (otomatis bersembunyi saat ada aplikasi/game *fullscreen*).
- **Hover:** Tab bergeser keluar menampilkan **ikon mata melirik** (wujud mata mengikuti tema aktif).
- **Click (Quick Menu):** Menampilkan:
  1. Daftar tema yang sudah disimpan (*Saved Themes*).
  2. Tombol darurat **Reset to Default (1-Click Restore)**.
  3. Tombol **Full Settings** untuk membuka jendela aplikasi utama.

### C. Icon Customizer (Hybrid 3-Lapis)
1. **Curated Pack:** Ikon khusus buatan Lookmi untuk ikon sistem (*This PC, Recycle Bin, Folder, Network*) dan aplikasi populer.
2. **Auto-Frame & Filter Engine:** Mengekstrak ikon asli dari file `.lnk` di Desktop, memprosesnya otomatis (memberi bingkai kaca, *sticky note*, filter 16-bit, atau panel manga), lalu menyimpannya sebagai `.ico` baru.
3. **Manual Override:** User dapat mengganti ikon shortcut tertentu dengan gambar `.png`/`.jpg`/`.ico` sendiri (otomatis dikonversi ke `.ico`).

### D. Custom Taskbar (Mode Beta / Opsional On-Off)
- Status bawaan: **OFF** (diberi label **Beta**).
- Jika aktif, menyembunyikan taskbar asli Windows (`Shell_TrayWnd`) dan menampilkan jendela bar buatan Lookmi yang 100% mengikuti desain 4 tema (Start, Search, Pinned/Running Apps, Jam, Baterai, Wi-Fi, Volume).
- **Wajib Cleanup Handler:** Jika aplikasi ditutup atau *crash*, `Shell_TrayWnd` wajib otomatis dimunculkan kembali (`SW_SHOW`).

### E. Safety System & Shareable Profile (`.lookmi`)
- **First-Run Snapshot:** Saat pertama kali dijalankan, Lookmi menyimpan kondisi asli Windows ke `%APPDATA%/Lookmi/original_backup.json`.
- **1-Click Restore:** Mengembalikan seluruh pengaturan (wallpaper, Registry warna/mode, kursor, dan `IconLocation` shortcut desktop) ke kondisi awal.
- **Export/Import `.lookmi`:** File `.zip` berekstensi `.lookmi` berisi `config.json` dan aset kustom agar user dapat membagikan *setup* desktop mereka.

---

## 3. Arsitektur Teknis (Tauri v2)

### Tech Stack
- **Frontend:** React, TypeScript, Vite, Tailwind CSS, Zustand.
- **Backend (Rust Crates):** `windows` (Win32 API), `winreg`, `image`, `ico`, `zip`, `serde`, `serde_json`, `tauri-plugin-autostart`.

### Multi-Window Architecture
| Window Label | Properti | Siklus Hidup |
| :--- | :--- | :--- |
| `sidebar` | `transparent`, `decorations: false`, `alwaysOnTop`, `skipTaskbar` | Selalu aktif di *background* |
| `settings` | Jendela standar (UI dinamis sesuai tema) | Dibuat saat klik *Full Settings*, dihancurkan saat ditutup |
| `taskbar` | `transparent`, `decorations: false`, `alwaysOnTop`, `skipTaskbar` | Hanya aktif jika toggle Beta = ON |

### Struktur Folder
```text
lookmi/
├── src/
│   ├── windows/
│   │   ├── sidebar/        # Peeking Eye + Quick Menu
│   │   ├── settings/       # Full Settings Dashboard
│   │   └── taskbar/        # Custom Taskbar (Beta)
│   ├── themes/             # CSS Tokens & 4 Theme Styles
│   ├── store/              # Zustand + Tauri Event Listeners
│   └── lib/tauri.ts        # Wrapper invoke()
├── src-tauri/
│   ├── src/
│   │   ├── main.rs         # Setup, Multi-Window, Panic/Exit Cleanup Hook
│   │   ├── commands/
│   │   │   ├── backup.rs   # First-run snapshot & 1-Click Restore
│   │   │   ├── theme.rs    # Wallpaper, Light/Dark, Accent Color, Cursor
│   │   │   ├── icons.rs    # Scan .lnk, Auto-Frame Engine, SHChangeNotify
│   │   │   ├── profile.rs  # Export/Import .lookmi (ZIP)
│   │   │   └── taskbar.rs  # Toggle Shell_TrayWnd & System Info
│   │   └── windows_api/    # Helper Win32 API & Registry
│   ├── assets/             # Curated Icons, Frame Templates, Cursors, Wallpapers
│   └── tauri.conf.json
```

---

## 4. Roadmap Pengembangan (Build & Test Bertahap)
- **Fase 1 (Fondasi & Safety):** Inisialisasi Tauri v2, `backup.rs` (snapshot + restore), dan `theme.rs` (ganti wallpaper, Light/Dark mode, warna aksen). **Tes:** Pastikan perubahan berhasil dan 1-Click Restore mengembalikan Windows ke semula.
- **Fase 2 (UI Khas Lookmi):** Bangun jendela `sidebar` (ikon mata melirik + Quick Menu) dan jendela `settings` dengan 4 tema dinamis. **Tes:** Pastikan transisi *hover/click*, posisi kanan/kiri/atas, dan sinkronisasi tema antar jendela mulus.
- **Fase 3 (Icon Engine & `.lookmi`):** Implementasi `icons.rs` (Auto-Frame Engine + `SHChangeNotify`), kursor, dan `profile.rs` (Export/Import `.lookmi`). **Tes:** Pastikan ikon desktop berubah seragam dan bisa di-reset tanpa ikon rusak.
- **Fase 4 (Custom Taskbar Beta & Rilis):** Implementasi `taskbar.rs` + *panic cleanup hook*, lalu konfigurasi GitHub Actions untuk *auto-build* `.exe` / `.msi`.