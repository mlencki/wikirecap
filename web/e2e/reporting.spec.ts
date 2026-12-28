// Not the test of page.ts, which fails on an error in the page: here the errors are made on purpose.
import { expect, test } from '@playwright/test';
import { MONTH } from './page';

// Without an address no part of the reporter is loaded: reporting.test.ts and error_reports.rs.
// A made-up project: the test answers for Sentry itself, so nothing leaves the computer.
const DSN = 'https://public@sentry.invalid/1';

test('an error in the page is sent once, without the query or anything about the reader', async ({ page, baseURL }) => {
    // The page as the server sends it when SENTRY_BROWSER_DSN is set.
    await page.route('**/en/2026-11?from=test', async (route) => {
        const answer = await route.fetch();
        const html = (await answer.text()).replace('<head>', `<head><meta name="sentry-dsn" content="${DSN}">`);
        const headers = answer.headers();
        const policy = headers['content-security-policy'].replace('connect-src', 'connect-src https://sentry.invalid');
        await route.fulfill({
            response: answer,
            body: html,
            headers: { ...headers, 'content-security-policy': policy },
        });
    });
    const sent: string[] = [];
    await page.route('https://sentry.invalid/**', async (route) => {
        sent.push(route.request().postData() ?? '');
        await route.fulfill({ status: 200, headers: { 'access-control-allow-origin': '*' }, body: '{}' });
    });
    const loaded = page.waitForResponse(/\/build\/assets\/sentry-.*\.js$/);
    await page.goto('/en/2026-11?from=test');
    await loaded;
    await expect.poll(() => page.evaluate(() => '__SENTRY__' in window)).toBe(true);

    await page.evaluate(() =>
        setTimeout(() => {
            throw new Error('The Café is closed');
        }),
    );

    await expect.poll(() => sent.length).toBe(1);
    // A second, different error: once it has arrived, a copy of the first would have arrived too.
    await page.evaluate(() =>
        setTimeout(() => {
            throw new Error('The Dog is out');
        }),
    );
    await expect.poll(() => sent.length).toBeGreaterThanOrEqual(2);
    expect(sent.filter((body) => body.includes('The Café is closed'))).toHaveLength(1);
    const event = JSON.parse(sent[0].split('\n')[2]);
    expect(event.exception.values[0].value).toBe('The Café is closed');
    expect(event.request).toEqual({ url: new URL(MONTH, baseURL).href });
    expect(event.user).toBeUndefined();
    expect(sent[0]).not.toMatch(/from=test|User-Agent|ip_address|breadcrumbs/);
});

test('when the page cannot be drawn, the plain page is shown', async ({ page }) => {
    await page.route('**/build/assets/Month-*.js', (route) => route.abort());
    await page.goto(MONTH);
    await expect(page.locator('#plain').getByRole('heading', { level: 1 })).toBeVisible();
});
