import { MONTH, expect, settled, test } from './page';

test.describe('without scripts', () => {
    test.use({ javaScriptEnabled: false });

    test('a month is a list longer than the screen, which scrolls', async ({ page }) => {
        await page.goto(MONTH);
        const plain = page.locator('#plain');
        await expect(plain.getByRole('link', { name: 'The whole year 2026' })).toHaveAttribute('href', '/en/2026');
        const end = plain.getByRole('link', { name: 'About this site' });
        await expect(end).not.toBeInViewport();
        await end.scrollIntoViewIfNeeded();
        await expect(end).toBeInViewport();
        await page.screenshot({
            path: 'storage/browser/plain/month.png',
            fullPage: true,
        });
    });

    test('a story and an article lead on as on the page', async ({ page }) => {
        await page.goto(MONTH);
        await page.locator('#plain ol > li > a').first().click();
        await expect(page).toHaveURL(/2026-11\/[^/]+$/);
        await expect(page.locator('#plain h1')).toContainText('November 2026: ');
        await page.locator('#plain ol').first().locator('a').nth(1).click();
        await expect(page).toHaveURL(/2026-11\/[^/]+\/[^/]+$/);
        await expect(page.locator('#plain')).toContainText('Where readers came from');
        await page.screenshot({
            path: 'storage/browser/plain/article.png',
            fullPage: true,
        });
    });
});

test('the about page says the same with and without scripts', async ({ browser, page }) => {
    const words = (text: string) => text.replace(/\s+/g, ' ').trim();
    const plain = await browser.newPage({ javaScriptEnabled: false });
    await plain.goto('/about');
    await plain.getByText('More about the data').click();
    const without = words(await plain.locator('#plain main').innerText());
    await plain.close();
    await page.goto('/about');
    await expect(page.locator('#plain')).toHaveCount(0);
    await page.getByText('More about the data').click();
    expect(words(await page.locator('main').innerText())).toBe(without);
});

test('the list never shows while the scripts load, and is gone once they run', async ({ page }) => {
    const held: (() => void)[] = [];
    let holding = true;
    await page.route('**/build/assets/*.js', (route) => {
        if (holding) {
            held.push(() => void route.continue());
        } else {
            void route.continue();
        }
    });
    await page.goto(MONTH, { waitUntil: 'commit' });
    await expect(page.locator('#plain h1')).toBeAttached();
    await expect(page.locator('#plain')).toBeHidden();
    // Nothing of it is drawn: the page is still white where the list would be.
    await expect(page.locator('body')).not.toContainText('views', { useInnerText: true });
    holding = false;
    for (const release of held) {
        release();
    }
    await expect(page.locator('#plain')).toHaveCount(0);
    await settled(page);
});
