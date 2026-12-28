import { mkdirSync } from 'node:fs';
import { type Page } from '@playwright/test';
import { MONTH, MOST_READ_MONTH, SCREENS, openStory, secondTitle, settled, test } from './page';

// Pictures of every transition, 100 ms apart, on one sheet: a single screenshot cannot show an animation.
const EVERY = 100;
/** Longer than a change of the page: at most about 2.3 seconds (`end` in flights.ts) after it has come. */
const FRAMES = 30;

async function film(page: Page, name: string, act: () => Promise<unknown>) {
    const session = await page.context().newCDPSession(page);
    const frames: { time: number; data: string }[] = [];
    session.on('Page.screencastFrame', ({ data, metadata, sessionId }) => {
        frames.push({ time: metadata.timestamp! * 1000, data });
        void session.send('Page.screencastFrameAck', { sessionId });
    });
    await session.send('Page.startScreencast', { format: 'jpeg', quality: 70, maxWidth: 800, maxHeight: 800 });
    const start = Date.now();
    await act();
    // The film is as long as its pictures, so its end is a moment on the clock.
    const end = start + FRAMES * EVERY;
    await page.waitForFunction((end) => Date.now() >= end, end, { polling: EVERY });
    await session.send('Page.stopScreencast');

    const pictures = Array.from({ length: FRAMES }, (_, i) => {
        const shown = frames.findLast(({ time }) => time <= start + i * EVERY);
        return `<figure>${shown ? `<img src="data:image/jpeg;base64,${shown.data}">` : ''}<figcaption>${i * EVERY} ms</figcaption></figure>`;
    });
    const sheet = await page.context().newPage();
    await sheet.setViewportSize({ width: 2000, height: 600 });
    await sheet.setContent(
        `<style>body{margin:8px;display:grid;grid-template-columns:repeat(5,1fr);gap:8px;font:14px sans-serif}
        figure{margin:0}img{width:100%;border:1px solid #999}</style>${pictures.join('')}`,
    );
    mkdirSync('storage/browser/film', { recursive: true });
    await sheet.screenshot({ path: `storage/browser/film/${name}.png`, fullPage: true });
    await sheet.close();
}

// Not a test: it makes pictures for a person to look at (design.md, "Checking a change").
test('films the transitions', { tag: '@motion' }, async ({ page }) => {
    await film(page, '1 entrance', () => page.goto(MONTH, { waitUntil: 'commit' }));
    await settled(page);
    await film(page, '2 month to story', () => page.locator('a.story').first().click());
    await settled(page);
    await film(page, '3 story to month', () => page.goBack());
    await settled(page);
    await page.getByRole('button', { name: 'English' }).click();
    await film(page, '4 other language', () => page.getByRole('link', { name: 'Polski' }).click());
});

test('films a wide screen, where titles have the longest way', { tag: '@motion' }, async ({ page }) => {
    await page.setViewportSize({ width: 1900, height: 840 });
    await film(page, '8 entrance on a wide screen', () => page.goto(MONTH, { waitUntil: 'commit' }));
    await settled(page);
    await film(page, '9 month to the month before', () => page.keyboard.press('ArrowLeft'));
    await film(page, '10 entrance of a most read month', () => page.goto(MOST_READ_MONTH, { waitUntil: 'commit' }));
});

test('films an article on a phone, where it is written flat', { tag: '@motion' }, async ({ page }) => {
    await page.setViewportSize(SCREENS.phone);
    await film(page, '11 entrance on a phone', () => page.goto(MONTH, { waitUntil: 'commit' }));
    await settled(page);
    await openStory(page);
    await film(page, '5 story to article on a phone', () => secondTitle(page).click());
    await settled(page);
    await film(page, '6 article to story on a phone', () => page.goBack());
    await settled(page);
    await film(page, '7 back in the middle of the flight on a phone', async () => {
        await secondTitle(page).click();
        // The places readers came from are lit only after the words of the story have left.
        await page.waitForFunction(() => {
            const source = document.querySelector('.word[data-source="true"]');
            return source && Number(getComputedStyle(source).opacity) > 0.5;
        });
        await page.goBack();
    });
});
