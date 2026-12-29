# Habit Tracker PWA (Rust / WASM)

Offline-first PWA на **Rust + Leptos 0.8 (CSR/WASM) + Trunk + Tailwind CSS 4 + Supabase** с локальным IndexedDB (`rexie`) и оптимистичной синхронизацией.

**[Живое демо](https://vaskaalexalex.github.io/habit-tracker/)** — вход `demo@habit-tracker.app` / `habit-demo-2026`.

## Стек

| Слой | Стек |
|------|------|
| **UI** | Rust, Leptos 0.8 (`csr`), `leptos_router` 0.8, компиляция в WebAssembly (`wasm-opt -Oz`) |
| **Стили** | Tailwind CSS 4 (`@tailwindcss/cli`), OKLCH-токены, темы dark/light, скин «Аркада» |
| **Бэкенд** | Supabase — GoTrue Auth + PostgREST + RLS + Edge Function (`send-habit-reminders`) через `gloo-net` |
| **Offline** | IndexedDB (`rexie`) + таблица `sync_queue`, optimistic UI, last-write-wins (`merge_by_key`) |
| **Даты / расчёты** | `chrono::NaiveDate`, Epley 1RM, агрегация подходов и календарный heatmap в Rust |
| **PWA** | Service Worker (`static/sw.js` + `static/push-sw.js`), Web Push, JSON backup export/import |
| **Сборка / CI** | Trunk, Cargo, GitHub Actions → GitHub Pages (`dist/` + `404.html`) |

## Запуск

```bash
npm install
cargo test
trunk serve
```

Релизная сборка:

```bash
PUBLIC_SUPABASE_URL=... PUBLIC_SUPABASE_ANON_KEY=... trunk build --release
```
