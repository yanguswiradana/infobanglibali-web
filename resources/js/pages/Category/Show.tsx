import { Link } from '@inertiajs/react';
import SiteLayout from '../../layouts/SiteLayout';
import type { Category, Post } from '../../types';

export default function Show({ category, posts }: { category: Category; posts: Post[] }) {
    return (
        <SiteLayout title={category.name}>
            <h1 className="text-xl font-bold">{category.name}</h1>
            {category.description && <p className="mt-1 text-sm text-neutral-600">{category.description}</p>}

            <div className="mt-6 space-y-6">
                {posts.map((post) => (
                    <article key={post.id}>
                        <Link href={`/${post.slug}`} className="text-lg font-bold hover:underline">
                            {post.title}
                        </Link>
                        {post.excerpt && <p className="mt-1 text-sm text-neutral-600">{post.excerpt}</p>}
                    </article>
                ))}

                {posts.length === 0 && <p>Belum ada berita di kanal ini.</p>}
            </div>
        </SiteLayout>
    );
}
