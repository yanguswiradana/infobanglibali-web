import { Form, Link } from '@inertiajs/react';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Comment } from '../../../types';

const statusLabel: Record<Comment['status'], string> = {
    pending: 'Menunggu',
    approved: 'Tayang',
    rejected: 'Ditolak',
};

export default function Index({ comments }: { comments: Comment[] }) {
    return (
        <AdminLayout title="Komentar">
            <h1 className="mb-4 text-xl font-bold">Komentar</h1>

            <table className="w-full text-left text-sm">
                <thead>
                    <tr className="border-b">
                        <th className="py-2">Artikel</th>
                        <th>Nama</th>
                        <th>Komentar</th>
                        <th>Status</th>
                        <th></th>
                    </tr>
                </thead>
                <tbody>
                    {comments.map((comment) => (
                        <tr key={comment.id} className="border-b align-top">
                            <td className="py-2 pr-2">
                                {comment.post ? (
                                    <Link href={`/${comment.post.slug}`} className="hover:underline">
                                        {comment.post.title}
                                    </Link>
                                ) : (
                                    '—'
                                )}
                            </td>
                            <td className="py-2 pr-2">{comment.author_name ?? 'Anonim'}</td>
                            <td className="max-w-xs py-2 pr-2 whitespace-pre-wrap">{comment.body}</td>
                            <td className="py-2 pr-2">{statusLabel[comment.status]}</td>
                            <td className="flex gap-2 py-2">
                                {comment.status !== 'approved' && (
                                    <Form action={`/admin/comments/${comment.id}/approval`} method="post">
                                        <button type="submit" className="underline">
                                            Setujui
                                        </button>
                                    </Form>
                                )}
                                {comment.status === 'pending' && (
                                    <Form action={`/admin/comments/${comment.id}/approval`} method="delete">
                                        <button type="submit" className="underline">
                                            Tolak
                                        </button>
                                    </Form>
                                )}
                                <Form
                                    action={`/admin/comments/${comment.id}`}
                                    method="delete"
                                    onSubmit={(event) => {
                                        if (!confirm('Hapus komentar ini?')) {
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

            {comments.length === 0 && <p className="mt-4">Belum ada komentar.</p>}
        </AdminLayout>
    );
}
