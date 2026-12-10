import { Head, Link } from '@inertiajs/react';

import { LogoutButton } from '../../components/LogoutButton';

interface MenuItem {
    label: string;
    href: string;
}

interface Props {
    userName: string;
    // Links that the enabled modules add to the admin menu.
    menu: MenuItem[];
}

export default function Dashboard({ userName, menu }: Props) {
    return (
        <>
            <Head title="Admin" />

            <div className="min-h-screen bg-[#FDFDFC] p-6 text-[#1b1b18] lg:p-8 dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <header className="mb-8 flex items-center justify-between">
                    <h1 className="text-lg font-medium">Admin</h1>
                    <LogoutButton />
                </header>

                <p className="mb-4">Logged in as {userName}.</p>

                {menu.length === 0 ? (
                    <p className="text-sm text-[#706f6c]">No modules are enabled.</p>
                ) : (
                    <nav className="flex flex-col gap-2">
                        {menu.map((item) => (
                            <Link key={item.href} href={item.href} className="font-medium underline underline-offset-4">
                                {item.label}
                            </Link>
                        ))}
                    </nav>
                )}
            </div>
        </>
    );
}
