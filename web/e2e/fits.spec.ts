import { type Page } from '@playwright/test';
import { SMALLEST } from '../resources/js/layout';
import { SCREENS, expect, openArticle, openMonth, openStory, settled, test, titleBoxes } from './page';

async function check(page: Page, name: string, leastFilled: number) {
    const { width, height } = page.viewportSize()!;
    const scrolls = await page.evaluate(() => {
        window.scrollTo(50, 50);
        document.querySelector('.stage')!.scrollTo(50, 50);
        return [
            window.scrollX,
            window.scrollY,
            document.querySelector('.stage')!.scrollTop,
            document.querySelector('.stage')!.scrollLeft,
        ];
    });
    expect(scrolls, 'nothing scrolls').toEqual([0, 0, 0, 0]);

    const boxes = await titleBoxes(page);
    expect(boxes.length).toBeGreaterThan(0);
    // The sizes on the screen are rounded.
    expect(Math.min(...boxes.map(({ size }) => size)), 'smallest text').toBeGreaterThan(SMALLEST - 0.01);

    const fixed = await page.evaluate(() =>
        [...document.querySelectorAll('header > :not(.heading), .heading > *, footer > *')].map((element) => {
            const { left, top, right, bottom } = element.getBoundingClientRect();
            return { title: element.textContent!, left, top, right, bottom };
        }),
    );
    const all = [...boxes, ...fixed];
    // What does not fit is cut off, not scrolled to.
    const outside = all.filter((box) => box.left < 0 || box.top < 0 || box.right > width || box.bottom > height);
    expect(outside, 'outside the screen').toEqual([]);
    const overlaps = all.flatMap((a, i) =>
        all
            .slice(i + 1)
            .filter((b) => a.left < b.right - 1 && b.left < a.right - 1 && a.top < b.bottom - 1 && b.top < a.bottom - 1)
            .map((b) => `${a.title} / ${b.title}`),
    );
    expect(overlaps, 'overlaps').toEqual([]);

    const main = (await page.locator('main').boundingBox())!;
    const filled = boxes.reduce((sum, box) => sum + (box.right - box.left) * (box.bottom - box.top), 0);
    expect(filled / (main.width * main.height), 'part of the screen filled with titles').toBeGreaterThan(leastFilled);
    await page.screenshot({ path: `storage/browser/${test.info().project.name}/${name}.png` });
}

for (const [name, viewport] of Object.entries(SCREENS)) {
    test(`everything fits: ${name}`, async ({ page }) => {
        const errors: string[] = [];
        page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
        await page.setViewportSize(viewport);
        await openMonth(page);
        await check(page, `${name} month`, 0.25);
        await openStory(page);
        await check(page, `${name} story`, 0.15);
        await openArticle(page);
        // Most of this view is streams.
        await check(page, `${name} article`, 0.04);
        await page.goto('/en/2026');
        await settled(page);
        await check(page, `${name} year`, 0.25);
        expect(errors).toEqual([]);
    });
}

test('a new window size gives a new layout', async ({ page }) => {
    await openMonth(page);
    const places = async () =>
        (await titleBoxes(page)).map(({ left, top }) => `${Math.round(left)} ${Math.round(top)}`);
    const before = await places();
    await page.setViewportSize(SCREENS.phone);
    await expect.poll(places).not.toEqual(before);
    await settled(page);
    await check(page, 'after resize', 0.25);
});
