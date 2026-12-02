import { getInitialPageFromDOM, router, shouldIntercept, type Page } from '@inertiajs/core';

interface MountedPage {
    update(props: Page['props']): void;
    free(): void;
}

interface WasmPages {
    default(): Promise<unknown>;
    mount(root: HTMLElement, name: string, props: Page['props'], actions: typeof navigation): MountedPage;
}

const navigation = {
    get(url: string, replace: boolean) {
        router.visit(url, { preserveState: true, preserveScroll: true, replace });
    },
    visit(event: MouseEvent, url: string) {
        if (shouldIntercept(event)) {
            event.preventDefault();
            router.visit(url);
        }
    },
    submit(method: 'post' | 'put' | 'patch' | 'delete', url: string, data: FormData, finished: (ok: boolean) => void) {
        let succeeded = false;
        router.visit(url, {
            method,
            data,
            preserveState: true,
            preserveScroll: true,
            onSuccess: () => {
                succeeded = true;
            },
            onFinish: () => finished(succeeded),
        });
    },
};

export async function createInertiaApp(pages: WasmPages) {
    const root = document.getElementById('app');
    const initialPage = getInitialPageFromDOM<Page>('app');
    if (!root || !initialPage) throw new Error('Missing the initial Inertia page');

    await pages.default();
    let current: { component: string; view: MountedPage } | undefined;
    router.init<string>({
        initialPage,
        resolveComponent: (name) => name,
        swapComponent: ({ component, page, preserveState }) => {
            if (preserveState && current?.component === component) {
                current.view.update(page.props);
            } else {
                const view = pages.mount(root, component, page.props, navigation);
                current?.view.free();
                current = { component, view };
            }
            return Promise.resolve();
        },
    });
}
