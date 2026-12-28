import { type Page, test as base, expect } from '@playwright/test';

export { expect };

export const MONTH = '/en/2026-11';
/** A month without a clickstream: its first story has three titles, every other one title and no page. */
export const MOST_READ_MONTH = '/pl/2026-10';

export const SCREENS = {
    'small phone': { width: 360, height: 640 },
    phone: { width: 390, height: 844 },
    'phone on its side': { width: 844, height: 390 },
    tablet: { width: 768, height: 1024 },
    laptop: { width: 1440, height: 900 },
    'wide monitor': { width: 2560, height: 1080 },
};

/** A test in which Wikipedia is never asked for anything, and which fails on an error in the page. */
export const test = base.extend({
    context: async ({ context }, use) => {
        await context.route(/^https:\/\/([a-z]+\.)?wiki[mp]edia\.org\//, (route) => route.abort());
        await use(context);
    },
    page: async ({ page }, use) => {
        const errors: Error[] = [];
        page.on('pageerror', (error) => errors.push(error));
        await use(page);
        expect(errors, 'errors in the page').toEqual([]);
    },
});

/** Waits until all words have landed. */
export async function settled(page: Page) {
    await expect(page.locator('.word').first()).toBeAttached();
    await expect(page.locator('main')).toHaveAttribute('data-moving', 'false');
    await page.evaluate(() => Object.assign(window, { places: null }));
    // A slow computer may need longer than the page expects. Words that left must be gone as well.
    await page.waitForFunction(
        () => {
            const styles = [...document.querySelectorAll('.word')].map((word) => getComputedStyle(word));
            // Only `transform` puts a word in its place: floating goes on, and is a `translate`.
            const places = styles.map(({ transform }) => transform).join();
            const state = window as unknown as { places: string | null };
            const same = state.places === places;
            state.places = places;
            return same && styles.every(({ opacity }) => opacity !== '0');
        },
        undefined,
        { polling: 150 },
    );
}

export async function openMonth(page: Page) {
    await page.goto(MONTH);
    await settled(page);
}

/** Opens the most read story and waits until it stands on the screen. */
export async function openStory(page: Page) {
    await page.locator('a.story').first().click();
    // The address changes a moment before the page does.
    await expect(page.getByRole('link', { name: 'All stories' })).toBeVisible();
    await settled(page);
}

/** The first title of a story is its lead, which gives the story its name; the second is any other article of it. */
export const secondTitle = (page: Page) => page.locator('main a.title').nth(1);

/** Opens an article of the story that is open, and waits until it stands on the screen. */
export async function openArticle(page: Page) {
    await secondTitle(page).click();
    await expect(page.getByRole('link', { name: 'Back to the story' })).toBeVisible();
    await settled(page);
}

/** The addresses the page asks for because of a key. */
export async function askedAfter(page: Page, key: string) {
    const asked: string[] = [];
    page.on('request', (request) => asked.push(new URL(request.url()).pathname));
    await page.keyboard.press(key);
    // Asked after the key, so a request because of the key would already have been seen.
    await page.evaluate(() => fetch('/up'));
    return asked.filter((address) => address !== '/up');
}

/** Opens a page whose clock stands still, so that no day or week passes unseen. */
export async function openStopped(page: Page, address: string) {
    await page.clock.install();
    await page.goto(address);
    await settled(page);
    await page.clock.pauseAt(Date.now() + 60_000);
}

/** Moves the stopped clock, by less than a day or a week is shown, until the line of days says `label`. */
export async function playUntil(page: Page, label: string) {
    await expect(async () => {
        await page.clock.runFor(100);
        expect(await page.locator('.when').textContent()).toBe(label);
    }).toPass({ intervals: [0], timeout: 15_000 });
}

/** Boxes of the titles, joined from their words, with the size of their type. */
export function titleBoxes(page: Page) {
    return page.evaluate(() => {
        const titles = new Map<string, { left: number; top: number; right: number; bottom: number; size: number }>();
        for (const word of document.querySelectorAll<HTMLElement>('.word')) {
            const { left, top, right, bottom } = word.getBoundingClientRect();
            const { transform, fontSize } = getComputedStyle(word);
            // From the scale, because the height of a turned word is its length.
            const { a, b } = new DOMMatrix(transform);
            const size = Math.hypot(a, b) * parseFloat(fontSize);
            const old = titles.get(word.dataset.title!) ?? { left, top, right, bottom, size };
            titles.set(word.dataset.title!, {
                left: Math.min(old.left, left),
                top: Math.min(old.top, top),
                right: Math.max(old.right, right),
                bottom: Math.max(old.bottom, bottom),
                size,
            });
        }
        return [...titles].map(([title, box]) => ({ title, ...box }));
    });
}
