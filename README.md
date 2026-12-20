# OpenCode Client (Tauri Android)

APK Tauri yang menjadi **client** ke server OpenCode yang berjalan di PC/HP lain. Ini TIDAK meng-embed `@opencode/sdk`: Tauri Android memakai WebView + backend Rust, tanpa runtime Bun/Node. Backend Rust memanggil REST API server OpenCode lewat `reqwest`, jadi tidak ada masalah CORS.

## Cara pakai

1. Di komputer/HP yang menjalankan OpenCode:
   ```bash
   opencode serve --host 0.0.0.0
   ```
   Catat IP LAN dan port (default 4096), mis. `http://192.168.1.10:4096`.
2. Di APK, isi Server URL, tekan **Buat sesi**, tulis prompt, **Kirim**, lalu **Baca balasan**.

## Build di GitHub Actions

- Buat repo baru, upload isi folder ini, push ke branch `main`.
- Workflow `.github/workflows/android.yml` jalan otomatis (atau lewat tab Actions → Run workflow).
- APK ada di **Artifacts** (debug, sudah ter-sign dengan kunci debug Android).

Token: jangan dikirim ke Buddy/chat. Untuk push kamu bisa pakai `gh auth login` di komputermu atau GitHub Desktop. Workflow ini hanya memakai `GITHUB_TOKEN` bawaan Actions, jadi tidak perlu token pribadi disimpan sebagai secret.

## Catatan

- `usesCleartextTraffic="true"` disisipkan workflow supaya HTTP ke IP LAN diizinkan Android.
- Endpoint yang dipakai: `POST /api/session`, `POST /api/session/{id}/prompt`, `GET /api/session/{id}/message`.
- Balasan diambil dari message assistant terakhir; kalau shape JSON berubah, sesuaikan `read_messages` di `src-tauri/src/lib.rs`.
- Ini client murni: tidak ada failover kuota antar OpenCode/Freebuff/Kilo di proyek ini.
