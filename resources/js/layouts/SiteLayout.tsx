import { Form, Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import type { SharedUser, SiteSettings } from '../types';

export default function SiteLayout({ title, children }: { title: string; children: ReactNode }) {
    const { props, flash } = usePage();
    const siteName = props.name as string;
    const user = props.user as SharedUser | null;
    const settings = (props.settings ?? {}) as SiteSettings;
    const toast = flash.toast;
    const tagline = settings.tagline ?? 'Kabar Bangli dari Instagram ke web.';
    const instagram = settings.instagram ?? 'https://www.instagram.com/infobanglibali';
    const whatsapp = settings.whatsapp;

    return (
        <>
            <Head title={title} />

            <div className="min-h-screen bg-cream/40 font-sans text-info-900">
                <div className="h-1 bg-bangli-500" />
                <header className="border-b border-sand/60 bg-white/90 backdrop-blur">
                    <div className="mx-auto flex max-w-5xl flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3">
                        <Link href="/" className="flex items-center gap-2">
                            <span className="flex h-8 w-8 items-center justify-center rounded-lg bg-bangli-500 font-display text-sm font-extrabold text-white">
                                IB
                            </span>
                            <span className="font-display text-lg font-bold tracking-tight">{siteName}</span>
                        </Link>
                        <Form action="/search" method="get" className="order-last w-full sm:order-none sm:w-auto sm:flex-1">
                            <input
                                type="search"
                                name="q"
                                placeholder="Cari berita…"
                                className="w-full rounded-full border border-sand bg-cream/40 px-3 py-1.5 text-sm focus:border-bangli-500 focus:outline-none sm:max-w-56"
                            />
                        </Form>
                        <nav className="flex items-center gap-4 text-sm font-semibold">
                            <Link href="/media-partner" className="text-info-700 hover:text-bangli-700">
                                Media Partner
                            </Link>
                            {user ? (
                                <Link
                                    href="/admin/posts"
                                    className="rounded-full bg-info-500 px-3 py-1 text-white hover:bg-info-700"
                                >
                                    Redaksi
                                </Link>
                            ) : (
                                <Link
                                    href="/login"
                                    className="rounded-full bg-bangli-500 px-3 py-1 text-white hover:bg-bangli-600"
                                >
                                    Masuk
                                </Link>
                            )}
                        </nav>
                    </div>
                </header>

                {typeof toast === 'string' && (
                    <p className="mx-auto mt-4 max-w-5xl rounded-lg border border-bangli-500/40 bg-bangli-50 px-4 py-2 text-sm">
                        {toast}
                    </p>
                )}

                <main className="mx-auto max-w-5xl px-4 py-6">{children}</main>

                <footer className="mt-8 bg-info-900 text-sm text-white/80">
                    <div className="mx-auto flex max-w-5xl flex-col gap-2 px-4 py-6 sm:flex-row sm:items-center sm:justify-between">
                        <div>
                            <p className="font-display font-bold text-white">{siteName}</p>
                            <p>{tagline}</p>
                        </div>
                        <div className="flex flex-col gap-1 sm:items-end">
                            {whatsapp && (
                                <a
                                    href={`https://wa.me/${whatsapp}`}
                                    target="_blank"
                                    rel="noreferrer"
                                    className="font-semibold text-bangli-100 underline decoration-bangli-500 underline-offset-4"
                                >
                                    WhatsApp redaksi
                                </a>
                            )}
                            <a
                                href={instagram}
                                target="_blank"
                                rel="noreferrer"
                                className="font-semibold text-bangli-100 underline decoration-bangli-500 underline-offset-4"
                            >
                                @infobanglibali
                            </a>
                        </div>
                    </div>
                </footer>
            </div>
        </>
    );
}
