import {
    MONTH,
    SCREENS,
    askedAfter,
    expect,
    openMonth,
    openStopped,
    playUntil,
    settled,
    test,
    titleBoxes,
} from './page';

test('a day changes the sizes of the titles, and the whole month brings them back', async ({ page }) => {
    await openMonth(page);
    const sizes = async () => (await titleBoxes(page)).map(({ title, size }) => [title, Math.round(size)].join(' '));
    const ofMonth = await sizes();
    await page.getByRole('slider', { name: 'Day' }).fill('3');
    await expect(page.locator('.when')).toHaveText('November 4');
    // Which titles grow or shrink on a day is tested in days.test.ts; here only that the day reaches the page.
    await expect.poll(sizes).not.toEqual(ofMonth);
    await page.locator('.when').click();
    await expect(page.locator('.when')).toHaveText('The whole month');
    await expect.poll(sizes).toEqual(ofMonth);
});

// The slider already stands there while the whole month is shown, so for the browser nothing changes.
test('the first day can be chosen by a click and by a key', async ({ page }) => {
    await openMonth(page);
    const slider = page.getByRole('slider', { name: 'Day' });
    await slider.click({ position: { x: 1, y: 10 } });
    await expect(page.locator('.when')).toHaveText('November 1');
    await page.locator('.when').click();
    await expect(page.locator('.when')).toHaveText('The whole month');
    await slider.press('Home');
    await expect(page.locator('.when')).toHaveText('November 1');
});

test(
    'playing the days can be paused, goes to the end of the month and back to the whole month',
    { tag: '@basic' },
    async ({ page }) => {
        await openStopped(page, MONTH);
        await page.getByRole('slider', { name: 'Day' }).fill('27');
        await page.getByRole('button', { name: 'Play the days' }).click();
        await playUntil(page, 'November 29');
        await page.getByRole('button', { name: 'Pause' }).click();
        // Longer than a day is shown.
        await page.clock.runFor(2000);
        await expect(page.locator('.when')).toHaveText('November 29');
        await page.getByRole('button', { name: 'Play the days' }).click();
        await playUntil(page, 'November 30');
        await playUntil(page, 'The whole month');
        await expect(page.getByRole('button', { name: 'Play the days' })).toBeVisible();
    },
);

test('the arrows lead to the months before and after', { tag: '@basic' }, async ({ page }) => {
    await openMonth(page);
    // There is no December yet.
    await expect(page.getByRole('link', { name: 'December 2026' })).toHaveCount(0);
    await page.getByRole('link', { name: 'October 2026' }).click();
    await expect(page).toHaveURL(/2026-10$/);
    await settled(page);
    await expect(page.locator('h1')).toContainText('October 2026');
    await page.getByRole('link', { name: 'November 2026' }).click();
    await expect(page).toHaveURL(MONTH);
});

test(
    'the arrow keys go to the months before and after, but move the day when the day is chosen',
    { tag: '@basic' },
    async ({ page }) => {
        await openMonth(page);
        // November is the newest month.
        expect(await askedAfter(page, 'ArrowRight')).toEqual([]);
        await page.keyboard.press('ArrowLeft');
        await expect(page.locator('h1')).toContainText('October 2026');
        await settled(page);
        await page.keyboard.press('ArrowRight');
        await expect(page.locator('h1')).toContainText('November 2026');
        await settled(page);
        // The left arrow would turn to October, unless the day takes it.
        await page.getByRole('slider', { name: 'Day' }).fill('3');
        await page.getByRole('slider', { name: 'Day' }).focus();
        expect(await askedAfter(page, 'ArrowLeft')).toEqual([]);
        await expect(page.locator('.when')).toHaveText('November 3');
        await expect(page).toHaveURL(MONTH);
    },
);

test('an arrow key that is held down turns one month', async ({ page }) => {
    await openMonth(page);
    const asked: string[] = [];
    page.on('request', (request) => asked.push(new URL(request.url()).pathname));
    // Every further `down` without an `up` is a repeat of the key.
    for (let i = 0; i < 5; i++) {
        await page.keyboard.down('ArrowLeft');
    }
    await expect(page.locator('h1')).toContainText('October 2026');
    await page.keyboard.down('ArrowLeft');
    await page.evaluate(() => fetch('/up'));
    expect(asked.filter((address) => address.startsWith('/en/'))).toEqual(['/en/2026-10']);
});

test.describe('on a phone', () => {
    test.skip(({ browserName }) => browserName !== 'chromium', 'only Chromium can be given touches');
    test.use({ viewport: SCREENS.phone, hasTouch: true, isMobile: true });

    test('a swipe turns to the month before or after', { tag: '@basic' }, async ({ page }) => {
        const finger = await page.context().newCDPSession(page);
        const swipe = async (from: number, to: number) => {
            for (const [type, x] of [
                ['touchStart', from],
                ['touchMove', (from + to) / 2],
                ['touchMove', to],
            ] as const) {
                await finger.send('Input.dispatchTouchEvent', { type, touchPoints: [{ x, y: 400 }] });
                // The finger lights a title: the page is drawn again in the middle of the movement.
                await page.locator('main a.title').first().dispatchEvent('pointermove');
                await expect(page.locator('.word[data-level=chosen]').first()).toBeAttached();
                await page.locator('main a.title').first().dispatchEvent('pointerout');
                await expect(page.locator('.word[data-level=chosen]')).toHaveCount(0);
            }
            await finger.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
        };
        await openMonth(page);
        await swipe(100, 300);
        await expect(page.locator('h1')).toContainText('October 2026');
        await settled(page);
        await swipe(300, 100);
        await expect(page).toHaveURL(MONTH);
    });
});

test('any published month can be chosen from a list of years', { tag: '@basic' }, async ({ page }) => {
    await openMonth(page);
    const button = page.getByRole('button', { name: 'Month: November 2026' });
    await button.click();
    const list = page.locator('#months');
    await expect(list).toBeVisible();
    // The years, which are links of their own, the whole year and its two published months.
    await expect(list.getByRole('link')).toHaveCount(5);
    const year = (name: string) => list.getByRole('link', { name, exact: true });
    await expect(year('2026')).toHaveAttribute('aria-current', 'true');
    await expect(year('2025')).toHaveAttribute('href', '/en/2025');
    // A click on a year only shows its months.
    await year('2025').click();
    await expect(page).toHaveURL(MONTH);
    await expect(year('2025')).toHaveAttribute('aria-current', 'true');
    await expect(list.getByRole('link')).toHaveCount(4);
    await expect(list.getByRole('link', { name: 'The whole year 2025' })).toBeVisible();
    await expect(list.getByRole('link', { name: 'December 2025' })).toBeVisible();
    await year('2026').click();
    // The month that is already shown only closes the list.
    await list.getByRole('link', { name: 'November 2026' }).click();
    await expect(list).toBeHidden();
    await button.click();
    await list.getByRole('link', { name: 'October 2026' }).click();
    await expect(page).toHaveURL(/2026-10$/);
    await expect(list).toBeHidden();
});
