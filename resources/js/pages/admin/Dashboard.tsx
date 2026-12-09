import { Head, Link } from '@inertiajs/react';

import { LogoutButton } from '../../components/LogoutButton';

interface Props {
    userName: string;
}

export default function Dashboard({ userName }: Props) {
    return (
        <>
            <Head title="Admin" />

            <div className="min-h-screen bg-[#FDFDFC] p-6 text-[#1b1b18] lg:p-8 dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <header className="mb-8 flex items-center justify-between">
                    <h1 className="text-lg font-medium">Admin</h1>
                    <LogoutButton />
                </header>

                <p className="mb-4">Logged in as {userName}.</p>

                <Link href="/admin/licenses" className="font-medium underline underline-offset-4">
                    Licenses
                </Link>
            </div>
        </>
    );
}
