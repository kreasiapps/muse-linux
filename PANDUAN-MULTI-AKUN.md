# Muse Linux v0.2.0 — Multi Akun

Wrapper Tauri untuk muse.ai, sekarang bisa beberapa akun Muse dalam satu
aplikasi. Setiap akun punya folder data WebView sendiri, jadi cookie, sesi
login, dan localStorage-nya terpisah total — seperti profil di Chrome.
Login sekali per akun, sesudah itu pindah akun tanpa logout-login ulang.

## Build & pasang di Linux Mint

Sama seperti v0.1.x yang sudah terbukti jalan di mesinmu:

```bash
cd muse-linux
npm install
npm run build
sudo apt install ./src-tauri/target/release/bundle/deb/*.deb
```

(Tutup dulu Muse Linux versi lama yang masih jalan di tray sebelum
memasang yang baru, supaya tidak bentrok single-instance.)

## Sesi lama tidak hilang

Akun pertama ("Akun 1") memakai folder data yang sama persis dengan versi
0.1.x (`~/.local/share/id.stb.muse-linux`), jadi akun yang sudah login
tetap login. Kalau ternyata diminta login lagi sekali, itu berarti
WebKitGTK menyimpan sesinya di subfolder yang sedikit berbeda — login
sekali saja, sesudah itu tersimpan seperti biasa. Akun berikutnya tinggal
di `~/.local/share/id.stb.muse-linux/profiles/<id>`, dan daftar akunnya di
`~/.config/id.stb.muse-linux/accounts.json`.

## Cara pakai

- **Pindah akun:** klik kanan ikon tray → pilih nama akun (centang = yang
  aktif). Judul jendela menunjukkan akun aktif, mis. "Muse — Kreasi".
- **Tambah akun:** menu tray → **Tambah Akun**. Jendela akun baru langsung
  terbuka, tinggal login dengan akun Muse kedua.
- **Ganti nama / hapus:** menu tray → **Kelola Akun…**. Ganti nama bebas,
  mis. "Pribadi" dan "Kreasi". Hapus akun meminta konfirmasi dan ikut
  menghapus sesi login akun itu; akun terakhir tidak bisa dihapus.
- **Pintasan keyboard:** **Ctrl+Alt+1** akun pertama, **Ctrl+Alt+2** akun
  kedua, dst. (sengaja pakai Alt supaya tidak menabrak Ctrl+1..9 milik
  halaman muse.ai). Ctrl+Shift+M tetap tampil/sembunyi. Pintasan global
  ini bekerja di sesi X11; di Wayland buat pintasan kustom desktop yang
  menjalankan `muse-linux --account 2` (dan `--toggle` untuk
  tampil/sembunyi).
- Akun aktif terakhir diingat: aplikasi dibuka lagi langsung ke akun itu.
- Tutup jendela = sembunyi ke tray, bukan logout. Keluar sungguhan lewat
  menu tray → **Keluar**.

## Uji penentu

1. Buka aplikasi: akun lama harus tetap login sebagai "Akun 1".
2. Tray → Tambah Akun, login akun kedua.
3. Pindah-pindah lewat tray dan Ctrl+Alt+1 / Ctrl+Alt+2: tiap akun tetap
   login dengan identitasnya masing-masing.
4. Keluar dari tray, buka lagi: langsung masuk akun terakhir yang aktif,
   kedua sesi tetap ada.
5. Kelola Akun… → ganti nama kedua akun; nama di menu tray dan judul
   jendela ikut berubah.

Catatan: pemisahan ini di sisi aplikasi saja. Aturan akun Muse sendiri
tetap berlaku di server.
