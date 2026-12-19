# Spec Implementasi: Custom Stopwatch (GPUI, Windows-first)

Status: **sedang diimplementasi** — T1 (walking skeleton) selesai; fitur sisanya dikerjakan per tiket di `.scratch/custom-stopwatch/issues/`. Keputusan produk ada di issue wayfinder map [#1](https://github.com/Qidil/custom-stopwatch/issues/1) dan ADR `docs/adr/`.

## 1. Tujuan dan ruang lingkup

Membangun aplikasi desktop **Custom Stopwatch** dengan Rust + GPUI native, berjalan di Windows sebagai satu file portable `.exe`, dengan:

- stopwatch akurasi centisecond + daftar Split;
- Background gambar kustom dan Label teks kustom;
- Hidden Mode;
- on-screen Keycap yang dapat diklik + Shortcut Note;
- Settings Drawer untuk layout, warna, background, dan teks/font.

**Non-goals MVP:** Electron/webview, installer MSI/NSIS, auto-update, system tray, always-on-top, remap shortcut, blur/dim/opacity background, persistensi ukuran/posisi window, dukungan runtime macOS/Linux (hanya dokumentasi README), kode aplikasi di map perencanaan.

## 2. Stack dan batasan

- Rust stable, edition 2024; `gpui = "=0.3.0"` dan `gpui_platform = "=0.3.0"` dari crates.io. Upgrade keduanya bersamaan; cek `cargo tree -d`.
- Windows target `x86_64-pc-windows-msvc`; tanpa feature tambahan `gpui_platform` di Windows (Win32 + D3D11 + DirectWrite).
- `#![windows_subsystem = "windows"]` di crate root; tidak ada console window.
- Ikon aplikasi `.ico` di-embed (rencana `embed-resource` 3.x); waspadai potensi bentrok manifest dengan `windows-manifest` milik GPUI (uji saat implementasi).
- Crate binary; nama paket usulan `custom-stopwatch`, output `target\x86_64-pc-windows-msvc\release\custom-stopwatch.exe`.
- Font bawaan `JetBrains Mono` Regular + Bold (OFL 1.1) di-embed ke binary lewat `include_bytes!` lalu didaftarkan dengan `add_fonts`.
- Background dibaca lewat `AssetSource` dengan base `<exe_dir>\data`; Custom Font dimuat dari `data\fonts\` (`std::fs::read`) lalu didaftarkan dengan `add_fonts`.

## 3. Arsitektur minimum

Pisahkan logika murni dari GPUI agar bisa diuji tanpa UI:

- **timer logic**: state Idle/Running/Paused, perhitungan Elapsed Time dengan clock monotonic yang dapat di-inject, format `HH:MM:SS.cc`, Split List. Tanpa dependensi GPUI.
- **layout model**: posisi/ukuran 6 elemen, default layout, clamp saat resize, reset layout. Tanpa dependensi GPUI.
- **appearance/settings model**: settings JSON, default nilai visual, validasi warna hex `#RRGGBB`, pemilihan warna teks kontras, fallback font/background.
- **asset store**: resolve folder `data\`, validasi & salin Background/Custom Font, tulis `settings.json` secara atomik (hindari file setengah tertulis).
- **GPUI app/views**: window, titlebar, render overlay, key binding, drawer, input teks, image/font loading.

## 4. Perilaku Stopwatch

### 4.1 State dan kontrol

- **Idle**: Elapsed Time = 0; Split List kosong.
- **Start**: Idle/Paused → Running. Start saat Running diabaikan.
- **Pause**: Running → Paused; Elapsed Time dibekukan. Pause saat Idle/Paused diabaikan.
- **Start dari Paused**: melanjutkan tanpa kehilangan waktu sebelumnya.
- **Reset**: dari state apa pun → Idle, Elapsed Time = 0, Split List kosong. Saat Running, Reset menghentikan timer.
- **Split**: hanya saat Running; saat Idle/Paused diabaikan. Menambahkan satu Split tanpa menghentikan timer.
- Format tampilan Timer dan setiap baris Split: `HH:MM:SS.cc` (jam minimal 2 digit dan bertambah bila >99; centisecond = 2 digit). Tampilan memakai pembulatan ke bawah (truncate) dari elapsed monotonic; akurasi tidak boleh bergantung pada jumlah frame render.
- Split List: urut kronologis (`Split 1`, `Split 2`, ...); setiap baris menampilkan nomor dan **waktu kumulatif** saat Split dicatat; font global; warna mengikuti warna teks Timer.

### 4.2 Keyboard & Keycap

- Mapping tetap: `Q` = Start, `W` = Pause, `R` = Reset, `E` = Split, `T` = Hide/Unhide. Tidak ada remap.
- Shortcut (kelima tombol, termasuk `T`) aktif saat window fokus, **kecuali** saat fokus di input teks (label, hex, field teks lain): tombol tidak boleh memicu aksi atau mengubah mode saat user mengetik.
- On-screen keyboard fixed di bawah-tengah window: 5 Keycap `Q W R E T`, masing-masing 40×40 px dengan caption aksi di bawahnya (`Start`, `Pause`, `Reset`, `Split`, `Hide/Unhide`). Keycap dapat diklik dan memicu aksi yang sama.
- Di atas baris Keycap ada Shortcut Note: `Q Start · W Pause · R Reset · E Split · T Hide/Unhide`.
- Keycap Q/W/R/E mewarisi warna latar tombol pasangannya dengan teks kontras otomatis; Keycap `T` memakai surface netral `#2A3038` + teks utama.

### 4.3 Hidden Mode

- Masuk Hidden Mode lewat `T` (keyboard atau klik Keycap `T`). Keluar hanya lewat `T` keyboard saat shortcut aktif; tidak ada kontrol mouse untuk unhide (Keycap dan gear ikut tersembunyi).
- Saat masuk Hidden Mode: tombol Start/Pause/Reset/Split, on-screen keyboard termasuk Keycap, Shortcut Note, **gear settings**, dan panel Settings Drawer (yang memuat kontrol Background/Label) disembunyikan/ditutup.
- Tetap terlihat: Timer, Label (bila tidak kosong), Background, **Split List**, titlebar drag area + minimize + close.
- Saat launch aplikasi selalu unhidden. Hidden Mode tidak dipersistensi.

## 5. Layout

- Window default `1000×640` logical px; minimum `720×480`; resizable dan dapat di-maximize (double-click drag area titlebar). Ukuran/posisi window tidak dipersistensi.
- Posisi `(x,y)` dan ukuran `(w,h)` 6 elemen disimpan dalam logical px relatif client area dari pojok kiri-atas.
- Elemen yang dapat digeser/di-resize: Timer, Label, Start, Pause, Reset, Split. Minimum: Timer `120×40`, Label `60×24`, tombol `56×32`; maksimum = client area saat ini.
- Saat window di-resize: nilai tersimpan tidak diubah; tampilan di-clamp agar elemen tetap di dalam client area; saat window diperbesar kembali, elemen kembali ke nilai tersimpan.
- Keycap row dan Shortcut Note tidak dapat diatur; fixed bottom-center dengan margin bawah 16 px. Split List tidak dapat diatur; menempel di bawah tepi bawah Timer, rata tengah, lebar mengikuti Timer, tinggi maksimum `132 px` (6 baris) atau lebih kecil bila ruang tersisa ke area Keycap tidak cukup; overflow scroll di area itu; tidak mendorong elemen lain.
- Default Layout (client `1000×640`): Label `220×32` di `(390, 56)`; Timer `500×110` di `(250, 104)`; Split List di bawah Timer mulai `y=226`; baris tombol `112×44`, gap `12 px`, `y=384`, x = `258, 382, 506, 630` (total lebar `484 px`, rata tengah). Label dan Timer rata tengah horizontal.
- Layout Mode aktif saat tab `Layout` di Settings Drawer terbuka: drag elemen di canvas untuk posisi, handle pojok kanan-bawah `12×12` untuk resize, panel menampilkan nilai posisi/ukuran. Elemen terpilih: outline `2 px` accent. Tanpa Apply/Cancel; perubahan langsung autosave.
- **Reset layout**: kembalikan posisi+ukuran 6 elemen ke Default Layout; tidak mengubah label, font, warna, background, atau setting lain.
- Bila user memindahkan elemen hingga overlap, itu diizinkan; aplikasi tidak memindahkan elemen lain secara otomatis.

## 6. Tampilan default

### 6.1 Tema dan warna

- Tema gelap netral; tanpa gradient/glow dekoratif; state berubah instan (tanpa animasi dekoratif).
- Token: canvas fallback `#0F1115`; surface drawer `#161A20`; border `#2A3038`; teks utama `#F2F4F8`; muted `#9AA3AF`; accent/focus `#38BDF8`; error `#F87171`; titlebar scrim `rgba(15,17,21,0.72)`.
- Default warna elemen: label `#F2F4F8`, timer `#F2F4F8`, Start `#15803D`, Pause `#B45309`, Reset `#B91C1C`, Split `#0369A1`.
- Enam kontrol warna di tab `Warna`: label & timer = warna teks; Start/Pause/Reset/Split = warna latar tombol. Teks tombol otomatis hitam atau putih, dipilih yang kontrasnya lebih tinggi terhadap latar. Keycap Q/W/R/E mewarisi warna tombol; Split List memakai warna teks Timer.
- Input warna: minimal 8 swatch preset + input hex ketat `#RRGGBB`. Hex tidak valid → error inline dan nilai lama dipertahankan.

### 6.2 Tipografi dan bentuk

- Font global default: `JetBrains Mono` Regular + Bold. Skala: Timer `84 px` bold (`line-height 1.0`), Label `20 px` semibold, tombol `16 px` semibold, Keycap `14 px` bold, caption `12 px`, Shortcut Note `12 px`, Split List `14 px` regular (`line-height 22 px`), settings body `14 px`, heading `16 px` semibold, caption `12 px` muted, titlebar `12 px` muted.
- Titlebar tinggi `36 px`: overlay scrim; kiri judul `Stopwatch` muted; kanan ikon gear, minimize, close `36×36` dengan tooltip; close hover merah. Titlebar berfungsi sebagai drag area; gear hilang di Hidden Mode, minimize/close tetap.
- Settings Drawer lebar `320 px`, menempel kanan, border kiri; 4 tab: `Layout`, `Warna`, `Background`, `Teks`.
- Tombol radius `8 px` + border 1 px `rgba(255,255,255,0.08)`; Keycap radius `6 px` + shadow bawah `2 px`; focus ring `2 px` accent offset `2 px`.
- State: hover overlay putih `8%`; pressed overlay hitam `12%` + geser `1 px`; disabled opacity `0.35`; error border + teks `#F87171`. Target klik minimal `32×32 px`.
- Kontras default memenuhi WCAG AA: teks normal ≥ 4.5:1, elemen UI ≥ 3:1.

## 7. Settings Drawer

- **Layout**: nilai posisi/ukuran 6 elemen, drag/resize di canvas (Layout Mode), tombol Reset layout.
- **Warna**: 6 baris kontrol (label, timer, Start, Pause, Reset, Split) berisi swatch + hex; error inline.
- **Background**: tombol import (native dialog `prompt_for_paths`), preview, tombol Remove, pesan error. Format PNG/JPG/JPEG; file disalin ke `data\backgrounds\`; mode fit `cover`; tanpa blur/dim/opacity; Remove mengembalikan canvas fallback. Saat load gagal, tetap canvas fallback + error.
- **Teks**: input Label satu baris (default `Stopwatch`; kosong = label disembunyikan), tombol import font (TTF/OTF), daftar pilih font global (default `JetBrains Mono` + font impor). Font disalin ke `data\fonts\`; font tidak valid/hilang → error inline, fallback `JetBrains Mono`; impor gagal tidak mengganti font aktif.
- Saat Hidden Mode aktif, drawer tertutup; membuka Settings Drawer hanya mungkin setelah unhide.

## 8. Persistence dan siklus hidup

- Folder data: `<dir exe>\data`, berisi `settings.json`, `backgrounds\`, `fonts\`. Folder `data\` dan subfoldernya dibuat otomatis saat startup atau saat pertama dibutuhkan; jika gagal (mis. folder exe read-only), tampilkan error yang jelas tanpa crash. Resolve lewat `current_exe()` + `parent()`; error path ditampilkan ke user, bukan panic.
- `settings.json` menyimpan minimal: versi skema, teks label, path background relatif (atau null), path font relatif (atau null), 6 warna, posisi+ukuran 6 elemen. Semua perubahan UI autosave (tanpa tombol Save).
- Saat launch: Elapsed Time = 0, Split List kosong, state Idle, Hidden Mode tidak aktif, tab Settings Drawer mulai di `Layout`. Setting/layout/label/background/font tersimpan tetap dimuat.
- `settings.json` tidak ada/korup/field tidak valid → fallback ke nilai default tanpa crash; posisi/ukuran yang keluar batas di-clamp saat render.
- Background atau font yang dirujuk hilang/tidak valid saat startup → fallback (canvas / JetBrains Mono) + error inline di tab terkait.
- Tulis settings secara atomik (temp lalu rename) agar tidak korup saat proses berhenti.

## 9. Build dan distribusi

- Windows release: `cargo build --release --target x86_64-pc-windows-msvc`; output satu file portable `.exe` tanpa console + ikon, aset runtime dari `data\`.
- Rekomendasi CRT statis `-C target-feature=+crt-static` agar tidak bergantung VC++ runtime; belum diuji, catat sebagai risiko implementasi. Tanpa itu, VC++ Redistributable jadi prasyarat.
- `cargo build --release` hanya dijalankan saat semua tiket selesai atau user konfirmasi.
- README memuat prasyarat Windows, build portable, dan catatan cross-platform (macOS Xcode/Metal + feature `font-kit`; Linux Wayland/X11 + paket sistem; `cargo-packager` sebagai opsi installer masa depan). Runtime hanya diverifikasi di Windows.

## 10. Testing, verifikasi, gate

- Unit test Rust: state timer, format `HH:MM:SS.cc`, Split, clock palsu, clamp layout, Default Layout/Reset layout, validasi hex, pemilihan kontras, round-trip settings, fallback aset korup/hilang.
- UI test otomatis dengan feature `test-support`: `#[gpui::test]`, `TestAppContext`/`VisualTestContext`, `simulate_click`, `simulate_keystrokes`, `simulate_input` untuk hit-testing, aksi, shortcut, focus, dan state. Catatan: simulasi tidak menguji native input/screen reader.
- Verifikasi visual: MCP Playwright tidak berlaku untuk GPUI native. Jalankan `.exe`, screenshot window via PowerShell + inspeksi gambar, manual interaction. Bukti minimal 4 state (default unhidden, drawer Layout, background+label+font kustom, Hidden Mode) di `1000×640` dan `720×480`; cek clipping, overlap, kontras, focus ring, keycap/note. Evidence di `C:\Users\ASUS\AppData\Local\Temp\opencode\evidence\<ticket>\`; sign-off akhir oleh user.
- Smoke test manual: timer 10 detik vs stopwatch dinding; restart → setting/layout/font/background tetap, timer nol, split kosong, unhidden; config korup → default tanpa crash; font/background hilang → fallback + error inline.
- Gate tiap tiket implementasi: `cargo fmt --check` + `cargo clippy --all-targets -- -D warnings` + `cargo test` + `impeccable` + `antislop` + `code-review`. Release build ditunda. Semua temuan dilaporkan; fix menunggu konfirmasi user. Tiket perencanaan/riset tidak kena gate.
- Verifikasi runtime hanya Windows; macOS/Linux hanya review README.

## 11. Risiko yang wajib diuji saat implementasi

1. VC++ runtime: `+crt-static` vs prasyarat redistributable.
2. Bentrok manifest GPUI (`windows-manifest`) dengan resource/ikon aplikasi.
3. Feature `image` pada `gpui` 0.3.0 — default crates.io belum memuatnya; verifikasi kebutuhan memuat PNG/JPG.
4. `current_exe()` bisa mengembalikan prefix `\\?\`; normalisasi path bila perlu.
5. Folder `data\` read-only: perilaku error/fallback belum diputuskan; MVP minimal tampilkan error.
6. Nama tag aset shader D3D11 hanya teramati dari satu rilis.
7. Tidak ada toolchain Rust di mesin riset saat spec ditulis; semua perintah build belum dijalankan.

## 12. Definition of done

- Semua acceptance criteria di atas terpenuhi dan didemonstrasikan lewat unit/UI test + screenshot state + smoke test.
- `.exe` portable Windows tanpa console + ikon dapat dijalankan walau `data\` belum ada (folder data dibuat otomatis; jika gagal, error jelas).
- `GLOSSARY.md` dan ADR sinkron dengan implementasi.
- Gate tiap tiket dan sign-off visual user selesai.
