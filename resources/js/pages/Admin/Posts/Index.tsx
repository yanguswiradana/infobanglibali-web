import { Form, Link } from '@inertiajs/react';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Post } from '../../../types';

export default function Index({ posts }: { posts: Post[] }) {
    return (
        <AdminLayout title="Artikel">
            <div className="mb-4 flex items-center justify-between">
                <h1 className="text-xl font-bold">Artikel</h1>
                <Link href="/admin/posts/create" className="rounded bg-[#1b1b18] px-4 py-2 text-sm text-white">
                    Tulis baru
                </Link>
            </div>

            <table className="w-full text-left text-sm">
                <thead>
                    <tr className="border-b">
                        <th className="py-2">Judul</th>
                        <th>Status</th>
                        <th>Penulis</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    {posts.map((post) => (
                        <tr key={post.id} className="border-b">
                            <td className="py-2">
                                <Link href={`/${post.slug}`} className="hover:underline">
                                    {post.title}
                                </Link>
                            </td>
                            <td>{post.status}</td>
                            <td>{post.user?.name}</td>
                            <td className="flex gap-2 py-2">
                                <Link href={`/admin/posts/${post.id}/edit`} className="underline">
                                    Ubah
                                </Link>
                                {post.status === 'published' ? (
                                    <Form action={`/admin/posts/${post.id}/publish`} method="delete">
                                        <button type="submit" className="underline">
                                            Tarik
                                        </button>
                                    </Form>
                                ) : (
                                    <Form action={`/admin/posts/${post.id}/publish`} method="post">
                                        <button type="submit" className="underline">
                                            Terbitkan
                                        </button>
                                    </Form>
                                )}
                                <Form
                                    action={`/admin/posts/${post.id}`}
                                    method="delete"
                                    onSubmit={(event) => {
                                        if (!confirm('Hapus artikel ini?')) {
                                            event.preventDefault();
                                        }
                                    }}
                                >
                                    <button type="submit" className="underline">
                                        Hapus
                                    </button>
                                </Form>
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>

            {posts.length === 0 && <p className="mt-4">Belum ada artikel. Tulis yang pertama.</p>}
        </AdminLayout>
    );
}
