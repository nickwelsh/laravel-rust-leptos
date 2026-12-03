import { expect, test, type Page } from '@playwright/test';
import { createHmac, randomUUID } from 'node:crypto';
import { readFileSync } from 'node:fs';

function mailLink(email: string, path: string) {
    const log = readFileSync('target/starter-browser-mail.log', 'utf8');
    for (const line of log.split('\n').reverse()) {
        if (!line.startsWith('{')) continue;
        const entry = JSON.parse(line);
        if (entry.target !== 'laravel::mail' || !JSON.stringify(entry.fields?.to ?? []).includes(email)) continue;
        const body = String(entry.fields.text ?? '') + ' ' + String(entry.fields.html ?? '');
        const links = body.match(/http:\/\/localhost:8126\/[^\s<>"\\)]+/g) ?? [];
        const link = links.find((value) => new URL(value).pathname.startsWith(path));
        if (link) return link.replaceAll('&amp;', '&');
    }
}
async function followMail(page: Page, email: string, path: string) {
    await expect.poll(() => mailLink(email, path)).toBeTruthy();
    await page.goto(mailLink(email, path)!);
}
async function register(page: Page, email: string, name: string, password: string) {
    await page.getByLabel('Name', { exact: true }).fill(name);
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByLabel('Confirm password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Create account' }).click();
    await expect(page.getByRole('heading', { name: 'Email verification' })).toBeVisible();
    await followMail(page, email, '/verify-email/');
}
function totp(secret: string, offsetSteps = 0) {
    const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
    const bits = secret
        .split('')
        .map((c) => alphabet.indexOf(c).toString(2).padStart(5, '0'))
        .join('');
    const bytes = Buffer.from(bits.match(/.{8}/g)!.map((chunk) => parseInt(chunk, 2)));
    const counter = Buffer.alloc(8);
    counter.writeBigUInt64BE(BigInt(Math.floor(Date.now() / 30000) + offsetSteps));
    const mac = createHmac('sha1', bytes).update(counter).digest();
    const offset = mac[mac.length - 1] & 15;
    return String((mac.readUInt32BE(offset) & 0x7fffffff) % 1000000).padStart(6, '0');
}
async function logout(page: Page) {
    await page.getByRole('button', { name: 'Ada Lovelace', exact: true }).click();
    await page.getByRole('menuitem', { name: 'Log out' }).click();
    await expect(page).toHaveURL('/');
    await expect(page.getByRole('button', { name: 'Register', exact: true })).toBeVisible();
}
async function login(page: Page, email: string, password: string) {
    await page.goto('/login');
    const dialog = page.getByRole('dialog', { name: 'Log in to your account' });
    await dialog.getByLabel('Email address').fill(email);
    await dialog.getByLabel('Password', { exact: true }).fill(password);
    await dialog.getByRole('button', { name: 'Log in', exact: true }).click();
}
test('register, verify, manage teams, change appearance and sign in with a passkey', async ({
    page,
    context,
    browser,
}, testInfo) => {
    test.setTimeout(90000);
    const errors: string[] = [];
    page.on('pageerror', (error) => errors.push(error.message));
    const email = 'starter-' + randomUUID() + '@example.test';
    const password = 'a private starter kit password';
    const cdp = await context.newCDPSession(page);
    await cdp.send('WebAuthn.enable');
    await cdp.send('WebAuthn.addVirtualAuthenticator', {
        options: {
            protocol: 'ctap2',
            transport: 'internal',
            hasResidentKey: true,
            hasUserVerification: true,
            isUserVerified: true,
            automaticPresenceSimulation: true,
        },
    });
    await page.goto('/');
    await page.getByRole('button', { name: 'Register', exact: true }).click();
    await register(page, email, 'Ada Lovelace', password);
    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeAttached();
    await page.screenshot({ path: testInfo.outputPath('dashboard.png') });
    const account = page.getByRole('button', { name: 'Ada Lovelace', exact: true });
    const settings = page.getByRole('menuitem', { name: 'Settings' });
    const signOut = page.getByRole('menuitem', { name: 'Log out' });
    await account.press('ArrowDown');
    await expect(settings).toBeFocused();
    await expect(settings).toHaveAttribute('href', '/settings/profile');
    await settings.press('ArrowDown');
    await expect(signOut).toBeFocused();
    await signOut.press('s');
    await expect(settings).toBeFocused();
    await settings.press('Escape');
    await expect(account).toBeFocused();
    await expect(account).toHaveAttribute('aria-expanded', 'false');
    await account.press('ArrowUp');
    await expect(signOut).toBeFocused();
    await page.locator('main').click({ position: { x: 10, y: 10 } });
    await expect(signOut).toBeHidden();
    const viewport = page.viewportSize()!;
    await page.setViewportSize({ width: 375, height: 812 });
    const toggleSidebar = page.getByRole('button', { name: 'Toggle sidebar' });
    await toggleSidebar.click();
    const sidebar = page.getByRole('dialog', { name: 'Sidebar', exact: true });
    await expect(sidebar).toBeVisible();
    await account.press('Enter');
    await expect(settings).toBeFocused();
    await settings.press('Escape');
    await expect(account).toBeFocused();
    await expect(sidebar).toBeVisible();
    await account.press('Escape');
    await expect(sidebar).toBeHidden();
    await expect(toggleSidebar).toBeFocused();
    await page.setViewportSize(viewport);
    await expect(account).toBeVisible();
    const desktopSidebar = page.getByRole('complementary', { name: 'Sidebar', exact: true });
    const finishedWidths = await desktopSidebar.evaluateHandle((el) => {
        const widths: number[] = [];
        el.addEventListener('transitionend', (event) => {
            if (event.target === el && (event as TransitionEvent).propertyName === 'width') {
                widths.push(el.getBoundingClientRect().width);
            }
        });
        return widths;
    });
    await toggleSidebar.click();
    await expect(toggleSidebar).toHaveAttribute('aria-expanded', 'false');
    await expect.poll(() => finishedWidths.jsonValue()).toEqual([56]);
    await expect(page.getByRole('link', { name: 'Dashboard' })).toBeVisible();
    await toggleSidebar.click();
    await expect(toggleSidebar).toHaveAttribute('aria-expanded', 'true');
    await expect.poll(() => finishedWidths.jsonValue()).toEqual([56, 256]);
    await page.goto('/settings/teams');
    const newTeam = page.getByRole('button', { name: 'New team' });
    await newTeam.click();
    const teamDialog = page.getByRole('dialog');
    const exitMotion = await teamDialog.evaluateHandle(async (el) => {
        await Promise.all(el.getAnimations().map((a) => a.finished));
        const frames: Record<string, unknown[]> = {};
        el.addEventListener(
            'transitionstart',
            (event) => {
                if (event.target !== el || !el.matches(':modal')) return;
                for (const animation of el.getAnimations()) {
                    if (animation instanceof CSSTransition && animation.effect instanceof KeyframeEffect) {
                        const property = animation.transitionProperty;
                        frames[property] = animation.effect.getKeyframes().map((f) => f[property]);
                    }
                }
            },
            { once: true },
        );
        return frames;
    });
    await teamDialog.press('Escape');
    await expect(newTeam).toBeFocused();
    expect(await exitMotion.jsonValue()).toMatchObject({ opacity: ['1', '0'], transform: ['none', 'translateY(10%)'] });
    await newTeam.press('Enter');
    await page.getByLabel('Team name').fill('Research');
    await page.getByRole('button', { name: 'Create team' }).click();
    await expect(page.getByLabel('Team name')).toHaveValue('Research');
    const invitee = 'member-' + randomUUID() + '@example.test';
    await page.getByRole('button', { name: 'Invite member' }).click();
    const inviteDialog = page.getByRole('dialog', { name: 'Invite team member' });
    const inviteFooter = inviteDialog.locator('[data-slot="dialog-footer"]');
    const sendInvitation = inviteFooter.getByRole('button', { name: 'Send invitation' });
    await expect(inviteDialog.getByRole('heading')).toBeFocused();
    await inviteDialog.evaluate(async (el) => {
        await Promise.all(el.getAnimations().map((a) => a.finished));
    });
    const desktopFrame = (await inviteDialog.boundingBox())!;
    expect(desktopFrame.width).toBe(496);
    expect(desktopFrame.x + desktopFrame.width / 2).toBeCloseTo(viewport.width / 2);
    expect(desktopFrame.y).toBeLessThanOrEqual(80);
    await expect(sendInvitation).toBeInViewport();
    await page.screenshot({ path: testInfo.outputPath('dialog-form-desktop.png'), animations: 'disabled' });
    await page.setViewportSize({ width: 393, height: 852 });
    await expect.poll(() => inviteDialog.boundingBox()).toEqual({ x: 0, y: 0, width: 393, height: 852 });
    const mobileFooter = (await inviteFooter.boundingBox())!;
    expect(mobileFooter.y + mobileFooter.height).toBe(852);
    expect((await sendInvitation.boundingBox())!.width).toBe(393 - 32);
    await page.screenshot({ path: testInfo.outputPath('dialog-form-mobile.png'), animations: 'disabled' });
    await page.setViewportSize({ width: 393, height: 280 });
    const role = page.getByRole('combobox', { name: 'Role' });
    const body = inviteDialog.locator('[data-slot="dialog-body"]');
    await role.scrollIntoViewIfNeeded();
    expect(await body.evaluate((el) => el.scrollTop)).toBeGreaterThan(0);
    await expect(inviteDialog.getByRole('heading')).toBeInViewport();
    await expect(sendInvitation).toBeInViewport();
    await page.setViewportSize(viewport);
    await role.press('ArrowDown');
    const roles = page.getByRole('listbox', { name: 'Role' });
    await expect(roles).toBeFocused();
    await roles.press('Escape');
    await expect(role).toBeFocused();
    await expect(page.getByRole('dialog')).toBeVisible();
    await role.press('Space');
    await expect(roles).toBeFocused();
    await roles.press('End');
    await roles.press('Enter');
    await expect(role).toHaveText('Admin');
    await expect(role).toBeFocused();
    expect(await role.evaluate((el) => new FormData(el.closest('form')!).get('role'))).toBe('admin');
    await role.evaluate((el) => el.closest('form')!.reset());
    await expect(role).toHaveText('Member');
    await role.press('ArrowDown');
    await expect(roles).toBeFocused();
    await roles.press('Tab');
    await expect(roles).toBeHidden();
    await expect(page.getByRole('button', { name: 'Send invitation' })).toBeFocused();
    await page.getByLabel('Email address').fill(invitee);
    await sendInvitation.click();
    await expect(page.getByRole('heading', { name: 'Pending invitations' })).toBeVisible();
    const guest = await browser.newPage({ baseURL: 'http://localhost:8126' });
    try {
        await followMail(guest, invitee, '/login');
        await expect(guest.getByText('Team invitation', { exact: true })).toBeVisible();
        await guest.getByRole('button', { name: 'Sign up' }).click();
        await expect(guest.getByText('Team invitation', { exact: true })).toBeVisible();
        await register(guest, invitee, 'Grace Hopper', password);
        const invitations = guest.getByRole('dialog', { name: 'Team invitations' });
        await expect(invitations).toBeVisible();
        await guest.screenshot({ path: testInfo.outputPath('dialog-list-desktop.png'), animations: 'disabled' });
        await guest.setViewportSize({ width: 393, height: 852 });
        await expect.poll(() => invitations.boundingBox()).toEqual({ x: 0, y: 0, width: 393, height: 852 });
        await expect(invitations.getByRole('button', { name: 'Done' })).toBeInViewport();
        await guest.screenshot({ path: testInfo.outputPath('dialog-list-mobile.png'), animations: 'disabled' });
        await invitations.getByRole('button', { name: 'Accept' }).click();
        await guest.setViewportSize(viewport);
        await expect(guest).toHaveURL(/research-[^/]+\/dashboard$/);
        await expect(guest.getByRole('button', { name: 'Research', exact: true })).toBeVisible();
        await guest.getByRole('button', { name: 'Grace Hopper', exact: true }).click();
        await guest.getByRole('menuitem', { name: 'Log out' }).click();
        await expect(guest).toHaveURL('/');
        await expect(guest.getByRole('button', { name: 'Register', exact: true })).toBeVisible();
        await guest.getByRole('button', { name: 'Log in', exact: true }).click();
        await guest.getByRole('button', { name: 'Forgot your password?' }).click();
        const forgot = guest.getByRole('dialog', { name: 'Forgot password' });
        await expect(forgot).toBeVisible();
        await guest.screenshot({ path: testInfo.outputPath('forgot-password-dialog.png'), animations: 'disabled' });
        await forgot.getByLabel('Email address').fill(invitee);
        await guest.getByRole('button', { name: 'Email password reset link' }).click();
        await expect(forgot.getByRole('status')).toContainText("we've sent it a reset link");
        await followMail(guest, invitee, '/reset-password/');
        await guest.getByLabel('Password', { exact: true }).fill('separate reset password');
        await guest.getByLabel('Confirm password').fill('separate reset password');
        await guest.getByRole('button', { name: 'Reset password' }).click();
        await expect(guest).toHaveURL(/login$/);
        await login(guest, invitee, 'separate reset password');
        await expect(guest.getByRole('heading', { name: 'Dashboard' })).toBeAttached();
    } finally {
        await guest.close();
    }
    await page.getByRole('link', { name: 'Appearance', exact: true }).click();
    const appearance = page.getByRole('group', { name: 'Appearance' });
    const selected = appearance.getByRole('button', { pressed: true });
    const root = page.locator('html');
    await expect(selected).toHaveText('System');
    await expect(selected).toHaveCSS('background-color', 'rgb(255, 255, 255)');
    await page.getByRole('button', { name: 'Dark', exact: true }).click();
    await expect(selected).toHaveText('Dark');
    await page.reload();
    await expect(root).toHaveCSS('color-scheme', 'dark');
    await expect(selected).toHaveText('Dark');
    await expect(selected).not.toHaveCSS('background-color', 'rgba(0, 0, 0, 0)');
    await expect(appearance.getByRole('button', { pressed: false })).toHaveCount(2);
    await page.getByRole('link', { name: 'Profile', exact: true }).click();
    const deleteAccount = page.getByRole('button', { name: 'Delete account', exact: true });
    await deleteAccount.click();
    const confirmation = page.getByRole('dialog', { name: 'Are you sure you want to delete your account?' });
    await expect(confirmation).toBeVisible();
    await page.screenshot({ path: testInfo.outputPath('dialog-confirm-dark.png'), animations: 'disabled' });
    await confirmation.getByRole('button', { name: 'Cancel' }).click();
    await expect(confirmation).toBeHidden();
    await expect(deleteAccount).toBeFocused();
    await page.getByRole('link', { name: 'Appearance', exact: true }).click();
    await page.getByRole('button', { name: 'System', exact: true }).click();
    await expect(root).toHaveCSS('color-scheme', 'light');
    await page.emulateMedia({ colorScheme: 'dark' });
    await expect(root).toHaveCSS('color-scheme', 'dark');
    await page.getByRole('button', { name: 'Light', exact: true }).click();
    await expect(selected).toHaveText('Light');
    await expect(root).toHaveCSS('color-scheme', 'light');
    await expect(selected).toHaveCSS('background-color', 'rgb(255, 255, 255)');
    await page.getByRole('link', { name: 'Security', exact: true }).click();
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Confirm password', exact: true }).click();
    await page.getByRole('button', { name: 'Add passkey', exact: true }).scrollIntoViewIfNeeded();
    expect(await page.evaluate(() => window.scrollY)).toBeGreaterThan(0);
    expect((await desktopSidebar.boundingBox())?.y).toBe(0);
    await expect(account).toBeInViewport();
    await page.getByRole('button', { name: 'Add passkey', exact: true }).click();
    await page.getByLabel('Passkey name').fill('Chromium');
    await page.getByRole('button', { name: 'Register passkey' }).click();
    await expect(page.getByText('Chromium', { exact: true })).toBeVisible();
    await page.goto('/user/confirm-password');
    await page.getByRole('button', { name: 'Confirm with passkey' }).click();
    await expect(page.getByRole('heading', { name: 'Passkeys', exact: true })).toBeVisible();
    await logout(page);
    await expect(root).toHaveCSS('color-scheme', 'dark');
    await page.goto('/login');
    await expect(page.getByRole('dialog', { name: 'Log in to your account' })).toBeVisible();
    await page.screenshot({ path: testInfo.outputPath('login.png'), animations: 'disabled' });
    await page.getByRole('button', { name: 'Sign in with a passkey' }).click();
    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeAttached();
    await expect(root).toHaveCSS('color-scheme', 'light');
    await page.goto('/settings/security');
    await expect(page.getByRole('heading', { name: 'Two-factor authentication' })).toBeVisible();
    await page.getByRole('button', { name: 'Enable 2FA' }).click();
    await expect(page.getByAltText('Authenticator setup QR code')).toBeVisible();
    const setupKey = await page.locator('code').innerText();
    await page.getByRole('button', { name: 'Continue', exact: true }).click();
    await page.getByRole('textbox', { name: 'Authentication code', exact: true }).fill(totp(setupKey));
    await page.getByRole('button', { name: 'Confirm', exact: true }).click();
    await page.getByRole('button', { name: 'View recovery codes' }).click();
    const codes = page.locator('main ul li');
    await expect(codes).toHaveCount(8);
    const [first, second] = await codes.allTextContents();
    for (let attempt = 0; attempt < 2; attempt++) {
        await logout(page);
        await login(page, email, password);
        await expect(page).toHaveURL(/two-factor-challenge$/);
        await expect(page.locator('dialog:modal')).toHaveCount(2);
        await expect(page.getByRole('dialog', { name: 'Authentication code' })).toBeVisible();
        await page.getByRole('button', { name: 'Use a recovery code' }).click();
        await page.getByRole('textbox', { name: 'Recovery code', exact: true }).fill(first);
        await page.getByRole('button', { name: 'Continue', exact: true }).click();
        if (attempt === 1) {
            await expect(page.getByText('Enter a valid recovery code.')).toBeVisible();
            await page.getByRole('textbox', { name: 'Recovery code', exact: true }).fill(second);
            await page.getByRole('button', { name: 'Continue', exact: true }).click();
        }
        await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeAttached();
    }
    await logout(page);
    await login(page, email, password);
    const code = totp(setupKey, 1);
    await page.getByRole('textbox', { name: 'Authentication code', exact: true }).fill(code);
    await expect(page.getByText(code, { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Continue', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeAttached();
    await page.goto('/settings/security');
    await page.getByRole('button', { name: 'Disable 2FA' }).click();
    await expect(page.getByRole('button', { name: 'Enable 2FA' })).toBeVisible();
    expect(errors).toEqual([]);
});
test('guests follow system changes even with a legacy saved appearance', async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem('appearance', 'light'));
    await page.emulateMedia({ colorScheme: 'dark' });
    await page.goto('/');
    const welcome = page.getByRole('main');
    await expect(welcome).toHaveCSS('color-scheme', 'dark');
    const darkBackground = await welcome.evaluate((el) => getComputedStyle(el).backgroundColor);
    await page.emulateMedia({ colorScheme: 'light' });
    await expect(welcome).toHaveCSS('color-scheme', 'light');
    await expect(welcome).not.toHaveCSS('background-color', darkBackground);
});
test('showing and hiding the password preserves the typed value', async ({ page }) => {
    await page.goto('/login');
    const remember = page.getByRole('checkbox', { name: 'Remember me' });
    const rememberValue = () => remember.evaluate((el) => new FormData(el.closest('form')!).get('remember'));
    expect(await rememberValue()).toBeNull();
    await remember.press('Space');
    await expect(remember).toBeChecked();
    expect(await rememberValue()).toBe('true');
    const password = page.getByLabel('Password', { exact: true });
    await password.fill('a password to reveal');
    await page.getByRole('button', { name: 'Show password' }).click();
    await expect(password).toHaveAttribute('type', 'text');
    await page.getByRole('button', { name: 'Hide password' }).click();
    await expect(password).toHaveAttribute('type', 'password');
    await expect(password).toHaveValue('a password to reveal');
});
test('the registration and reset forms fit on a phone', async ({ page }, info) => {
    await page.setViewportSize({ width: 375, height: 812 });
    await page.goto('/login');
    const login = page.getByRole('dialog', { name: 'Log in to your account' });
    await expect(login.getByRole('button', { name: 'Log in', exact: true })).toBeInViewport();
    await page.screenshot({ path: info.outputPath('login-mobile.png'), animations: 'disabled' });
    await page.getByRole('button', { name: 'Forgot your password?' }).click();
    await expect(page.getByRole('dialog', { name: 'Forgot password' }).getByLabel('Email address')).toBeVisible();
    await page.goto('/register');
    await expect(page.getByRole('button', { name: 'Create account' })).toBeInViewport();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
});
