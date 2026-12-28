import { type Page } from '@playwright/test';
import { MONTH, expect, openStory, settled, test } from './page';

/** In milliseconds. The container has two cores and no graphics card, so most real devices are faster. */
const USUAL_FRAME = 34;
const SLOW_FRAME = 100;
/** The first flight, in which all letters are painted for the first time. */
const SLOW_FRAME_AT_START = 200;

async function record(page: Page) {
    await page.evaluate(() => {
        const times: number[] = [];
        Object.assign(window, { times });
        requestAnimationFrame(function next(time) {
            times.push(time);
            requestAnimationFrame(next);
        });
    });
}

interface Frames {
    usual: number;
    slow: number;
    /** How many there were, and how many of them took longer than `USUAL_FRAME`. */
    all: number;
    long: number;
}

/** Frames since the last call. */
async function frames(page: Page): Promise<Frames> {
    return page.evaluate((usualFrame) => {
        const { times } = window as unknown as { times: number[] };
        const all = times.splice(0);
        const gaps = all.slice(1).map((time, i) => time - all[i]);
        gaps.sort((a, b) => a - b);
        return {
            usual: gaps[Math.floor(gaps.length * 0.5)],
            slow: gaps[Math.floor(gaps.length * 0.95)],
            all: gaps.length,
            long: gaps.filter((gap) => gap > usualFrame).length,
        };
    }, USUAL_FRAME);
}

const median = (numbers: number[]) => numbers.toSorted((a, b) => a - b)[Math.floor(numbers.length / 2)];

/** Prints the frames: a measurement to read, never a gate (see frontend.md). */
function report(name: string, runs: Frames[], slowest = SLOW_FRAME) {
    const usual = median(runs.map((run) => run.usual));
    const slow = median(runs.map((run) => run.slow));
    const long = `${median(runs.map((run) => run.long))} of ${median(runs.map((run) => run.all))}`;
    const over = usual >= USUAL_FRAME || slow >= slowest ? `  (above ${USUAL_FRAME} / ${slowest} ms)` : '';
    console.log(
        `${name}: usual ${usual.toFixed(0)} ms, slow ${slow.toFixed(0)} ms, ${long} frames over ${USUAL_FRAME} ms${over}`,
    );
}

for (const [name, viewport] of Object.entries({
    laptop: { width: 1440, height: 900 },
    phone: { width: 390, height: 844 },
})) {
    test(`measures the frames of transitions: ${name}`, { tag: '@motion' }, async ({ page }) => {
        test.setTimeout(90_000);
        await page.setViewportSize(viewport);
        await page.goto(MONTH);
        await page.locator('.word').first().waitFor({ state: 'attached' });
        await record(page);
        await settled(page);
        report(`${name}, entrance`, [await frames(page)], SLOW_FRAME_AT_START);
        // One flight says little, because other programs also use the computer.
        const there: Frames[] = [];
        const back: Frames[] = [];
        for (let i = 0; i < 3; i++) {
            await frames(page);
            await openStory(page);
            there.push(await frames(page));
            await page.goBack();
            await expect(page.locator('a.story').first()).toBeAttached();
            await settled(page);
            back.push(await frames(page));
        }
        report(`${name}, month to story`, there);
        report(`${name}, story to month`, back);
        // At rest the background moves and the words of the month float: a second and a half of its frames.
        await frames(page);
        await page.waitForFunction(() => (window as unknown as { times: number[] }).times.length >= 90);
        report(`${name}, rest`, [await frames(page)]);
    });
}
