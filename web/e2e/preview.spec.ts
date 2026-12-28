import { type Page } from '@playwright/test';
import { expect, openArticle, openMonth, openStory, test } from './page';

/** Answers for Wikipedia, which no test may ask, and remembers which summaries were asked for. */
async function wikipedia(page: Page) {
    const asked: string[] = [];
    await page.route(/^https:\/\/([a-z]+\.)?wiki[mp]edia\.org\//, async (route) => {
        const [, title] =
            route
                .request()
                .url()
                .match(/\/page\/summary\/([^?]+)/) ?? [];
        if (title) {
            asked.push(decodeURIComponent(title));
            const text = '<p>A small animal that likes to sleep.</p>';
            const titles = { canonical: decodeURIComponent(title) };
            await route.fulfill({ json: { type: 'standard', titles, extract_html: text, dir: 'ltr' }, headers: CORS });
        } else if (route.request().url().includes('/media-list/')) {
            await route.fulfill({ json: { items: [] }, headers: CORS });
        } else {
            await route.abort();
        }
    });
    return asked;
}
const CORS = { 'access-control-allow-origin': '*' };

async function article(page: Page) {
    await openMonth(page);
    await openStory(page);
    await openArticle(page);
}

test('resting on an article shows a preview from Wikipedia, passing over it does not', async ({ page }) => {
    const asked = await wikipedia(page);
    // What the server's Content-Security-Policy forbids is only said in the console.
    const forbidden: string[] = [];
    page.on('console', (message) => /Content Security Policy/i.test(message.text()) && forbidden.push(message.text()));
    await article(page);
    // Measured before, because a slow browser would need longer to find each title than a pointer may rest on it.
    const boxes = await page
        .locator('main a.title')
        .evaluateAll((all) => all.slice(1, 5).map((title) => title.getBoundingClientRect().toJSON()));
    expect(boxes).toHaveLength(4);
    for (const { x, y, width, height } of boxes) {
        await page.mouse.move(x + width / 2, y + height / 2);
    }
    await page.mouse.move(700, 5);

    // The titles passed over would have been asked for before the one rested on.
    const outside = page.getByRole('link', { name: /^(Owl|Pig) out.* on Wikipedia$/ }).first();
    await outside.hover();
    const card = page.locator('.wp-popup');
    await expect(card).toContainText('A small animal that likes to sleep.');
    expect(asked).toEqual([(await outside.getAttribute('aria-label'))!.replace(' on Wikipedia', '')]);
    const box = (await card.boundingBox())!;
    const { width, height } = page.viewportSize()!;
    expect(box.x).toBeGreaterThanOrEqual(0);
    expect(box.y).toBeGreaterThanOrEqual(0);
    expect(box.x + box.width).toBeLessThanOrEqual(width);
    expect(box.y + box.height).toBeLessThanOrEqual(height);
    await page.screenshot({ path: 'storage/browser/preview/article.png' });

    // The preview goes away with the article.
    await page.keyboard.press('Escape');
    await expect(page).toHaveURL(/2026-11\/[^/]+$/);
    await expect(card).toBeHidden();
    expect(forbidden).toEqual([]);
});

test.describe('on a wide touch screen', () => {
    // Wide enough for a preview, so only the missing pointer can be the reason that there is none.
    test.use({ viewport: { width: 1024, height: 768 }, hasTouch: true, isMobile: true });

    test('without a pointer that can rest there is no preview', async ({ page }) => {
        const asked = await wikipedia(page);
        const component: string[] = [];
        page.on('request', (request) => /wikipedia-preview/.test(request.url()) && component.push(request.url()));
        // A clock the test moves, so that the moment a preview would start is certain.
        await page.clock.install();
        await article(page);
        await page.locator('main a.title').first().dispatchEvent('pointermove');
        await page.clock.runFor(REST);
        // Asked after the moment a preview would have started, so a request for it would already have been seen.
        await page.evaluate(() => fetch('/up'));
        expect(component).toEqual([]);
        expect(asked).toEqual([]);
        await expect(page.locator('.wp-popup')).toHaveCount(0);
    });
});

/** How long a pointer must rest, as in preview.ts, with some to spare. */
const REST = 1000;
