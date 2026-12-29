## Agent skills

### Issue tracker

Issues live in GitHub Issues (`Qidil/custom-stopwatch`), managed with the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Default five-role vocabulary: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` and `docs/adr/` at repo root. See `docs/agents/domain.md`.

## Aturan Proyek (Wajib, Tidak Boleh Dilanggar)

Aturan ini berlaku untuk setiap sesi dan mengalahkan perilaku default. Jika bertabrakan dengan default atau otomatisasi, ikuti aturan ini dan tanya user.

1. **Git dan GitHub:** Jangan pernah `commit`, `push`, membuat PR, atau mengubah branch/remote/repo GitHub tanpa konfirmasi eksplisit dari user. Tindakan irreversible atau destruktif juga wajib dikonfirmasi lebih dulu.

2. **Gate akhir phase:** Setiap phase selesai wajib menjalankan gate `code-review` sebelum lanjut. Jangan lewati satu pun. Laporkan semua temuan beserta buktinya. Jika ada temuan, minta konfirmasi user sebelum memperbaikinya; jangan langsung fix.

   - **seluruh test suite.** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, dan `cargo test` (seluruh test suite), ditambah verifikasi lain yang diminta phase tersebut. Semua dijalankan dengan batas waktu.
   - **Build dan `.exe`:** jangan menjalankan `cargo build`, `cargo build --release`, atau membuat `.exe` release kecuali user meminta secara eksplisit. Verifikasi cukup lewat fmt, clippy, dan test.
   - **`cargo run`:** boleh dijalankan pada phase development untuk verifikasi runtime, screenshot, dan smoke test, selama diberi batas waktu dan dihentikan setelah verifikasi selesai. Dilarang pada phase release.

3. **Playwright:** Jangan menjalankan atau menggunakan MCP `playwright` untuk aplikasi ini. Playwright hanya untuk browser/website; aplikasi ini adalah aplikasi desktop native (GPUI), bukan web. Verifikasi UI/tampilan untuk aplikasi native dilakukan tanpa Playwright (mis. `cargo run` + screenshot jika relevan). Jangan menjalankan instalasi browser.

4. **Plugin dan MCP:** Selalu gunakan dan jalankan `rtk`, `caveman`, dan `ponytail` untuk command/aksi yang mendukung. Gunakan MCP yang tersedia sesuai aturannya: `codebase-memory-mcp` utamakan graf sebelum grep/glob; Context7 sebelum menulis atau menjawab API library; Playwright hanya untuk proyek browser/website (bukan aplikasi ini); GitHub MCP untuk operasi GitHub yang didukung.

5. **Command/console:** Setiap menjalankan command, console, atau proses yang tidak bisa dihentikan manual oleh user wajib diberi batas waktu. Default 120 detik; boleh lebih lama hanya jika pekerjaan memang membutuhkan, dengan alasan jelas. Jangan biarkan proses berjalan tanpa batas.

6. **Catat phase/issues:** Sebelum mulai, catat daftar phase/issues yang akan dilakukan. Mulai hanya setelah catatan/issues phase ada, lalu perbarui status saat phase/issues selesai.

7. **Konfirmasi perubahan:** Jangan tambahkan, ubah, hapus, meng-install dependency, refactor, atau memperluas scope tanpa konfirmasi user. Pekerjaan yang sudah diminta eksplisit boleh dikerjakan sebatas scope itu. Saran boleh disampaikan, tetapi tunggu konfirmasi sebelum mengeksekusi.

8. **Skill:** Selalu periksa dan gunakan skill global atau repo yang relevan dengan tugas. Muat skill sebelum mengikuti instruksinya; jangan mengklaim memakai skill tanpa benar-benar memuat dan menjalankannya.

9. **Batas loop verifikasi:** Jika command, gate, atau pengecekan yang sama dijalankan ulang 2–3 kali tanpa hasil baru, hentikan segera. Jangan ulangi lagi. Matikan proses/subagent yang masih berjalan, cek hasil pengecekan terakhir secara langsung (output, diff, status file), lalu laporkan ke user. Pengecekan ulang hanya boleh dilakukan setelah ada perubahan kode yang nyata.

10. **Repo utama sebagai satu-satunya lokasi perubahan:** Jangan pernah mengubah atau menulis kode di worktree kecuali user meminta atau mengonfirmasi secara eksplisit. Semua perubahan dilakukan langsung di path repo utama agar Codebase Memory dapat memetakan dan melacak source di repo tersebut. Jangan membuat worktree baru untuk pekerjaan biasa. Pembacaan worktree hanya boleh dilakukan ketika user memintanya atau ketika repo utama tidak memuat bukti yang dibutuhkan.

**Kepatuhan:** Aturan ini ketat dan wajib diikuti. Jika ragu apakah suatu tindakan melanggar aturan, berhenti dan tanya user sebelum bertindak.
