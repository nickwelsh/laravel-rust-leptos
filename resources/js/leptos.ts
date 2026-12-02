import '../css/app.css';
import './starter-kit';
import { router } from '@inertiajs/core';
import { createInertiaApp } from 'inertia-leptos';
import * as pages from '../leptos/pkg/app_pages';

void createInertiaApp(pages).catch((error: unknown) => {
    const root = document.getElementById('app');
    if (root) root.textContent = 'The application could not load. Please reload to try again.';
    console.error(error);
});
if (import.meta.env.DEV)
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
