import { router } from '@inertiajs/core';
import { browserSupportsWebAuthn, startAuthentication, startRegistration } from '@simplewebauthn/browser';

async function request<T>(path: string, body?: unknown): Promise<T> {
    const token = document.cookie
        .split('; ')
        .find((c) => c.startsWith('XSRF-TOKEN='))
        ?.slice(11);
    const response = await fetch(path, {
        method: body === undefined ? 'GET' : 'POST',
        credentials: 'same-origin',
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
            'X-XSRF-TOKEN': decodeURIComponent(token ?? ''),
        },
        body: body === undefined ? undefined : JSON.stringify(body),
    });
    const result = await response.json();
    if (!response.ok)
        throw new Error(Object.values(result.errors ?? {}).flat()[0] ?? result.message ?? 'Please try again.');
    return result as T;
}

const media = matchMedia('(prefers-color-scheme: dark)');
function appearance() {
    try {
        return localStorage.getItem('appearance') ?? 'system';
    } catch {
        return 'system';
    }
}
function apply(mode: string) {
    document.documentElement.classList.toggle('dark', mode === 'dark' || (mode === 'system' && media.matches));
}
media.addEventListener('change', () => apply(appearance()));
document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape')
        document.querySelectorAll('details.starter-menu[open]').forEach((menu) => menu.removeAttribute('open'));
});
document.addEventListener('click', (event) => {
    document.querySelectorAll('details.starter-menu[open]').forEach((menu) => {
        if (event.target instanceof Element && (!menu.contains(event.target) || event.target.closest('a,button')))
            menu.removeAttribute('open');
    });
});

Object.assign(window, {
    starterKit: {
        async closeDialog(dialog: HTMLDialogElement) {
            if (!dialog.open || dialog.hasAttribute('data-closing')) return;
            // Keep the native modal and its backdrop painted until the exit finishes.
            dialog.setAttribute('data-closing', '');
            await Promise.allSettled(dialog.getAnimations().map((animation) => animation.finished));
            dialog.close();
            dialog.removeAttribute('data-closing');
        },
        async renderWelcomeTerrain(canvas: HTMLCanvasElement, signal: AbortSignal) {
            const { renderTerrain } = await import('./welcome/terrain');
            await renderTerrain(canvas, signal);
        },
        appearance,
        setAppearance(mode: string) {
            try {
                localStorage.setItem('appearance', mode);
            } catch {
                /* session-only appearance */
            }
            apply(mode);
        },
        passkeysSupported: browserSupportsWebAuthn,
        async usePasskey(name: string | undefined, confirm: boolean) {
            try {
                if (name !== undefined && name !== null) {
                    const options = await request<{
                        publicKey: Parameters<typeof startRegistration>[0]['optionsJSON'];
                    }>('/user/passkeys/options', {});
                    const credential = await startRegistration({ optionsJSON: options.publicKey });
                    await request('/user/passkeys', { name, credential });
                    router.reload();
                } else {
                    const path = confirm ? '/user/confirm-passkey' : '/passkeys/login';
                    const options = await request<{
                        publicKey: Parameters<typeof startAuthentication>[0]['optionsJSON'];
                    }>(path + '/options', {});
                    const credential = await startAuthentication({ optionsJSON: options.publicKey });
                    const { redirect } = await request<{ redirect: string }>(path, credential);
                    router.visit(redirect);
                }
            } catch (error) {
                throw error instanceof Error ? error.message : 'Passkey verification failed.';
            }
        },
        async recoveryCodes() {
            try {
                return await request<string[]>('/user/two-factor-recovery-codes');
            } catch (error) {
                throw error instanceof Error ? error.message : 'Could not load recovery codes.';
            }
        },
    },
});
