import { Form } from '@inertiajs/react';

export function LogoutButton() {
    return (
        <Form action="/logout" method="post">
            {({ processing }) => (
                <button
                    type="submit"
                    disabled={processing}
                    className="rounded-sm border border-[#19140035] px-4 py-1.5 text-sm hover:border-[#1915014a] disabled:opacity-50 dark:border-[#3E3E3A] dark:hover:border-[#62605b]"
                >
                    Log out
                </button>
            )}
        </Form>
    );
}
