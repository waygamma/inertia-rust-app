import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface SharedProps {
  appName?: string;
  [key: string]: unknown;
}

export default function AppLayout({ children }: { children: ReactNode }) {
  const { appName } = usePage<SharedProps>().props;

  return (
    <div className="relative min-h-screen overflow-hidden bg-slate-950 text-slate-100">
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-x-0 -top-40 -z-0 flex justify-center overflow-hidden blur-3xl"
      >
        <div className="h-72 w-[46rem] rounded-full bg-gradient-to-tr from-orange-500/15 via-red-500/10 to-indigo-500/15" />
      </div>

      <nav className="relative z-10 border-b border-slate-800/80 bg-slate-950/75 backdrop-blur-md">
        <div className="mx-auto flex max-w-5xl items-center justify-between px-6 py-4">
          <Link href="/" className="flex items-center gap-3 group">
            <img
              src="/favicon.svg"
              alt="Inertia Rust Logo"
              className="h-8 w-8 rounded-lg shadow-sm ring-1 ring-white/10 transition group-hover:scale-105"
            />
            <span className="text-base font-semibold tracking-tight text-white">
              {appName ?? 'Inertia Rust App'}
            </span>
          </Link>

          <div className="flex items-center gap-6 text-sm font-medium">
            <Link
              href="/"
              className="text-slate-300 transition hover:text-white"
            >
              Home
            </Link>
            <Link
              href="/about"
              className="text-slate-300 transition hover:text-white"
            >
              About
            </Link>
          </div>
        </div>
      </nav>

      <main className="relative z-10 mx-auto max-w-5xl px-6 py-12">
        {children}
      </main>
    </div>
  );
}
