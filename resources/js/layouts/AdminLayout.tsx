import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { SharedUser } from '../types';

export default function AdminLayout({ title, children }: { title: string; children: ReactNode }) {
    const { props, flash } = usePage();
    const user = props.user as SharedUser | null;
    const toast = flash.toast;

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18]">
                <header className="border-b border-[#e3e3e0]">
                    <div className="mx-auto flex max-w-5xl items-center justify-between px-4 py-3">
                        <div className="flex items-center gap-4">
                            <Link href="/admin" className="font-bold">
                                Redaksi
                            </Link>
                            <Link href="/admin/posts" className="text-sm underline">
                                Artikel
                            </Link>
                            <Link href="/admin/comments" className="text-sm underline">
                                Komentar
                            </Link>
                            <Link href="/" className="text-sm underline">
                                Lihat situs
                            </Link>
                        </div>
                        <div className="flex items-center gap-3 text-sm">
                            <span>{user?.name}</span>
                            <Link href="/logout" method="post" as="button" className="underline">
                                Keluar
                            </Link>
                        </div>
                    </div>
                </header>

                {typeof toast === 'string' && (
                    <p className="mx-auto mt-4 max-w-5xl rounded border border-green-300 bg-green-50 px-4 py-2 text-sm">
                        {toast}
                    </p>
                )}

                <main className="mx-auto max-w-5xl px-4 py-6">{children}</main>
            </div>
        </>
    );
}
