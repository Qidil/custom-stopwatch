# Custom Stopwatch

Aplikasi desktop stopwatch native untuk mengukur **Elapsed Time** dengan **Background** kustom, **Label** kustom, **Hidden Mode**, on-screen **Keycap**, dan pengaturan **Layout** serta tampilan.

## Language

**Stopwatch**:
Aplikasi desktop yang mengukur dan menampilkan **Elapsed Time**.
_Avoid_: Timer app, stop watch

**Elapsed Time**:
Total waktu yang terakumulasi sejak **Start** pertama, dikurangi seluruh interval saat **Paused**.
_Avoid_: Duration, duration time

**Idle**:
Keadaan **Stopwatch** saat **Elapsed Time** bernilai nol dan tidak berjalan.
_Avoid_: Stopped, ready

**Running**:
Keadaan **Stopwatch** saat **Elapsed Time** terus bertambah.
_Avoid_: Active, playing

**Paused**:
Keadaan **Stopwatch** saat **Elapsed Time** dibekukan dan dapat dilanjutkan tanpa kehilangan waktu sebelumnya.
_Avoid_: Stopped, hold

**Timer**:
Elemen tampilan yang menunjukkan **Elapsed Time** dalam format `HH:MM:SS.cc`.
_Avoid_: Clock, display

**Start**:
Aksi untuk masuk ke **Running** atau melanjutkan dari **Paused**.
_Avoid_: Play, begin

**Pause**:
Aksi untuk masuk ke **Paused** dari **Running**.
_Avoid_: Stop, freeze

**Reset**:
Aksi untuk kembali ke **Idle**, menghapus **Elapsed Time**, dan menghapus seluruh **Split**.
_Avoid_: Clear, restart

**Split**:
Catatan waktu kumulatif **Elapsed Time** pada saat aksi Split dilakukan, disimpan sebagai satu baris di **Split List**.
_Avoid_: Lap, lap time, timestamp

**Split List**:
Daftar **Split** yang urut secara kronologis dan dapat di-scroll.
_Avoid_: Laps, history, lap list

**Label**:
Teks satu baris kustom yang dapat ditampilkan di canvas; kosong berarti label disembunyikan.
_Avoid_: Title, caption

**Background**:
Gambar lokal yang menggantikan warna canvas utama; tidak ada Background berarti canvas memakai warna fallback.
_Avoid_: Wallpaper, theme image

**Custom Font**:
Font TTF/OTF yang diimpor pengguna dan berlaku global untuk semua teks aplikasi.
_Avoid_: Font family, imported typeface

**Shortcut Note**:
Baris petunjuk pemetaan tombol keyboard yang tampil saat tidak dalam **Hidden Mode**.
_Avoid_: Hint, legend

**Keycap**:
Tombol virtual pada on-screen keyboard yang dapat diklik dan mewakili satu aksi keyboard.
_Avoid_: Virtual key, key button

**Hidden Mode**:
Keadaan tampilan yang menyembunyikan tombol aksi, on-screen keyboard, Shortcut Note, dan gear settings serta menutup **Settings Drawer**, sementara **Timer**, **Label**, **Background**, dan **Split List** tetap terlihat; hanya dapat keluar lewat tombol keyboard `T`.
_Avoid_: Hide setting, kiosk mode, stealth mode

**Layout Mode**:
Keadaan saat tab `Layout` di **Settings Drawer** terbuka sehingga elemen yang dapat diatur bisa digeser dan di-resize.
_Avoid_: Edit mode, arrange mode

**Default Layout**:
Posisi dan ukuran awal untuk **Timer**, **Label**, dan empat tombol aksi.
_Avoid_: Reset state, default positions

**Settings Drawer**:
Panel samping kanan berisi tab `Layout`, `Warna`, `Background`, dan `Teks`.
_Avoid_: Settings page, preferences panel

**Portable Data Folder**:
Folder `data\` di sebelah executable yang menyimpan `settings.json`, salinan Background, dan salinan Custom Font.
_Avoid_: AppData folder, config directory
