import { Form, Head } from '@inertiajs/react';

export default function Login() {
    return (
        <>
            <Head title="Log in" />

            <div className="flex min-h-screen items-center justify-center bg-[#FDFDFC] p-6 text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <main className="w-full max-w-sm rounded-lg bg-white p-8 shadow-[inset_0px_0px_0px_1px_rgba(26,26,0,0.16)] dark:bg-[#161615] dark:shadow-[inset_0px_0px_0px_1px_#fffaed2d]">
                    <h1 className="mb-6 text-lg font-medium">Log in</h1>

                    <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                        {({ errors, processing }) => (
                            <>
                                <label className="flex flex-col gap-1 text-sm">
                                    Email
                                    <input
                                        type="email"
                                        name="email"
                                        required
                                        autoFocus
                                        autoComplete="username"
                                        className="rounded-sm border border-[#e3e3e0] px-3 py-2 dark:border-[#3E3E3A] dark:bg-transparent"
                                    />
                                </label>

                                <label className="flex flex-col gap-1 text-sm">
                                    Password
                                    <input
                                        type="password"
                                        name="password"
                                        required
                                        autoComplete="current-password"
                                        className="rounded-sm border border-[#e3e3e0] px-3 py-2 dark:border-[#3E3E3A] dark:bg-transparent"
                                    />
                                </label>

                                <label className="flex items-center gap-2 text-sm">
                                    <input type="checkbox" name="remember" />
                                    Remember me
                                </label>

                                {(errors.email || errors.password) && (
                                    <p role="alert" className="text-sm text-[#F53003]">
                                        {errors.email ?? errors.password}
                                    </p>
                                )}

                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-sm bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-[#eeeeec] dark:text-[#1C1C1A]"
                                >
                                    {processing ? 'Logging in...' : 'Log in'}
                                </button>
                            </>
                        )}
                    </Form>
                </main>
            </div>
        </>
    );
}
