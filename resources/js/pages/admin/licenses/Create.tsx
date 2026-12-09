import { Form, Head, Link } from '@inertiajs/react';

interface Choice {
    id: number;
    label: string;
}

interface Props {
    customers: Choice[];
    products: Choice[];
}

const fieldClass = 'rounded-sm border border-[#e3e3e0] px-3 py-2 dark:border-[#3E3E3A] dark:bg-transparent';

function FieldError({ message }: { message?: string }) {
    return message ? <p className="text-sm text-[#F53003]">{message}</p> : null;
}

export default function Create({ customers, products }: Props) {
    return (
        <>
            <Head title="New license" />

            <div className="min-h-screen bg-[#FDFDFC] p-6 text-[#1b1b18] lg:p-8 dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
                <header className="mb-8 flex items-center gap-4">
                    <Link href="/admin/licenses" className="text-sm text-[#706f6c] hover:underline">
                        Licenses
                    </Link>
                    <h1 className="text-lg font-medium">New license</h1>
                </header>

                <Form action="/admin/licenses" method="post" className="flex max-w-md flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-1 text-sm">
                                Customer
                                <select name="customer_id" defaultValue="" className={fieldClass}>
                                    <option value="">Choose a customer</option>
                                    {customers.map((customer) => (
                                        <option key={customer.id} value={customer.id}>
                                            {customer.label}
                                        </option>
                                    ))}
                                </select>
                                <FieldError message={errors.customer_id} />
                            </label>

                            <label className="flex flex-col gap-1 text-sm">
                                Product
                                <select name="product_id" defaultValue="" className={fieldClass}>
                                    <option value="">Choose a product</option>
                                    {products.map((product) => (
                                        <option key={product.id} value={product.id}>
                                            {product.label}
                                        </option>
                                    ))}
                                </select>
                                <FieldError message={errors.product_id} />
                            </label>

                            <label className="flex flex-col gap-1 text-sm">
                                Status
                                <select name="status" defaultValue="active" className={fieldClass}>
                                    <option value="active">Active</option>
                                    <option value="suspended">Suspended</option>
                                    <option value="expired">Expired</option>
                                    <option value="revoked">Revoked</option>
                                </select>
                                <FieldError message={errors.status} />
                            </label>

                            <label className="flex flex-col gap-1 text-sm">
                                Expires on (leave empty for lifetime)
                                <input type="date" name="expires_on" className={fieldClass} />
                                <FieldError message={errors.expires_on} />
                            </label>

                            <label className="flex flex-col gap-1 text-sm">
                                Site limit
                                <input
                                    type="number"
                                    name="site_limit"
                                    min={1}
                                    defaultValue={1}
                                    className={fieldClass}
                                />
                                <FieldError message={errors.site_limit} />
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="self-start rounded-sm bg-[#1b1b18] px-4 py-2 text-sm font-medium text-white disabled:opacity-50 dark:bg-[#eeeeec] dark:text-[#1C1C1A]"
                            >
                                {processing ? 'Creating...' : 'Create license'}
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </>
    );
}
