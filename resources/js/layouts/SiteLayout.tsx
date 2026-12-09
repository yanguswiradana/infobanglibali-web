import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { SharedUser } from '../types';

export default function SiteLayout({ title, children }: { title: string; children: ReactNode }) {
    const { props, flash } = usePage();
    const siteName = props.name as string;
    const user = props.user as SharedUser | null;
    const toast = flash.toast;

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18]">
                <header className="border-b border-[#e3e3e0]">
                    <div className="mx-auto flex max-w-4xl items-center justify-between px-4 py-3">
                        <Link href="/" className="text-lg font-bold">
                            {siteName}
                        </Link>
                        <nav className="flex items-center gap-4 text-sm">
                            {user ? (
                                <Link href="/admin/posts" className="underline">
                                    Redaksi
                                </Link>
                            ) : (
                                <Link href="/login" className="underline">
                                    Masuk
                                </Link>
                            )}
                        </nav>
                    </div>
                </header>

                {typeof toast === 'string' && (
                    <p className="mx-auto mt-4 max-w-4xl rounded border border-green-300 bg-green-50 px-4 py-2 text-sm">
                        {toast}
                    </p>
                )}

                <main className="mx-auto max-w-4xl px-4 py-6">{children}</main>

                <footer className="mx-auto max-w-4xl px-4 pb-8 text-xs text-neutral-500">
                    {siteName} — kabar Bangli dari Instagram ke web.
                </footer>
            </div>
        </>
    );
}
