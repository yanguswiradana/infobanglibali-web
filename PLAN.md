# Web Berita InfoBangliBali — Plan (Laravel Rust + Inertia React)

Tanggal: 2026-12-09
Author: Sir

## 1. Latar
Akun `@infobanglibali` (~32K followers, 4.500+ post) sudah jalan di IG. Belum punya website. Tujuan: IG jadi pintu traffic, web jadi arsip permanen + SEO Google + halaman Media Partner/Paid Promote yang jelas. Main hyperlokal Bangli, jangan lawan portal se-Bali.

## 2. Stack (kunci)
Laravel Rust + Inertia + React + Tailwind + Vite. SSR ON (`INERTIA_SSR=true`) untuk semua halaman publik.

## 3. Scope MVP Lengkap
Publik: home, kategori kecamatan (Bangli, Susut, Tembuku, Kintamani) + kanal Kuliner/Budaya/Event, tag per desa/event, detail artikel, search, halaman statis (Tentang/Redaksi/Kontak/Media Partner), RSS + sitemap.xml, share WA/IG/X, embed IG.
Redaksi: auth + 2 role — admin (full: users, semua post, kategori/tag, komentar, settings) + penulis (artikel sendiri, draft + ajukan review, tanpa publish mandiri). CRUD + scheduling publish, upload gambar via queue, moderasi komentar, dashboard ringan. Settings (`settings` key/value: nomor WA, link IG, nama situs, tagline, logo, SEO default) editable di `/admin/settings`, tanpa hardcode.
Seed awal: 1 admin (Sir) + 1 penulis dummy. Konten awal: ~10 post `[DUMMY]` + WA dummy `6280000000000` (flag dummy + banner footer), diganti konten asli bertahap ke 30-50 evergreen.

## 4. Pola
Server-driven Inertia. Publik SSR semua. Admin SPA. Props hemat, yang berat pakai `defer/lazy`, breaking news pakai live prop + polling.

## 5. Model data (awal, 8 tabel)
`users(role), categories, tags, posts(status: draft/scheduled/published, published_at), post_tag, media, comments(status: pending/approved/rejected), settings(key,value)`

Aturan: slug unik, 1 cover per post, komentar default pending, hapus = soft delete.

## 6. Route + Page
- `GET /` → `Home/Index`
- `GET /kategori/{slug}` → `Category/Show` (susut, tembuku, kintamani, bangli-kota, kuliner, budaya, event)
- `GET /tag/{slug}` → `Tag/Show` (nama desa/event)
- `GET /{slug}` → `Posts/Show` (+ embed IG + share WA)
- `GET /search?q=` → `Search/Index`
- `GET /tentang|redaksi|kontak|media-partner` → `Static/Show`
- `/admin/*` → `Admin/Dashboard`, `Admin/Posts/Index`, `Admin/Posts/Form`, `Admin/Comments/Index`, `Admin/Settings`
- Sistem: `/rss.xml`, `/sitemap.xml`

## 7. Fase
Fase 1 — Fondasi (env Rust+Node, scaffold, git init, auth + roles + policy, kategori kecamatan/tag, CRUD draft, settings): artikel dummy bisa terbit.
Fase 2 — Publik SEO (home/kategori/detail/search + SSR + meta OG + sitemap/RSS + share WA + embed IG + halaman Media Partner).
Fase 3 — Redaksi (scheduling, upload queue + resize, komentar + moderasi, dashboard) + ganti dummy ke 30-50 post IG evergreen.
Fase 4 — Go-live (infobanglibali.com, Laravel Cloud, backup DB, link bio IG → web, uji view-source + mobile speed).

## 8. Kriteria selesai
View-source halaman publik ada judul + isi (bukti SSR), sitemap + RSS valid, penulis bisa terbit via approve admin, gambar tidak blokir request, komentar spam tertahan moderasi, WA/settings bisa diubah tanpa deploy ulang.

## 9. Status
Domain kandidat utama: `infobanglibali.com` (sinyal available per 2026-12-09, belum dibeli — tugas Sir). Alternatif: `infobanglibali.id`. Dummy: post + WA dummy disepakati. Roles: admin/penulis dikunci. Env: Rust/Node belum siap → setup sekarang.
