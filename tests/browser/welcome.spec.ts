import { expect, test } from '@playwright/test';

test.use({
    reducedMotion: 'reduce',
    viewport: { width: 800, height: 450 },
    launchOptions: {
        executablePath: process.env.CHROMIUM_PATH,
        args: [
            '--enable-unsafe-webgpu',
            '--enable-unsafe-swiftshader',
            '--use-angle=swiftshader',
            '--use-webgpu-adapter=swiftshader',
        ],
    },
});

test('welcome shows the original sky and footer without WebGPU', async ({ page }) => {
    await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', { value: undefined }));
    await page.setViewportSize({ width: 375, height: 812 });
    await page.goto('/');
    await expect(page.getByAltText('', { exact: true })).toBeVisible();
    await expect
        .poll(() => page.locator('main img[alt=""]').evaluate((el: HTMLImageElement) => el.naturalWidth))
        .toBeGreaterThan(0);
    await expect(page.getByRole('img', { name: 'Laravel' })).toHaveAttribute(
        'title',
        /^Laravel for Rust v\d+\.\d+\.\d+/,
    );
    const login = page.getByRole('button', { name: 'Log in', exact: true });
    await expect(login).toBeInViewport();
    await expect(page.getByRole('button', { name: 'Register' })).toBeInViewport();
    await login.click();
    const auth = page.locator('#welcome-auth');
    await expect(auth).toHaveAccessibleName('Log in to your account');
    const original = await auth.elementHandle();
    await auth.getByRole('button', { name: 'Sign up' }).click();
    await expect(page).toHaveURL('/register');
    await expect(auth).toHaveAccessibleName('Create an account');
    await auth.getByRole('button', { name: 'Log in', exact: true }).click();
    await expect(auth).toHaveAccessibleName('Log in to your account');
    expect(await original!.evaluate((el) => el === document.querySelector('dialog:modal'))).toBe(true);
    await auth.getByLabel('Email address').fill('reader@example.test');
    await auth.getByRole('button', { name: 'Forgot your password?' }).click();
    const forgot = page.getByRole('dialog', { name: 'Forgot password' });
    await expect(forgot).toBeVisible();
    await expect(page.locator('dialog:modal')).toHaveCount(2);
    await forgot.press('Escape');
    await expect(page).toHaveURL('/login');
    await expect(auth.getByLabel('Email address')).toHaveValue('reader@example.test');
    await expect(auth.getByRole('button', { name: 'Forgot your password?' })).toBeFocused();
    await auth.getByRole('button', { name: 'Close' }).click();
    await expect(page).toHaveURL('/');
    await expect(login).toBeFocused();
});

test('renders the terrain with the software adapter', async ({ page }, info) => {
    await page.goto('/');
    await expect(page.locator('main canvas')).toBeVisible();
    await expect(page.locator('main img[alt=""]')).toBeHidden();
    await page.screenshot({ path: info.outputPath('welcome-terrain.png') });
});

test('sign-in fades into registration inside the same dialog and displays validation errors', async ({ page }) => {
    await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', { value: undefined }));
    await page.emulateMedia({ reducedMotion: 'no-preference' });
    await page.goto('/login');
    const dialog = page.getByRole('dialog', { name: 'Log in to your account' });
    const completed = await dialog.locator('.auth-dialog-pane').evaluateHandle((pane) => {
        const opacities: number[] = [];
        pane.addEventListener('transitionend', (event) => {
            if (event.target === pane && (event as TransitionEvent).propertyName === 'opacity') {
                opacities.push(Number(getComputedStyle(pane).opacity));
            }
        });
        return opacities;
    });
    await dialog.getByRole('button', { name: 'Sign up' }).click();
    const register = page.getByRole('dialog', { name: 'Create an account' });
    await expect(page).toHaveURL('/register');
    await expect(register.getByRole('heading')).toBeFocused();
    await expect.poll(async () => (await completed.jsonValue()).slice(-2)).toEqual([0, 1]);
    await register.getByLabel('Name', { exact: true }).fill('Reader');
    await register.getByLabel('Email address').fill('reader@example.test');
    await register.getByLabel('Password', { exact: true }).fill('a long password');
    await register.getByLabel('Confirm password').fill('mismatched password');
    await register.getByRole('button', { name: 'Create account' }).click();
    await expect(register.getByRole('alert')).toBeVisible();
    await expect(register.getByLabel('Name', { exact: true })).toHaveValue('Reader');
    await register.getByRole('button', { name: 'Log in' }).click();
    await expect(page).toHaveURL('/login');
    await expect(dialog).toBeVisible();
    await expect(dialog.getByLabel('Password', { exact: true })).toHaveAttribute('aria-invalid', 'false');
});

test('auth dialogs enter with their fields and finish their reverse transition before dismissal', async ({ page }) => {
    await page.addInitScript(() => Object.defineProperty(navigator, 'gpu', { value: undefined }));
    await page.emulateMedia({ reducedMotion: 'no-preference' });
    await page.goto('/');
    const motion = await page.evaluateHandle(() => {
        const slides: unknown[] = [];
        const durations: number[] = [];
        document.addEventListener('transitionstart', (event) => {
            const dialog = event.target;
            if (!(dialog instanceof HTMLDialogElement) || event.pseudoElement || event.propertyName !== 'transform')
                return;
            const slide = dialog
                .getAnimations()
                .find((a) => a instanceof CSSTransition && a.transitionProperty === 'transform');
            const content = dialog.querySelector('.auth-dialog-pane, [data-slot="dialog-body"]');
            if (slide?.effect instanceof KeyframeEffect && content?.querySelector('input')?.getClientRects().length) {
                slides.push({
                    id: dialog.id,
                    path: slide.effect.getKeyframes().map((frame) => frame.transform),
                    contentOpacity: getComputedStyle(content).opacity,
                });
            }
        });
        function recordDuration(event: TransitionEvent) {
            if (
                event.target instanceof HTMLDialogElement &&
                !event.pseudoElement &&
                event.propertyName === 'transform'
            ) {
                durations.push(event.elapsedTime);
            }
        }
        document.addEventListener('transitionend', recordDuration);
        // Chromium cancels the transition when display flips to none on the final frame.
        document.addEventListener('transitioncancel', recordDuration);
        return { slides, durations };
    });
    const login = page.getByRole('button', { name: 'Log in', exact: true });
    await login.click();
    const primary = page.getByRole('dialog', { name: 'Log in to your account' });
    await primary.getByRole('button', { name: 'Forgot your password?' }).click();
    const nested = page.getByRole('dialog', { name: 'Forgot password' });
    await expect.poll(async () => (await motion.jsonValue()).durations.length).toBe(2);
    await nested.press('Escape');
    await expect(page).toHaveURL('/login');
    await primary.getByRole('button', { name: 'Close' }).click();
    await expect(page).toHaveURL('/');
    const { slides, durations } = await motion.jsonValue();
    const enter = ['translateY(10%)', 'none'];
    const exit = ['none', 'translateY(10%)'];
    expect(slides).toEqual([
        { id: 'welcome-auth', path: enter, contentOpacity: '1' },
        { id: 'welcome-auth-step', path: enter, contentOpacity: '1' },
        { id: 'welcome-auth-step', path: exit, contentOpacity: '1' },
        { id: 'welcome-auth', path: exit, contentOpacity: '1' },
    ]);
    expect(durations).toHaveLength(4);
    for (const seconds of durations) expect(seconds).toBeCloseTo(0.3, 1);
    await expect(login).toBeFocused();
});
