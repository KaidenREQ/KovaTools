# Point diskusi — KovaTools

## Status
Dipindah ke Rust (Tauri v2). Belum pernah dikompilasi: compile pertama di GitHub Actions, kalau gagal tempel lognya ke chat.

## Keputusan
- Nama KovaTools, logo karakter pixel teal, referensi bentuk Hydra Launcher
- Bukan rebuild LuaTools: bagian unlocker, crack, bypass DRM tidak dibuat
- Torrent: mesin umum (librqbit), tanpa sumber game bajakan bawaan
- Aplikasi luar yang tak terdeteksi: file, tarik-lepas, pindai folder
- Font: Play (utama), Exo 2 (bagian game), Bebas Neue (tombol)
- Palet: #091012, teal #3fe0c8, kuning #f4c63d. Gaya /anti-ui-slop
- Build hanya lewat GitHub Actions (disk D: penuh di PC pengguna)

## Struktur
src/ (frontend: index.html, styles.css, app.js, bridge.js, i18n.js, catalog.js), src-tauri/src/{main,store,scanners,steam,torrent}.rs, .github/workflows/build.yml

## Dihapus dari versi Electron
Batas kecepatan torrent, jumlah peer. Belum ada: GOG, wishlist, update otomatis
