import { Form, Link, usePage } from '@inertiajs/react';
import { NewsMeta } from '../../components/NewsCard';
import SiteLayout from '../../layouts/SiteLayout';
import type { Post, SharedUser } from '../../types';

export default function Show({ post }: { post: Post }) {
    const { props } = usePage();
    const user = props.user as SharedUser | null;
    const comments = post.comments ?? [];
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

            <section className="mt-6 rounded-2xl border border-sand/60 bg-white p-5 shadow-sm sm:p-8">
                <h2 className="font-display text-lg font-bold text-info-900">
                    Komentar ({comments.length})
                </h2>

                {comments.length > 0 ? (
                    <ul className="mt-4 space-y-4">
                        {comments.map((comment) => (
                            <li key={comment.id} className="rounded-xl bg-cream/40 p-4">
                                <p className="text-sm font-bold text-info-900">
                                    {comment.author_name ?? 'Anonim'}
                                    <span className="ml-2 font-normal text-info-500">
                                        {new Date(comment.created_at).toLocaleDateString('id-ID', {
                                            day: 'numeric',
                                            month: 'long',
                                            year: 'numeric',
                                        })}
                                    </span>
                                </p>
                                <p className="mt-1 text-sm whitespace-pre-wrap">{comment.body}</p>
                            </li>
                        ))}
                    </ul>
                ) : (
                    <p className="mt-4 text-sm text-info-500">
                        Belum ada komentar. Jadilah yang pertama menanggapi.
                    </p>
                )}

                <Form
                    action={`/${post.slug}/comments`}
                    method="post"
                    className="mt-6 space-y-3 border-t border-sand/60 pt-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="author_name" className="block text-sm font-medium">
                                    Nama
                                </label>
                                <input
                                    id="author_name"
                                    name="author_name"
                                    defaultValue={user?.name ?? ''}
                                    maxLength={100}
                                    className="mt-1 w-full rounded-lg border border-sand bg-white px-3 py-2 text-sm focus:border-bangli-500 focus:outline-none"
                                />
                                {errors.author_name && (
                                    <p className="mt-1 text-sm text-red-600">{errors.author_name}</p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="body" className="block text-sm font-medium">
                                    Komentar
                                </label>
                                <textarea
                                    id="body"
                                    name="body"
                                    rows={3}
                                    maxLength={2000}
                                    placeholder="Tulis tanggapan dengan sopan…"
                                    className="mt-1 w-full rounded-lg border border-sand bg-white px-3 py-2 text-sm focus:border-bangli-500 focus:outline-none"
                                />
                                {errors.body && <p className="mt-1 text-sm text-red-600">{errors.body}</p>}
                            </div>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-bangli-500 px-4 py-2 text-sm font-bold text-white hover:bg-bangli-600 disabled:opacity-50"
                            >
                                Kirim komentar
                            </button>
                            <p className="text-xs text-info-500">
                                Komentar tampil setelah disetujui redaksi.
                            </p>
                        </>
                    )}
                </Form>
            </section>
        </SiteLayout>
    );
}
