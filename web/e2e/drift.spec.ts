import { type Page } from '@playwright/test';
import { openMonth, openStory, settled, test } from './page';

// Measurements of the background, printed to be read; never a gate (see frontend.md).

const rows = (page: Page) =>
    page.locator('.background canvas').evaluateAll((all) => all.map((row) => row.getBoundingClientRect().x));

test('measures the drift of odd and even rows and their largest step', { tag: '@motion' }, async ({ page }) => {
    await openMonth(page);
    const start = await rows(page);
    await moved(page, start);
    const [odd, even] = (await rows(page)).map((x, i) => x - start[i]);
    console.log(`drift: odd rows ${odd.toFixed(1)} px, even rows ${even.toFixed(1)} px (opposite: ${odd * even < 0})`);

    // Every frame through a change of the view, until the words have landed.
    await page.evaluate(() => {
        const steps: number[] = [];
        Object.assign(window, { steps });
        let before: number[] = [];
        requestAnimationFrame(function look() {
            const now = [...document.querySelectorAll('.background canvas')].map(
                (row) => row.getBoundingClientRect().x,
            );
            steps.push(...now.map((x, i) => Math.abs(x - (before[i] ?? x))));
            before = now;
            requestAnimationFrame(look);
        });
    });
    await openStory(page);
    const steps = await page.evaluate(() => (window as unknown as { steps: number[] }).steps);
    console.log(`drift: largest step of a row from one frame to the next ${Math.max(...steps).toFixed(2)} px`);
});

test('measures the largest step in the floating of the words', { tag: '@motion' }, async ({ page }) => {
    // Where the computer is too slow for the words to float, `floated` waits its ten seconds twice.
    test.setTimeout(60_000);
    await openMonth(page);
    // Their `translate` is only the floating. The place is in `transform`.
    await page.evaluate(() => {
        const steps: number[] = [];
        Object.assign(window, { steps });
        let before = new Map<Element, number[]>();
        requestAnimationFrame(function look() {
            const now = new Map(
                [...document.querySelectorAll('.word')].map((word) => {
                    const [x = 0, y = 0] = getComputedStyle(word)
                        .translate.split(' ')
                        .map((part) => parseFloat(part) || 0);
                    return [word, [x, y]];
                }),
            );
            for (const [word, [x, y]] of now) {
                const [left, top] = before.get(word) ?? [x, y];
                steps.push(Math.hypot(x - left, y - top));
            }
            before = now;
            requestAnimationFrame(look);
        });
    });
    const largest = () =>
        page.evaluate(() => {
            const { steps } = window as unknown as { steps: number[] };
            return steps
                .splice(0)
                .reduce((most, step) => Math.max(most, step), 0)
                .toFixed(2);
        });
    const note = (hasFloated: boolean) => (hasFloated ? '' : ' (the words did not float)');
    const first = note(await floated(page));
    console.log(`floating: largest step of a word at rest ${await largest()} px${first}`);
    await openStory(page);
    console.log(`floating: largest step from a month to a story ${await largest()} px${first}`);
    await page.goBack();
    await settled(page);
    const second = note(await floated(page));
    await largest();
    await page.keyboard.press('ArrowLeft');
    await page.waitForURL((url) => !url.pathname.endsWith('2026-11'));
    await settled(page);
    console.log(`floating: largest step from a month to the month before ${await largest()} px${second}`);
});

/**
 * Waits until a word has floated so far that a jump to its place would be seen, or for ten seconds where none floats.
 * Gives whether one did.
 */
const floated = (page: Page) =>
    page
        .waitForFunction(
            () =>
                [...document.querySelectorAll('.word')].some(
                    (word) => parseFloat(getComputedStyle(word).translate.split(' ')[1]) < -5,
                ),
            undefined,
            { timeout: 10_000 },
        )
        .then(
            () => true,
            () => false,
        );

/** Waits until the first two rows have drifted a few pixels (about 4 a second), or have stood still for ten seconds. */
async function moved(page: Page, start: number[]) {
    await page
        .waitForFunction(
            (start) => {
                const now = [...document.querySelectorAll('.background canvas')].map(
                    (row) => row.getBoundingClientRect().x,
                );
                return now.length > 1 && now.slice(0, 2).every((x, i) => Math.abs(x - start[i]) > 3);
            },
            start,
            { timeout: 10_000 },
        )
        .catch(() => {});
}
