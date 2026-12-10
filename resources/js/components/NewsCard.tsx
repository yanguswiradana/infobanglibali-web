import { Link } from '@inertiajs/react';
import type { Post } from '../types';

function formatDate(value: string | null) {
    if (!value) {
        return null;
    }
    return new Date(value).toLocaleDateString('id-ID', { day: 'numeric', month: 'long', year: 'numeric' });
}

export function NewsMeta({ post, light = false }: { post: Post; light?: boolean }) {
    const date = formatDate(post.published_at);
    return (
        <p className={`text-xs font-semibold tracking-wide uppercase ${light ? 'text-white/80' : 'text-bangli-700'}`}>
            {post.category?.name}
            {date && <span className={light ? 'text-white/60' : 'text-info-500/70'}>{` — ${date}`}</span>}
        </p>
    );
}

export default function NewsCard({ post }: { post: Post }) {
    return (
        <article className="group overflow-hidden rounded-xl border border-sand/60 bg-white shadow-sm transition hover:shadow-md">
            {post.cover && (
                <Link href={`/${post.slug}`} className="block aspect-video overflow-hidden bg-cream">
                    <img
                        src={post.cover}
                        alt={post.title}
                        loading="lazy"
                        className="h-full w-full object-cover transition duration-300 group-hover:scale-[1.02]"
                    />
                </Link>
            )}
            <div className="p-4">
                <NewsMeta post={post} />
                <Link
                    href={`/${post.slug}`}
                    className="mt-1 block font-display text-base leading-snug font-bold text-info-900 group-hover:underline"
                >
                    {post.title}
                </Link>
                {post.excerpt && <p className="mt-1 line-clamp-2 text-sm text-info-500">{post.excerpt}</p>}
            </div>
        </article>
    );
}
