import AppLayout from '@/Layouts/AppLayout';
import { Link } from '@inertiajs/react';

interface AboutProps {
  framework: string;
  version: string;
  description: string;
}

export default function About({
  framework,
  version,
  description,
}: AboutProps) {
  return (
    <AppLayout>
      <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-8 space-y-4">
        <h1 className="text-2xl font-bold text-white">Tentang Aplikasi</h1>
        <p className="text-slate-300">{description}</p>
        <div className="flex gap-4 text-sm text-slate-400">
          <span>
            Engine: <strong className="text-slate-200">{framework}</strong>
          </span>
          <span>
            Versi: <strong className="text-slate-200">{version}</strong>
          </span>
        </div>
        <div className="pt-2">
          <Link
            href="/"
            className="inline-flex items-center rounded-lg bg-indigo-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-indigo-500"
          >
            Kembali ke Home
          </Link>
        </div>
      </div>
    </AppLayout>
  );
}
