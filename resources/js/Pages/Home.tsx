import AppLayout from '@/Layouts/AppLayout';
import { Link } from '@inertiajs/react';

interface HomeProps {
  greeting: string;
  features: string[];
}

const highlights = [
  {
    title: 'Arsitektur ala Laravel',
    description:
      'Struktur familiar dengan routes, controllers, models, middleware, config modular, dan storage disk.',
    badge: 'MVC + Inertia',
    accent: 'from-orange-500/20 to-red-500/10 border-orange-500/20',
  },
  {
    title: 'Keamanan Siap Produksi',
    description:
      'Dilengkapi 7 security headers, proteksi CSRF otomatis berbasis session, dan validasi request terstandar.',
    badge: 'Security First',
    accent: 'from-rose-500/20 to-amber-500/10 border-rose-500/20',
  },
  {
    title: 'SQLite & Redis Opsional',
    description:
      'Database SQLite dengan auto-migrasi sqlx saat startup serta dukungan cache Redis dengan graceful fallback.',
    badge: 'Data & Cache',
    accent: 'from-emerald-500/20 to-teal-500/10 border-emerald-500/20',
  },
  {
    title: 'Artisan CLI & Vite HMR',
    description:
      'Generator controller, model, dan migrasi via cargo run --bin artisan dipadukan dengan React 19 + Tailwind v4.',
    badge: 'Developer UX',
    accent: 'from-indigo-500/20 to-sky-500/10 border-indigo-500/20',
  },
];

export default function Home({ greeting, features }: HomeProps) {
  return (
    <AppLayout>
      <div className="space-y-10">
        {/* Hero Card */}
        <section className="relative overflow-hidden rounded-3xl border border-slate-800/90 bg-slate-900/65 p-8 sm:p-10 shadow-2xl">
          <div className="flex flex-col gap-8 md:flex-row md:items-center md:justify-between">
            <div className="max-w-2xl space-y-5">
              <div className="inline-flex items-center gap-2 rounded-full border border-orange-500/25 bg-orange-500/10 px-3.5 py-1 text-xs font-medium text-orange-300">
                <span className="h-1.5 w-1.5 rounded-full bg-orange-400" />
                Rust + Axum + Inertia.js + React 19
              </div>

              <h1 className="text-3xl font-bold tracking-tight text-white sm:text-4xl">
                {greeting}
              </h1>

              <p className="text-base leading-relaxed text-slate-400">
                Bangun aplikasi web modern dengan kecepatan dan keamanan tipe{' '}
                <span className="text-slate-200 font-medium">Rust</span> serta
                kenyamanan developer experience ala{' '}
                <span className="text-slate-200 font-medium">Laravel</span> —
                tanpa perlu membuat REST atau GraphQL API terpisah.
              </p>

              <div className="flex flex-wrap items-center gap-3 pt-1">
                <Link
                  href="/about"
                  className="inline-flex items-center gap-2 rounded-xl bg-gradient-to-r from-orange-500 to-red-600 px-5 py-2.5 text-sm font-semibold text-white shadow-lg shadow-orange-500/20 transition hover:brightness-110"
                >
                  Tentang Starter
                  <span aria-hidden="true">→</span>
                </Link>
                <a
                  href="/health"
                  target="_blank"
                  rel="noreferrer"
                  className="inline-flex items-center gap-2 rounded-xl border border-slate-700 bg-slate-800/70 px-5 py-2.5 text-sm font-medium text-slate-200 transition hover:border-slate-600 hover:bg-slate-800"
                >
                  Cek Status /health
                </a>
              </div>
            </div>

            {/* Brand Emblem */}
            <div className="flex shrink-0 items-center justify-center">
              <div className="relative flex h-36 w-36 items-center justify-center rounded-3xl border border-slate-700/80 bg-slate-950/90 p-5 shadow-2xl">
                <div
                  aria-hidden="true"
                  className="absolute inset-0 rounded-3xl bg-gradient-to-br from-orange-500/15 via-transparent to-red-600/15"
                />
                <img
                  src="/favicon.svg"
                  alt="Logo Rust + Laravel"
                  className="relative h-24 w-24 drop-shadow-lg"
                />
              </div>
            </div>
          </div>
        </section>

        {/* Bento Feature Grid */}
        <section className="grid gap-5 sm:grid-cols-2">
          {highlights.map((item) => (
            <div
              key={item.title}
              className={`rounded-2xl border bg-gradient-to-br ${item.accent} bg-slate-900/50 p-6 transition hover:-translate-y-0.5 hover:bg-slate-900/80`}
            >
              <span className="inline-block rounded-md bg-slate-950/70 px-2.5 py-1 text-[11px] font-semibold uppercase tracking-wider text-slate-300 ring-1 ring-white/10">
                {item.badge}
              </span>
              <h2 className="mt-4 text-lg font-semibold text-white">
                {item.title}
              </h2>
              <p className="mt-2 text-sm leading-relaxed text-slate-400">
                {item.description}
              </p>
            </div>
          ))}
        </section>

        {/* Bottom Row: Features from Server & Quick Artisan Commands */}
        <section className="grid gap-5 lg:grid-cols-5">
          <div className="lg:col-span-3 rounded-2xl border border-slate-800 bg-slate-900/50 p-6">
            <h2 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
              Komponen Terpasang
            </h2>
            <ul className="mt-4 space-y-3">
              {features.map((item, idx) => (
                <li
                  key={idx}
                  className="flex items-start gap-3 text-sm text-slate-200"
                >
                  <span className="mt-1.5 h-2 w-2 shrink-0 rounded-full bg-emerald-400" />
                  <span>{item}</span>
                </li>
              ))}
            </ul>
          </div>

          <div className="lg:col-span-2 rounded-2xl border border-slate-800 bg-slate-950/80 p-6">
            <h2 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
              Artisan CLI
            </h2>
            <p className="mt-2 text-xs text-slate-400">
              Buat controller, model, atau migrasi baru dengan cepat:
            </p>
            <pre className="mt-4 overflow-x-auto rounded-xl border border-slate-800 bg-slate-900/90 p-3.5 text-xs leading-relaxed text-orange-300">
              <code>{`cargo run --bin artisan -- make:controller Post\ncargo run --bin artisan -- make:model Post\ncargo run --bin artisan -- make:migration create_posts`}</code>
            </pre>
          </div>
        </section>
      </div>
    </AppLayout>
  );
}
