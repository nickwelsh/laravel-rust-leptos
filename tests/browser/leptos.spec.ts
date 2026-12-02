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
    await page.getByLabel('Ada Lovelace', { exact: true }).click();
    await page.getByRole('button', { name: 'Log out' }).click();
    await expect(page.getByRole('link', { name: 'Register', exact: true })).toBeVisible();
}
async function login(page: Page, email: string, password: string) {
    await page.goto('/login');
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Log in', exact: true }).click();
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
    await expect(page.getByRole('heading', { name: "Let's get started" })).toBeVisible();
    await page.getByRole('link', { name: 'Register', exact: true }).click();
    await register(page, email, 'Ada Lovelace', password);
    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeAttached();
    await page.screenshot({ path: testInfo.outputPath('dashboard.png') });
    await page.goto('/settings/teams');
    await page.getByRole('button', { name: 'New team' }).click();
    await page.getByLabel('Team name').fill('Research');
    await page.getByRole('button', { name: 'Create team' }).click();
    await expect(page.getByLabel('Team name')).toHaveValue('Research');
    const invitee = 'member-' + randomUUID() + '@example.test';
    await page.getByRole('button', { name: 'Invite member' }).click();
    await page.getByLabel('Email address').fill(invitee);
    await page.getByRole('button', { name: 'Send invitation' }).click();
    await expect(page.getByRole('heading', { name: 'Pending invitations' })).toBeVisible();
    const guest = await browser.newPage({ baseURL: 'http://localhost:8126' });
    try {
        await followMail(guest, invitee, '/login');
        await expect(guest.getByText('Team invitation', { exact: true })).toBeVisible();
        await guest.getByRole('link', { name: 'Sign up' }).click();
        await expect(guest.getByText('Team invitation', { exact: true })).toBeVisible();
        await register(guest, invitee, 'Grace Hopper', password);
        await guest.getByRole('dialog').getByRole('button', { name: 'Accept' }).click();
        await expect(guest).toHaveURL(/research-[^/]+\/dashboard$/);
        await expect(guest.getByLabel('Research', { exact: true })).toBeVisible();
        await guest.getByLabel('Grace Hopper', { exact: true }).click();
        await guest.getByRole('button', { name: 'Log out' }).click();
        await expect(guest.getByRole('link', { name: 'Register', exact: true })).toBeVisible();
        await guest.goto('/forgot-password');
        await guest.getByLabel('Email address').fill(invitee);
        await guest.getByRole('button', { name: 'Email password reset link' }).click();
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
    await page.getByRole('button', { name: 'Dark', exact: true }).click();
    await page.reload();
    await expect(page.locator('html')).toHaveClass(/dark/);
    await page.getByRole('button', { name: 'Light', exact: true }).click();
    await page.getByRole('link', { name: 'Security', exact: true }).click();
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Confirm password', exact: true }).click();
    await page.getByRole('button', { name: 'Add passkey', exact: true }).click();
    await page.getByLabel('Passkey name').fill('Chromium');
    await page.getByRole('button', { name: 'Register passkey' }).click();
    await expect(page.getByText('Chromium', { exact: true })).toBeVisible();
    await page.goto('/user/confirm-password');
    await page.getByRole('button', { name: 'Confirm with passkey' }).click();
    await expect(page.getByRole('heading', { name: 'Passkeys', exact: true })).toBeVisible();
    await logout(page);
    await page.goto('/login');
    await page.screenshot({ path: testInfo.outputPath('login.png') });
    await page.getByRole('button', { name: 'Sign in with a passkey' }).click();
    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeAttached();
    await page.goto('/settings/security');
    await expect(page.getByRole('heading', { name: 'Two-factor authentication' })).toBeVisible();
    await page.getByRole('button', { name: 'Enable 2FA' }).click();
    await expect(page.getByAltText('Authenticator setup QR code')).toBeVisible();
    const setupKey = await page.locator('code').innerText();
    await page.getByRole('button', { name: 'Continue', exact: true }).click();
    await page.getByLabel('Authentication code').fill(totp(setupKey));
    await page.getByRole('button', { name: 'Confirm', exact: true }).click();
    await page.getByRole('button', { name: 'View recovery codes' }).click();
    const codes = page.locator('main ul li');
    await expect(codes).toHaveCount(8);
    const [first, second] = await codes.allTextContents();
    for (let attempt = 0; attempt < 2; attempt++) {
        await logout(page);
        await login(page, email, password);
        await expect(page).toHaveURL(/two-factor-challenge$/);
        await page.getByRole('button', { name: 'Use a recovery code' }).click();
        await page.getByLabel('Recovery code').fill(first);
        await page.getByRole('button', { name: 'Continue', exact: true }).click();
        if (attempt === 1) {
            await expect(page.getByText('Enter a valid recovery code.')).toBeVisible();
            await page.getByLabel('Recovery code').fill(second);
            await page.getByRole('button', { name: 'Continue', exact: true }).click();
        }
        await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeAttached();
    }
    await logout(page);
    await login(page, email, password);
    await page.getByLabel('Authentication code').fill(totp(setupKey, 1));
    await page.getByRole('button', { name: 'Continue', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Dashboard' })).toBeAttached();
    await page.goto('/settings/security');
    await page.getByRole('button', { name: 'Disable 2FA' }).click();
    await expect(page.getByRole('button', { name: 'Enable 2FA' })).toBeVisible();
    expect(errors).toEqual([]);
});
test('the registration and reset forms fit on a phone', async ({ page }, info) => {
    await page.setViewportSize({ width: 375, height: 812 });
    await page.goto('/login');
    await expect(page.getByRole('button', { name: 'Log in', exact: true })).toBeInViewport();
    await page.screenshot({ path: info.outputPath('login-mobile.png') });
    await page.getByRole('link', { name: 'Forgot your password?' }).click();
    await expect(page.getByLabel('Email address')).toBeVisible();
    await page.goto('/register');
    await expect(page.getByRole('button', { name: 'Create account' })).toBeInViewport();
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(375);
});
