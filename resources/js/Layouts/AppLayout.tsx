import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface SharedProps {
  appName?: string;
  [key: string]: unknown;
}

export default function AppLayout({ children }: { children: ReactNode }) {
  const { appName } = usePage<SharedProps>().props;

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100">
      <nav className="border-b border-slate-800 bg-slate-900/70 backdrop-blur">
        <div className="mx-auto flex max-w-4xl items-center justify-between px-6 py-4">
          <Link href="/" className="text-lg font-semibold text-indigo-400">
            {appName ?? 'Inertia Rust App'}
          </Link>
          <div className="flex gap-6 text-sm font-medium">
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
      <main className="mx-auto max-w-4xl px-6 py-12">{children}</main>
    </div>
  );
}
