import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import type { ComponentType } from 'react';

// The app's own pages, plus the pages of every module in modules/*. A module's page names start
// with the module's name, like licensing/admin/licenses/Index...
const pages = import.meta.glob<{ default: ComponentType }>([
    './pages/**/*.tsx',
    '../../modules/*/resources/js/pages/**/*.tsx',
]);

void createInertiaApp({
    serverHead: true,
    resolve: async (name) => {
        const page = pages[`./pages/${name}.tsx`] ?? modulePage(name);

        if (!page) {
            throw new Error(`Page not found: ${name}`);
        }

        return (await page()).default;
    },
    progress: {
        color: '#F53003',
    },
});

function modulePage(name: string) {
    const module = name.split('/')[0];

    return pages[`../../modules/${module}/resources/js/pages/${name}.tsx`];
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
