# GPUI native Rust, Windows-first portable `.exe`

Custom Stopwatch membutuhkan aplikasi desktop Rust dengan UI native, tanpa Electron/webview, dan distribusi berupa satu file `.exe` portable. Kami memilih **Rust + GPUI 0.3.0 (`gpui` dan `gpui_platform` di-pin `=0.3.0`)** untuk seluruh UI, **Windows** sebagai platform runtime pertama, dan **portable `.exe`** tanpa installer sebagai bentuk distribusi.

## Considered Options

- **Tauri v2 + React/TypeScript + shadcn/ui**: UI lebih cepat dibangun, tetapi menambah frontend web, toolchain Node, dan webview OS. Ditolak karena UI harus native Rust/GPUI dan requirement tidak menginginkan webview.
- **Electron**: ditolak eksplisit oleh user.
- **Installer MSI/NSIS atau auto-update**: ditunda; MVP hanya portable `.exe`.

## Consequences

- GPUI masih pre-1.0; versi di-pin dan `gpui`/`gpui_platform` harus di-upgrade bersamaan.
- Build Windows membutuhkan Rust stable target `x86_64-pc-windows-msvc`, MSVC Build Tools (Desktop development with C++), Windows SDK, dan `fxc.exe`.
- Playwright MCP tidak dapat menguji aplikasi GPUI native; verifikasi UI memakai testing API GPUI (`test-support`) dan screenshot PowerShell.
- macOS/Linux hanya didokumentasikan di README, tidak diuji di effort ini.
- Packaging installer (`cargo-packager`, NSIS/MSI) di luar scope MVP.

Lihat `docs/spec.md` dan riset [issue #2](https://github.com/Qidil/custom-stopwatch/issues/2).
