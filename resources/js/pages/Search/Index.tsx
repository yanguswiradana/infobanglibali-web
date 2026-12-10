import { Form, Link } from '@inertiajs/react';
import NewsCard from '../../components/NewsCard';
import SiteLayout from '../../layouts/SiteLayout';
import type { Post } from '../../types';

export default function Index({ posts, q }: { posts: Post[]; q: string }) {
    return (
        <SiteLayout title={q ? `Cari: ${q}` : 'Cari'}>
            <h1 className="font-display text-2xl font-extrabold text-info-900">
                {q ? (
                    <>
                        Hasil untuk “<span className="text-bangli-700">{q}</span>”
                    </>
                ) : (
                    'Cari berita'
                )}
            </h1>

            <Form action="/search" method="get" className="mt-4 flex max-w-xl gap-2">
                <input
                    type="search"
                    name="q"
                    defaultValue={q}
                    placeholder="Ketik kata kunci…"
                    className="w-full rounded-lg border border-sand bg-white px-3 py-2 text-sm focus:border-bangli-500 focus:outline-none"
                />
                <button
                    type="submit"
                    className="rounded-lg bg-bangli-500 px-4 py-2 text-sm font-bold text-white hover:bg-bangli-600"
                >
                    Cari
                </button>
            </Form>

            {q && (
                <div className="mt-6 grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
                    {posts.map((post) => (
                        <NewsCard key={post.id} post={post} />
                    ))}
                </div>
            )}

            {q && posts.length === 0 && (
                <p className="mt-6 rounded-xl border border-dashed border-sand bg-white p-8 text-center text-info-500">
                    Tidak ada hasil. Coba kata kunci lain, atau{' '}
                    <Link href="/" className="font-semibold text-bangli-700 hover:underline">
                        kembali ke Beranda
                    </Link>
                    .
                </p>
            )}
        </SiteLayout>
    );
}
