import { Link } from '@inertiajs/react';
import NewsCard from '../../components/NewsCard';
import SiteLayout from '../../layouts/SiteLayout';
import type { Category, Post } from '../../types';

export default function Show({ category, posts }: { category: Category; posts: Post[] }) {
    return (
        <SiteLayout title={category.name}>
            <div className="rounded-2xl bg-info-900 p-6 text-white">
                <p className="text-xs font-semibold tracking-widest text-bangli-100 uppercase">Kanal</p>
                <h1 className="mt-1 font-display text-2xl font-extrabold">{category.name}</h1>
                {category.description && <p className="mt-1 max-w-2xl text-sm text-white/75">{category.description}</p>}
            </div>

            <div className="mt-6 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
                {posts.map((post) => (
                    <NewsCard key={post.id} post={post} />
                ))}
            </div>

            {posts.length === 0 && (
                <p className="mt-6 rounded-xl border border-dashed border-sand bg-white p-8 text-center text-info-500">
                    Belum ada berita di kanal ini.
                </p>
            )}

            <p className="mt-8">
                <Link href="/" className="text-sm font-semibold text-bangli-700 hover:underline">
                    ← Kembali ke Beranda
                </Link>
            </p>
        </SiteLayout>
    );
}
