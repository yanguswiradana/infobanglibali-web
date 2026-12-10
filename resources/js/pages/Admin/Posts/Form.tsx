import { Form } from '@inertiajs/react';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Category, Post, Tag } from '../../../types';

function toWitaInput(iso: string | null | undefined): string {
    if (!iso) {
        return '';
    }
    const wita = new Date(new Date(iso).getTime() + 8 * 3_600_000);
    return wita.toISOString().slice(0, 16);
}

export default function FormPage({ post, categories, tags }: { post?: Post; categories: Category[]; tags: Tag[] }) {
    const editing = post !== undefined;

    return (
        <AdminLayout title={editing ? 'Ubah artikel' : 'Tulis artikel'}>
            <h1 className="mb-4 text-xl font-bold">{editing ? 'Ubah artikel' : 'Tulis artikel'}</h1>

            <Form
                action={editing ? `/admin/posts/${post.id}` : '/admin/posts'}
                method={editing ? 'put' : 'post'}
                className="max-w-2xl space-y-4"
            >
                {({ errors, processing }) => (
                    <>
                        <div>
                            <label htmlFor="title" className="block text-sm font-medium">
                                Judul
                            </label>
                            <input
                                id="title"
                                name="title"
                                defaultValue={post?.title}
                                className="mt-1 w-full rounded border border-neutral-300 px-3 py-2"
                            />
                            {errors.title && <p className="mt-1 text-sm text-red-600">{errors.title}</p>}
                        </div>

                        <div>
                            <label htmlFor="category_id" className="block text-sm font-medium">
                                Kanal
                            </label>
                            <select
                                id="category_id"
                                name="category_id"
                                defaultValue={post?.category?.id}
                                className="mt-1 w-full rounded border border-neutral-300 px-3 py-2"
                            >
                                {categories.map((category) => (
                                    <option key={category.id} value={category.id}>
                                        {category.name}
                                    </option>
                                ))}
                            </select>
                            {errors.category_id && <p className="mt-1 text-sm text-red-600">{errors.category_id}</p>}
                        </div>

                        <div>
                            <label htmlFor="excerpt" className="block text-sm font-medium">
                                Ringkasan
                            </label>
                            <textarea
                                id="excerpt"
                                name="excerpt"
                                rows={2}
                                defaultValue={post?.excerpt ?? ''}
                                className="mt-1 w-full rounded border border-neutral-300 px-3 py-2"
                            />
                            {errors.excerpt && <p className="mt-1 text-sm text-red-600">{errors.excerpt}</p>}
                        </div>

                        <div>
                            <label htmlFor="body" className="block text-sm font-medium">
                                Isi
                            </label>
                            <textarea
                                id="body"
                                name="body"
                                rows={12}
                                defaultValue={post?.body}
                                className="mt-1 w-full rounded border border-neutral-300 px-3 py-2"
                            />
                            {errors.body && <p className="mt-1 text-sm text-red-600">{errors.body}</p>}
                        </div>

                        <div>
                            <label htmlFor="cover" className="block text-sm font-medium">
                                URL gambar sampul
                            </label>
                            <input
                                id="cover"
                                name="cover"
                                defaultValue={post?.cover ?? ''}
                                placeholder="https://…"
                                className="mt-1 w-full rounded border border-neutral-300 px-3 py-2"
                            />
                            {errors.cover && <p className="mt-1 text-sm text-red-600">{errors.cover}</p>}
                        </div>

                        <div>
                            <label htmlFor="cover_file" className="block text-sm font-medium">
                                Atau unggah sampul (maks 5 MB, diproses di background)
                            </label>
                            <input
                                id="cover_file"
                                name="cover_file"
                                type="file"
                                accept="image/*"
                                className="mt-1 w-full rounded border border-neutral-300 px-3 py-2"
                            />
                            {errors.cover_file && (
                                <p className="mt-1 text-sm text-red-600">{errors.cover_file}</p>
                            )}
                        </div>

                        <div>
                            <label htmlFor="publish_at" className="block text-sm font-medium">
                                Jadwal tayang (WITA, kosongkan = draf tanpa jadwal)
                            </label>
                            <input
                                id="publish_at"
                                name="publish_at"
                                type="datetime-local"
                                defaultValue={toWitaInput(post?.published_at)}
                                className="mt-1 w-full rounded border border-neutral-300 px-3 py-2"
                            />
                            {errors.publish_at && <p className="mt-1 text-sm text-red-600">{errors.publish_at}</p>}
                        </div>

                        <div>
                            <span className="block text-sm font-medium">Topik (tag)</span>
                            <div className="mt-2 flex flex-wrap gap-2">
                                {tags.map((tag) => (
                                    <label
                                        key={tag.id}
                                        className="flex cursor-pointer items-center gap-1.5 rounded-full border border-neutral-300 px-3 py-1 text-sm has-checked:border-bangli-500 has-checked:bg-bangli-50"
                                    >
                                        <input
                                            type="checkbox"
                                            name="tag_ids[]"
                                            value={tag.id}
                                            defaultChecked={post?.tags?.some((t) => t.id === tag.id)}
                                            className="accent-bangli-600"
                                        />
                                        #{tag.name}
                                    </label>
                                ))}
                                {tags.length === 0 && (
                                    <span className="text-sm text-neutral-500">Belum ada tag.</span>
                                )}
                            </div>
                            {errors.tag_ids && <p className="mt-1 text-sm text-red-600">{errors.tag_ids}</p>}
                        </div>

                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded bg-[#1b1b18] px-5 py-2 text-sm text-white disabled:opacity-50"
                        >
                            {editing ? 'Simpan' : 'Simpan draft'}
                        </button>
                    </>
                )}
            </Form>
        </AdminLayout>
    );
}
