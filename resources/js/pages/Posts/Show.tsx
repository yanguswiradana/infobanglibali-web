import { Link } from '@inertiajs/react';
import { NewsMeta } from '../../components/NewsCard';
import SiteLayout from '../../layouts/SiteLayout';
import type { Post } from '../../types';

export default function Show({ post }: { post: Post }) {
    return (
        <SiteLayout title={post.title}>
            <p className="text-sm font-semibold text-info-500">
                <Link href="/" className="hover:text-bangli-700 hover:underline">
                    Beranda
                </Link>
                {post.category && (
                    <>
                        {' / '}
                        <Link
                            href={`/kategori/${post.category.slug}`}
                            className="hover:text-bangli-700 hover:underline"
                        >
                            {post.category.name}
                        </Link>
                    </>
                )}
            </p>

            <article className="mt-3 rounded-2xl border border-sand/60 bg-white p-5 shadow-sm sm:p-8">
                <NewsMeta post={post} />
                <h1 className="mt-2 font-display text-2xl leading-tight font-extrabold text-info-900 sm:text-3xl">
                    {post.title}
                </h1>
                <p className="mt-2 text-sm text-info-500">
                    Oleh {post.user?.name ?? 'Redaksi'}
                    {post.published_at &&
                        ` — ${new Date(post.published_at).toLocaleDateString('id-ID', { day: 'numeric', month: 'long', year: 'numeric' })}`}
                </p>

                {post.cover && <img src={post.cover} alt={post.title} className="mt-5 w-full rounded-xl" />}

                <div className="mt-5 leading-relaxed whitespace-pre-wrap text-info-900">{post.body}</div>

                {post.tags && post.tags.length > 0 && (
                    <div className="mt-6 flex flex-wrap gap-2 border-t border-sand/60 pt-4">
                        {post.tags.map((tag) => (
                            <Link
                                key={tag.id}
                                href={`/tag/${tag.slug}`}
                                className="rounded-full bg-cream px-3 py-1 text-xs font-bold text-info-700 hover:bg-bangli-100 hover:text-bangli-700"
                            >
                                #{tag.name}
                            </Link>
                        ))}
                    </div>
                )}
            </article>
        </SiteLayout>
    );
}
