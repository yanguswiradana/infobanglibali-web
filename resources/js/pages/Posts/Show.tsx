import { Link } from '@inertiajs/react';
import SiteLayout from '../../layouts/SiteLayout';
import type { Post } from '../../types';

export default function Show({ post }: { post: Post }) {
    return (
        <SiteLayout title={post.title}>
            <p className="text-sm text-neutral-500">
                <Link href="/" className="underline">
                    Beranda
                </Link>
                {post.category && (
                    <>
                        {' / '}
                        <Link href={`/kategori/${post.category.slug}`} className="underline">
                            {post.category.name}
                        </Link>
                    </>
                )}
            </p>

            <h1 className="mt-2 text-2xl font-bold">{post.title}</h1>
            <p className="mt-1 text-sm text-neutral-500">
                {post.user?.name}
                {post.published_at && ` — ${new Date(post.published_at).toLocaleDateString('id-ID')}`}
            </p>

            {post.cover && <img src={post.cover} alt={post.title} className="mt-4 w-full rounded" />}

            <div className="mt-4 whitespace-pre-wrap leading-relaxed">{post.body}</div>
        </SiteLayout>
    );
}
