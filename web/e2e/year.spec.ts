import { MONTH, SCREENS, askedAfter, expect, openMonth, openStopped, playUntil, settled, test } from './page';

const YEAR = '/en/2026';

test('a year is chosen where months are chosen, and leads back to them', { tag: '@basic' }, async ({ page }) => {
    await openMonth(page);
    await page.getByRole('button', { name: /^Month/ }).click();
    await page.getByRole('link', { name: 'The whole year 2026' }).click();
    await expect(page).toHaveURL(YEAR);
    await expect(page.getByRole('heading', { level: 1 })).toContainText('What people read on Wikipedia, 2026');
    await settled(page);
    // Two months of the year are published.
    await expect(page.locator('.timeline .when')).toHaveText('October to November');
    await page.getByRole('button', { name: /^Year/ }).click();
    await page.locator('#months').getByRole('link', { name: 'October 2026' }).click();
    await expect(page).toHaveURL('/en/2026-10');
});

test(
    'a year shows single titles, without those read by programs, and each leads to its best month',
    { tag: '@basic' },
    async ({ page }) => {
        await page.goto(YEAR);
        await settled(page);
        const titles = page.locator('main a.title');
        expect(await titles.count()).toBeGreaterThan(10);
        await expect(page.locator('main')).not.toContainText('Robot 9000');
        // Read most in October; it is in no story there.
        await expect(page.getByRole('link', { name: /^Zoo without a story/ })).toHaveAttribute('href', '/en/2026-10');
        const first = titles.first();
        const href = await first.getAttribute('href');
        expect(href).toMatch(/^\/en\/2026-1[01]\/.+/);
        await first.click();
        await expect(page).toHaveURL(href!);
    },
);

// On a narrow screen, where the names of the weeks could take room from the titles.
test('playing the year goes through its weeks and leaves the titles their room', async ({ page }) => {
    await page.setViewportSize(SCREENS['small phone']);
    await openStopped(page, YEAR);
    // Every frame while the weeks play.
    await page.evaluate(() => {
        const sizes = new Set<string>();
        Object.assign(window, { sizes });
        requestAnimationFrame(function look() {
            const { width, height } = document.querySelector('main')!.getBoundingClientRect();
            sizes.add(`${width}×${height}`);
            requestAnimationFrame(look);
        });
    });
    await page.getByRole('button', { name: 'Play the weeks' }).click();
    await expect(page.locator('.timeline .when')).toHaveText('Oct 1–7');
    // October and November: one of the weeks is Oct 29 – Nov 4.
    await playUntil(page, 'Nov 26–30');
    await playUntil(page, 'October to November');
    const sizes = await page.evaluate(() => [...(window as unknown as { sizes: Set<string> }).sizes]);
    expect(sizes).toHaveLength(1);
});

test('arrows and keys lead to the years before and after', async ({ page }) => {
    await page.goto(YEAR);
    await settled(page);
    await page.keyboard.press('ArrowLeft');
    await expect(page.locator('.timeline .when')).toHaveText('December');
    await expect(page).toHaveURL('/en/2025');
    await settled(page);
    // 2025 is the first year.
    expect(await askedAfter(page, 'ArrowLeft')).toEqual([]);
    await page.keyboard.press('ArrowRight');
    await expect(page.locator('.timeline .when')).toHaveText('October to November');
    await expect(page).toHaveURL(YEAR);
    await page.getByRole('link', { name: '2025', exact: true }).click();
    await expect(page).toHaveURL('/en/2025');
});

test('a chosen day or week is forgotten on another page', { tag: '@basic' }, async ({ page }) => {
    // October has a 31st day, November has not.
    await page.goto('/en/2026-10');
    await settled(page);
    await page.getByRole('slider').fill('30');
    await expect(page.locator('.timeline .when')).toHaveText('October 31');
    await page.locator('header').getByRole('link', { name: 'November 2026' }).click();
    await expect(page).toHaveURL(MONTH);
    await expect(page.locator('.timeline .when')).toHaveText('The whole month');

    // The year has more steps than a month has titles to show them for.
    await page.goto(YEAR);
    await settled(page);
    await page.getByRole('slider').fill('8');
    await expect(page.locator('.timeline .when')).toHaveText('Nov 26–30');
    await page.getByRole('link', { name: /^Zoo without a story/ }).click();
    await expect(page).toHaveURL('/en/2026-10');
    await expect(page.locator('.timeline .when')).toHaveText('The whole month');
});
