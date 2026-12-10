import SiteLayout from '../../layouts/SiteLayout';

export default function Show({ title, body }: { title: string; body: string }) {
    return (
        <SiteLayout title={title}>
            <article className="rounded-2xl border border-sand/60 bg-white p-5 shadow-sm sm:p-8">
                <h1 className="font-display text-2xl font-extrabold text-info-900 sm:text-3xl">{title}</h1>
                <div className="mt-4 leading-relaxed whitespace-pre-wrap text-info-900">{body}</div>
            </article>
        </SiteLayout>
    );
}
