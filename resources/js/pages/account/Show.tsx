import { Head } from '@inertiajs/react';

import { LogoutButton } from '../../components/LogoutButton';

interface Props {
    userName: string;
}

export default function Show({ userName }: Props) {
    return (
        <>
            <Head title="Your account" />

            <div className="min-h-screen bg-[#FDFDFC] p-6 text-[#1b1b18] lg:p-8 dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <header className="mb-8 flex items-center justify-between">
                    <h1 className="text-lg font-medium">Your account</h1>
                    <LogoutButton />
                </header>

                <p>Logged in as {userName}. Nothing here yet.</p>
            </div>
        </>
    );
}
