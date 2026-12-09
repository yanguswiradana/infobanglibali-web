import { Link } from '@inertiajs/react';
import SiteLayout from '../../layouts/SiteLayout';
import type { Category, Post } from '../../types';

export default function Index({ posts, categories }: { posts: Post[]; categories: Category[] }) {
    return (
        <SiteLayout title="Beranda">
            <nav className="mb-6 flex flex-wrap gap-2">
                {categories.map((category) => (
                    <Link
                        key={category.id}
                        href={`/kategori/${category.slug}`}
                        className="rounded-full border border-neutral-300 px-3 py-1 text-sm"
                    >
                        {category.name}
                    </Link>
                ))}
            </nav>

            <div className="space-y-6">
                {posts.map((post) => (
                    <article key={post.id}>
                        <p className="text-xs text-neutral-500">
                            {post.category?.name}
                            {post.published_at && ` — ${new Date(post.published_at).toLocaleDateString('id-ID')}`}
                        </p>
                        <Link href={`/${post.slug}`} className="text-lg font-bold hover:underline">
                            {post.title}
                        </Link>
                        {post.excerpt && <p className="mt-1 text-sm text-neutral-600">{post.excerpt}</p>}
                    </article>
                ))}

                {posts.length === 0 && <p>Belum ada berita terbit.</p>}
            </div>
        </SiteLayout>
    );
}
