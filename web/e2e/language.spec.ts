import { expect, openMonth, openStory, settled, test } from './page';

// The interface is in English, the titles in the language of their Wikipedia, so screen readers say them right.
test('titles are marked with the language of their Wikipedia', async ({ page }) => {
    await page.goto('/pl/2026-11');
    await settled(page);
    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
    const titles = page.locator('main .title');
    expect(await titles.count()).toBeGreaterThan(0);
    for (const lang of await titles.evaluateAll((all) =>
        all.map((title) => title.closest('[lang]')?.getAttribute('lang')),
    )) {
        expect(lang).toBe('pl');
    }
    await openMonth(page);
    const english = await page
        .locator('main .title')
        .first()
        .evaluate((title) => title.closest('[lang]')?.getAttribute('lang'));
    expect(english).toBe('en');
});

test('titles inside sentences for screen readers are marked too', async ({ page }) => {
    await page.goto('/pl/2026-11');
    await settled(page);
    await openStory(page);
    await expect(page.locator('h1 [lang="pl"]')).toHaveCount(1);
    const ways = page.locator('main ul.sr-only li');
    expect(await ways.count()).toBeGreaterThan(0);
    await expect(ways.first().locator('[lang="pl"]')).toHaveCount(2);
});
