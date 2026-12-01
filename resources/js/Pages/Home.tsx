import AppLayout from '@/Layouts/AppLayout';

interface HomeProps {
  greeting: string;
  features: string[];
}

export default function Home({ greeting, features }: HomeProps) {
  return (
    <AppLayout>
      <div className="space-y-6">
        <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-8">
          <span className="inline-block rounded-full bg-indigo-500/10 px-3 py-1 text-xs font-medium text-indigo-300">
            Rust + Axum + Inertia.js + React
          </span>
          <h1 className="mt-4 text-3xl font-bold tracking-tight text-white">
            {greeting}
          </h1>
          <p className="mt-2 text-slate-400">
            Halaman ini dirender melalui protokol Inertia.js dari server Rust
            tanpa membangun REST/GraphQL API terpisah.
          </p>
        </div>

        <div className="rounded-2xl border border-slate-800 bg-slate-900/40 p-6">
          <h2 className="text-sm font-semibold uppercase tracking-wider text-slate-400">
            Fitur Starter Framework
          </h2>
          <ul className="mt-4 space-y-2">
            {features.map((item, idx) => (
              <li
                key={idx}
                className="flex items-center gap-3 text-slate-200"
              >
                <span className="h-2 w-2 rounded-full bg-emerald-400" />
                {item}
              </li>
            ))}
          </ul>
        </div>
      </div>
    </AppLayout>
  );
}
