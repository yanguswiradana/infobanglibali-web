import { Link } from '@inertiajs/react';
import AdminLayout from '../../layouts/AdminLayout';
import type { Post } from '../../types';

export default function Dashboard({
    drafts,
    scheduled,
    published,
    pending_comments,
    latest,
}: {
    drafts: number;
    scheduled: number;
    published: number;
    pending_comments: number;
    latest: Post[];
}) {
    const stats = [
        { label: 'Draf', value: drafts, href: '/admin/posts', accent: 'bg-sand/60 text-info-900' },
        { label: 'Terjadwal', value: scheduled, href: '/admin/posts', accent: 'bg-bangli-100 text-bangli-700' },
        { label: 'Tayang', value: published, href: '/', accent: 'bg-bangli-500 text-white' },
        {
            label: 'Komentar menunggu',
            value: pending_comments,
            href: '/admin/comments',
            accent: 'bg-info-500 text-white',
        },
    ];

    return (
        <AdminLayout title="Dasbor">
            <h1 className="mb-4 text-xl font-bold">Dasbor redaksi</h1>

            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                {stats.map((stat) => (
                    <Link
                        key={stat.label}
                        href={stat.href}
                        className={`rounded-2xl p-5 shadow-sm transition hover:shadow ${stat.accent}`}
                    >
                        <p className="font-display text-3xl font-extrabold">{stat.value}</p>
                        <p className="mt-1 text-sm font-semibold">{stat.label}</p>
                    </Link>
                ))}
            </div>

            <h2 className="mt-8 mb-2 font-display text-lg font-bold">Terakhir diubah</h2>
            <ul className="divide-y rounded-2xl border border-neutral-200 bg-white">
                {latest.map((post) => (
                    <li key={post.id} className="flex items-center justify-between gap-4 px-4 py-2 text-sm">
                        <span className="truncate">
                            <span className="mr-2 rounded-full bg-cream px-2 py-0.5 text-xs font-bold text-info-700">
                                {post.status}
                            </span>
                            {post.title}
                        </span>
                        <Link href={`/admin/posts/${post.id}/edit`} className="shrink-0 underline">
                            Ubah
                        </Link>
                    </li>
                ))}
                {latest.length === 0 && <li className="px-4 py-3 text-sm">Belum ada artikel.</li>}
            </ul>
        </AdminLayout>
    );
}
