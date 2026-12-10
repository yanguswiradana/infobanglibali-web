import { Link } from '@inertiajs/react';
import NewsCard, { NewsMeta } from '../../components/NewsCard';
import SiteLayout from '../../layouts/SiteLayout';
import type { Category, Post } from '../../types';

export default function Index({ posts, categories }: { posts: Post[]; categories: Category[] }) {
    const [hero, ...rest] = posts;

    return (
        <SiteLayout title="Beranda">
            <nav className="mb-6 flex flex-wrap gap-2">
                {categories.map((category) => (
                    <Link
                        key={category.id}
                        href={`/kategori/${category.slug}`}
                        className="rounded-full border border-sand bg-white px-3 py-1 text-sm font-semibold text-info-700 transition hover:border-bangli-500 hover:text-bangli-700"
                    >
                        {category.name}
                    </Link>
                ))}
            </nav>

            {hero && (
                <Link
                    href={`/${hero.slug}`}
                    className="group relative mb-8 block overflow-hidden rounded-2xl bg-info-900 shadow-md"
                >
                    {hero.cover && (
                        <img
                            src={hero.cover}
                            alt={hero.title}
                            className="aspect-[16/8] w-full object-cover opacity-70 transition duration-300 group-hover:opacity-60"
                        />
                    )}
                    <div className="absolute inset-x-0 bottom-0 bg-gradient-to-t from-info-900 via-info-900/60 to-transparent p-5 pt-16">
                        <NewsMeta post={hero} light />
                        <p className="mt-1 font-display text-xl leading-tight font-extrabold text-white sm:text-2xl">
                            {hero.title}
                        </p>
                        {hero.excerpt && <p className="mt-1 line-clamp-2 text-sm text-white/80">{hero.excerpt}</p>}
                    </div>
                </Link>
            )}

            <div className="grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
                {rest.map((post) => (
                    <NewsCard key={post.id} post={post} />
                ))}
            </div>

            {posts.length === 0 && (
                <p className="rounded-xl border border-dashed border-sand bg-white p-8 text-center text-info-500">
                    Belum ada berita terbit.
                </p>
            )}
        </SiteLayout>
    );
}
