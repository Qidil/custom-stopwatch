# Custom Stopwatch

Aplikasi desktop stopwatch native berbasis Rust + [GPUI](https://github.com/zed-industries/gpui) (tanpa Electron/webview), Windows-first, didistribusikan sebagai satu file portable `.exe`.

Fitur MVP yang sudah diimplementasikan: stopwatch centisecond (`HH:MM:SS.cc`), Split List, tombol Start/Pause/Reset/Split, shortcut `Q/W/R/E/T`, titlebar kustom, Portable Data Folder, Label, Custom Font global, Background kustom, warna per elemen, Layout Mode, Keycap, Shortcut Note, Hidden Mode, dan Settings Drawer empat tab.

Implementasi sudah melewati `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, dan seluruh `cargo test`. Verifikasi runtime dan release tetap dilakukan hanya ketika diminta.

> **Status:** seluruh scope MVP diimplementasikan langsung di repo utama. Belum ada commit, push, atau merge; urutan keputusan ada di wayfinder map [#1](https://github.com/Qidil/custom-stopwatch/issues/1).

## Dokumen

- [docs/spec.md](docs/spec.md) — spec implementasi + acceptance criteria
- [GLOSSARY.md](GLOSSARY.md) — istilah domain
- [docs/adr/0001-gpui-native-windows-portable.md](docs/adr/0001-gpui-native-windows-portable.md) — stack + distribusi
- [docs/adr/0002-portable-data-folder.md](docs/adr/0002-portable-data-folder.md) — data di `data\` sebelah `.exe`
- [docs/agents/](docs/agents/) — aturan issue tracker, label triase, domain docs

## Prasyarat build (Windows)

1. Rust stable target `x86_64-pc-windows-msvc` (rustup, tanpa MSRV; GPUI mengikuti Rust stable terbaru).
2. Visual Studio Build Tools dengan workload **Desktop development with C++** + Windows 10/11 SDK. Contoh non-interaktif:
   ```powershell
   .\vs_BuildTools.exe --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended
   ```
3. Jalankan dari **Developer PowerShell**; verifikasi:
   ```powershell
   rustc -vV
   where.exe link.exe
   where.exe fxc.exe
   ```

Catatan: GPUI 0.3.0 di Windows memakai Win32 + D3D11 + DirectWrite; `fxc.exe` dari Windows SDK dipakai saat build shader release. Jangan mencampur versi `gpui` dan `gpui_platform` (`=0.3.0`).

## Build portable `.exe` (Windows)

### Development

```powershell
cargo run
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

`cargo test` menjalankan unit test + UI test `#[gpui::test]` (fitur `test-support`), bukan membuka aplikasi untuk dipakai. Untuk mencoba aplikasi manual: `cargo run`.

### Release portable

```powershell
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo build --release --target x86_64-pc-windows-msvc
```

Output: `target\x86_64-pc-windows-msvc\release\custom-stopwatch.exe` — satu file tanpa console window + ikon.

- `+crt-static` disarankan agar tidak bergantung pada VC++ Redistributable; **belum diuji di mesin ini** (Rust/MSVC belum terpasang saat spec ditulis). Tanpa flag itu, user wajib punya VC++ Redistributable.
- Folder `data\` beserta `backgrounds\` dan `fonts\` dibuat otomatis di sebelah `.exe` bila belum ada. Folder exe harus writable; jika tidak, error ditampilkan tanpa crash. `data\settings.json` ditulis otomatis saat pengaturan berubah.

## Catatan cross-platform (belum diuji)

Runtime MVP hanya Windows. Langkah berikut untuk pengembangan lanjutan; jangan dianggap sudah terverifikasi.

### macOS

- Prasyarat: Xcode penuh, Metal toolchain. Pastikan `xcrun --sdk macosx metal --version` dan `xcrun --sdk macosx --find metallib` berhasil.
- `gpui_platform` butuh feature `font-kit` untuk teks.
- Bundle `.app`/`.dmg` dapat memakai `cargo-packager` 0.11.x (butuh host macOS; DMG mengunduh `create-dmg` saat packaging).

### Linux / FreeBSD

- Aktifkan feature `gpui_platform/wayland` dan/atau `x11`; backend dipilih dari `WAYLAND_DISPLAY`/`DISPLAY`. Tanpa backend aplikasi jalan headless.
- Pasang paket sistem sesuai dokumentasi platform GPUI (toolchain C/C++, Wayland/X11 dev libs, fontconfig, dll.).
- Paket `.deb`/`.AppImage`/Pacman bisa dibuat dengan `cargo-packager` di host Linux.

### Web

GPUI bisa dikompilasi ke WebAssembly (butuh Trunk + WebGPU/WebGL2; multi-thread butuh Rust nightly), tetapi **di luar scope** proyek ini.

### Installer (opsional, masa depan)

`cargo-packager` mendukung NSIS `.exe` + WiX `.msi` (Windows), `.app`/`.dmg` (macOS), `.deb`/`.AppImage`/Pacman (Linux). Installer MSI/NSIS dan auto-update secara eksplisit di luar scope MVP.

## Lisensi dan aset

- Font bawaan: JetBrains Mono Regular + Bold (SIL Open Font License 1.1) — bundled ke binary; file lisensi disertakan saat implementasi.
- Ikon aplikasi: aset `.ico` bundled buatan proyek.
