import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { reportErrors } from './reporting';

void createInertiaApp({
    serverHead: true,
    progress: {
        // The blue of links: the one colour of the site for what moves.
        color: '#3366cc',
    },
}).then(
    () => {
        // The plain page from the server, for programs that do not run scripts. Hidden from the start (app.html).
        document.getElementById('plain')?.remove();
        void reportErrors();
    },
    async (error: unknown) => {
        // Without the application the plain page is all there is to read.
        document.documentElement.classList.remove('js');
        // Thrown again only when somebody listens.
        await reportErrors();
        throw error;
    },
);

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
