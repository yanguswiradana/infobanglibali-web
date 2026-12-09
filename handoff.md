# Handoff — InfoBangliBali Web

Tanggal: 2026-12-09
Author: Sir

## 1. Repo & status
- GitHub: `github.com/yanguswiradana/infobanglibali-web` (public, branch `master`)
- Status: Fase 1 selesai (model, policy, handler, halaman Inertia, seed dummy, verifikasi render). Lihat `PLAN.md`.
- Dev server lokal terakhir: `http://localhost:8000` via `laravel dev`.

## 2. Setup device baru
```sh
# Rust (butuh >= 1.99)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y

# Node LTS (pakai nvm, jangan node sistem)
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/master/install.sh | bash
# restart shell, lalu:
nvm install --lts

# Laravel CLI
curl -fsSL https://laravel.com/install.sh | sh

# Project
git clone https://github.com/yanguswiradana/infobanglibali-web.git
cd infobanglibali-web
npm install
cp .env.example .env
# di .env set:
# DB_CONNECTION=sqlite
# DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
# APP_URL=http://localhost:8000
laravel migrate
laravel db:seed
laravel dev
```

PATH yang dipakai: `~/.cargo/bin`, `~/.laravel/bin`, nvm di `~/.nvm`.

## 3. Akun dummy (ganti sebelum go-live)
- Admin: `admin@infobanglibali.com` / `password`
- Penulis: `penulis@infobanglibali.com` / `password`

## 4. Yang tertunda
- Jawaban Sir: warna/logo IG + 1 portal favorit (buat arah desain Fase 2).
- Fase 2: `INERTIA_SSR=true`, meta OG, sitemap/RSS, halaman Media Partner, dandanan (hero + kartu + brand).
- PR kecil: attach tag di form, throttle login, validasi `exists` kategori.
- Produksi: beli domain `infobanglibali.com` (kandidat utama), `APP_KEY` baru (jangan pakai yang lokal), DB Postgres.

## 5. Perintah verifikasi
- `cargo test` (backend, 9 test)
- `npm run types:check`, `npm run check` (frontend)
