import { Head, Link, usePage } from '@inertiajs/react';

import { LogoutButton } from '../../../components/LogoutButton';
import { Pagination, type PaginationLink } from '../../../components/Pagination';

interface LicenseRow {
    id: number;
    key: string;
    customer: string;
    product: string;
    status: 'active' | 'suspended' | 'expired' | 'revoked';
    expiresOn: string | null;
    siteLimit: number;
}

interface Props {
    licenses: {
        data: LicenseRow[];
        links: PaginationLink[];
        total: number;
    };
}

export default function Index({ licenses }: Props) {
    const { createdKey } = usePage().flash;

    return (
        <>
            <Head title="Licenses" />

            <div className="min-h-screen bg-[#FDFDFC] p-6 text-[#1b1b18] lg:p-8 dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <header className="mb-8 flex items-center justify-between gap-4">
                    <div className="flex items-center gap-4">
                        <Link href="/admin" className="text-sm text-[#706f6c] hover:underline">
                            Admin
                        </Link>
                        <h1 className="text-lg font-medium">Licenses</h1>
                    </div>
                    <div className="flex items-center gap-3">
                        <Link
                            href="/admin/licenses/create"
                            className="rounded-sm bg-[#1b1b18] px-4 py-1.5 text-sm font-medium text-white dark:bg-[#eeeeec] dark:text-[#1C1C1A]"
                        >
                            New license
                        </Link>
                        <LogoutButton />
                    </div>
                </header>

                {typeof createdKey === 'string' && (
                    <p
                        role="status"
                        className="mb-6 rounded-sm border border-green-700/30 bg-green-50 px-4 py-3 text-sm dark:bg-green-950"
                    >
                        License created: <code className="font-mono font-medium">{createdKey}</code>
                    </p>
                )}

                {licenses.data.length === 0 ? (
                    <p className="text-sm text-[#706f6c]">No licenses yet.</p>
                ) : (
                    <div className="overflow-x-auto">
                        <table className="w-full text-left text-sm">
                            <thead className="border-b border-[#e3e3e0] text-[#706f6c] dark:border-[#3E3E3A]">
                                <tr>
                                    <th className="py-2 pr-4 font-medium">Key</th>
                                    <th className="py-2 pr-4 font-medium">Customer</th>
                                    <th className="py-2 pr-4 font-medium">Product</th>
                                    <th className="py-2 pr-4 font-medium">Status</th>
                                    <th className="py-2 pr-4 font-medium">Expires</th>
                                    <th className="py-2 font-medium">Sites</th>
                                </tr>
                            </thead>
                            <tbody>
                                {licenses.data.map((license) => (
                                    <tr key={license.id} className="border-b border-[#e3e3e0] dark:border-[#3E3E3A]">
                                        <td className="py-2 pr-4 font-mono">{license.key}</td>
                                        <td className="py-2 pr-4">{license.customer}</td>
                                        <td className="py-2 pr-4">{license.product}</td>
                                        <td className="py-2 pr-4 capitalize">{license.status}</td>
                                        <td className="py-2 pr-4">{license.expiresOn ?? 'Lifetime'}</td>
                                        <td className="py-2">{license.siteLimit}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}

                <Pagination links={licenses.links} />
            </div>
        </>
    );
}
