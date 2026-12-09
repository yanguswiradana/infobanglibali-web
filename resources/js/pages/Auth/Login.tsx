import { Form } from '@inertiajs/react';
import SiteLayout from '../../layouts/SiteLayout';

export default function Login() {
    return (
        <SiteLayout title="Masuk">
            <h1 className="mb-4 text-xl font-bold">Masuk Redaksi</h1>

            <Form action="/login" method="post" className="max-w-sm space-y-3">
                {({ errors, processing }) => (
                    <>
                        <div>
                            <label htmlFor="email" className="block text-sm font-medium">
                                Email
                            </label>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                autoComplete="email"
                                className="mt-1 w-full rounded border border-neutral-300 px-3 py-2"
                            />
                            {errors.email && <p className="mt-1 text-sm text-red-600">{errors.email}</p>}
                        </div>

                        <div>
                            <label htmlFor="password" className="block text-sm font-medium">
                                Kata sandi
                            </label>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                className="mt-1 w-full rounded border border-neutral-300 px-3 py-2"
                            />
                            {errors.password && <p className="mt-1 text-sm text-red-600">{errors.password}</p>}
                        </div>

                        <label className="flex items-center gap-2 text-sm">
                            <input name="remember" type="checkbox" value="1" />
                            Ingat saya
                        </label>

                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded bg-[#1b1b18] px-5 py-2 text-sm text-white disabled:opacity-50"
                        >
                            Masuk
                        </button>
                    </>
                )}
            </Form>
        </SiteLayout>
    );
}
