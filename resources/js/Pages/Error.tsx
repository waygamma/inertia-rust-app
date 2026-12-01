import AppLayout from '@/Layouts/AppLayout';
import { Link } from '@inertiajs/react';

interface ErrorProps {
  status: number;
  title: string;
  message: string;
}

export default function Error({ status, title, message }: ErrorProps) {
  return (
    <AppLayout>
      <div className="rounded-2xl border border-slate-800 bg-slate-900/60 p-8 text-center space-y-4">
        <div className="inline-flex rounded-full bg-rose-500/10 px-4 py-1 text-sm font-semibold text-rose-400">
          Error {status}
        </div>
        <h1 className="text-3xl font-bold text-white">{title}</h1>
        <p className="text-slate-400">{message}</p>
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
