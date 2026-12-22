# Muse Linux (wrapper Tauri)

Wrapper desktop Linux ringan untuk [Muse](https://muse.ai), dibuat dengan
[Tauri 2](https://tauri.app). Jendela native, tray icon, dan pintasan global —
tanpa Electron yang berat.

> Proyek komunitas untuk pemakaian pribadi. Bukan aplikasi resmi Meta.
> Login dan semua fitur berjalan lewat muse.ai di dalam WebView.

## Fitur

- **Multi akun (v0.2.0):** beberapa akun Muse dalam satu aplikasi, tiap akun
  folder data WebView sendiri (cookie/sesi/localStorage terpisah total,
  seperti profil Chrome). Login sekali per akun, pindah tanpa logout-login.
  Menu tray berisi daftar akun (centang = aktif), **Tambah Akun**, dan
  **Kelola Akun…** (ganti nama mis. "Pribadi"/"Kreasi", hapus akun beserta
  sesinya). Pintasan **Ctrl+Alt+1..9** pindah akun; di Wayland pakai
  `muse-linux --account 2` lewat pintasan kustom desktop. Akun aktif
  terakhir diingat, dan akun pertama memakai folder data versi lama
  sehingga sesi yang sudah login tetap terbawa
- Jendela native membuka muse.ai, sesi login tersimpan
- Tray icon: klik untuk tampil/sembunyi, menu Keluar
- Tutup jendela = sembunyi ke tray (tidak keluar)
- Pintasan global **Ctrl+Shift+M** untuk tampil/sembunyi dari mana saja (X11;
  untuk Wayland lihat catatan di bawah)
- Single-instance: menjalankan aplikasi lagi tidak membuka jendela kedua,
  melainkan menampilkan jendela yang sudah ada
- Paket `.deb` dan AppImage
- Ikon aplikasi avatar Muse batik

## Cara 1 — Build di cloud (tanpa install Rust)

Repo ini menyertakan workflow GitHub Actions di `.github/workflows/build.yml`:

1. Push isi folder ini ke repo GitHub (mis. `kreasiapps/muse-linux`).
2. Workflow jalan otomatis tiap push ke `main`, atau manual lewat tab
   **Actions → Build Muse Linux → Run workflow**.
3. Setelah selesai, unduh artifact **`muse-linux`** dari halaman run-nya —
   isinya `.deb` dan `.AppImage` siap pakai.

## Cara 2 — Build lokal di Linux (Debian/Ubuntu)

```bash
# Dependensi sistem
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev

# Rust (kalau belum ada)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# Build
npm install
npm run build
# Hasil: src-tauri/target/release/bundle/deb/*.deb
#        src-tauri/target/release/bundle/appimage/*.AppImage
```

Mode pengembangan: `npm run dev`.

## Catatan

- **Wayland:** compositor tidak mengizinkan aplikasi merebut pintasan global,
  jadi Ctrl+Shift+M hanya bekerja di sesi X11. Di Wayland, buat pintasan
  kustom di pengaturan desktop (GNOME: Settings → Keyboard → Custom Shortcuts;
  KDE: Settings → Shortcuts → Custom Shortcuts) yang menjalankan:

  ```bash
  muse-linux --toggle
  ```

  (atau path AppImage-nya, mis. `~/Apps/Muse_0.2.0_amd64.AppImage --toggle`).
  Berkat single-instance, perintah itu men-toggle jendela yang sudah berjalan.
- **Tray di GNOME:** GNOME polos tidak menampilkan tray icon; perlu ekstensi
  AppIndicator/KStatusNotifierItem. Tanpa tray, aplikasi tetap bisa
  ditampilkan lagi dengan menjalankan ulang `muse-linux` atau pintasan di atas.
- Notifikasi push dan integrasi OS dalam terbatas pada kemampuan web.
- Konten muse.ai di WebView sengaja tidak diberi akses API native Tauri
  (capability tanpa daftar remote URL).
- Kalau muse.ai berubah, wrapper ini tetap jalan selama URL-nya sama.
