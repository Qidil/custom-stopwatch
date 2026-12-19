# Portable data folder beside the executable

Aplikasi harus bisa dipindah bersama datanya tanpa installer. Kami memutuskan seluruh data runtime (`settings.json`, salinan Background, dan salinan Custom Font) disimpan di folder `data\` di sebelah `.exe`, bukan di `%APPDATA%`.

## Considered Options

- **`%APPDATA%`**: lebih tahan jika `.exe` ditaruh di folder read-only, tetapi tidak portable saat folder aplikasi dipindah dan datanya terpisah dari `.exe`.
- **Installer + data OS**: ditunda karena installer di luar scope MVP.

## Consequences

- Lokasi data diturunkan dari `std::env::current_exe()` lalu `parent()/data`; kegagalan path harus ditampilkan, bukan di-`unwrap`.
- Jika folder `.exe` read-only, aplikasi tidak dapat menyimpan data; fallback lokasi tulis belum diputuskan dan harus diuji saat implementasi.
- Menghapus folder `data\` mengembalikan aplikasi ke pengaturan default.

Lihat `docs/spec.md` bagian Persistence dan riset [issue #2](https://github.com/Qidil/custom-stopwatch/issues/2).
