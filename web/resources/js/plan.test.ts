import { describe, expect, test } from 'vite-plus/test';
import { READ_AT_ONCE, SMALLEST, wantedSize } from './layout';
import { type Block, type Page, CAPACITY, loadOf, planPage } from './plan';

/** A title of one line of so many letters. */
const title = (letters: number, views: number, smallest = READ_AT_ONCE): Block => ({
    views,
    smallest,
    sizeAt: (sizing) => {
        const size = Math.max(SMALLEST, wantedSize(views, sizing));
        return { width: letters * 0.5 * size, height: size * 1.12, margin: { width: 0, height: 0 } };
    },
});
const pageOf = (blocks: Block[], width: number, height: number): Page => ({
    width,
    height,
    blocks,
    gapFor: () => ({ width: 12, height: 12 }),
});
const falling = Array.from({ length: 40 }, (_, i) => title(12, 900_000 / (i + 1)));
const PHONE = [360, 560] as const;
const WIDE = [1900, 840] as const;

test('the titles take all the room there is, and with any bigger sizes more than that', () => {
    for (const [width, height] of [PHONE, WIDE]) {
        const page = pageOf(falling, width, height);
        const { count, sizing, load } = planPage(page)!;
        const loadAt = (times: number) =>
            loadOf(
                page.blocks.slice(0, count).map(({ sizeAt }) => sizeAt({ ...sizing, scale: sizing.scale * times })),
                page,
            );
        expect(loadAt(1)).toBe(load);
        expect(load).toBeLessThanOrEqual(1);
        expect(loadAt(1.01)).toBeGreaterThan(1);
    }
});

test('the titles with the gaps around them take the part of the screen that can be filled', () => {
    for (const [width, height] of [PHONE, WIDE]) {
        const { count, sizing } = planPage(pageOf(falling, width, height))!;
        const rooms = falling.slice(0, count).map(({ sizeAt }) => {
            const size = sizeAt(sizing);
            return (size.width + 12) * (size.height + 12);
        });
        const taken = rooms.reduce((sum, room) => sum + room, 0) / (width * height);
        expect(Math.abs(taken / CAPACITY - 1)).toBeLessThan(0.01);
    }
});

test('sizes are true to the views when these fill the page', () => {
    expect(planPage(pageOf(falling, ...WIDE))!.sizing.contrast).toBe(1);
});

test('more titles are shown where there is more room, and none that could not be read at once', () => {
    const counts = [PHONE, [800, 600] as const, WIDE].map(([width, height]) => {
        const { count, sizing } = planPage(pageOf(falling, width, height))!;
        const sizes = falling.slice(0, count).map(({ views }) => wantedSize(views, sizing));
        expect(Math.min(...sizes)).toBeGreaterThanOrEqual(READ_AT_ONCE);
        return count;
    });
    expect(counts).toEqual(counts.toSorted((a, b) => a - b));
    expect(new Set(counts).size).toBe(3);
});

describe('one title as wide as the page, read far more than the others', () => {
    const blocks = [title(24, 1_000_000), ...Array.from({ length: 30 }, () => title(12, 20_000))];

    test('sizes differ less than the views, but the first one is still the biggest', () => {
        const { count, sizing } = planPage(pageOf(blocks, ...PHONE))!;
        expect(sizing.contrast).toBeLessThan(1);
        expect(sizing.contrast).toBeGreaterThan(0);
        expect(count).toBeGreaterThan(5);
    });

    test('nothing changes on a screen that is wide enough', () => {
        expect(planPage(pageOf(blocks, ...WIDE))!.sizing.contrast).toBe(1);
    });
});

test('a few titles that cannot fill the page are all shown, as wide as it is', () => {
    const page = pageOf([title(30, 3000), title(4, 2900)], ...PHONE);
    const { count, sizing } = planPage(page)!;
    expect(count).toBe(2);
    expect(sizing.contrast).toBe(1);
    expect(page.blocks[0].sizeAt(sizing).width).toBeCloseTo(360, 0);
});

test('titles too wide to stand side by side are counted by their height', () => {
    const wide = { width: 300, height: 100, margin: { width: 0, height: 0 } };
    const page = pageOf([], 500, 324);
    expect(loadOf([wide, wide, wide], page)).toBeCloseTo(1);
    // They take less than half of the area.
    expect((3 * 300 * 100) / (500 * 324)).toBeLessThan(0.6);
});

test('titles too high to stand one above another are counted by their width', () => {
    const high = { width: 100, height: 300, margin: { width: 0, height: 0 } };
    expect(loadOf([high, high, high], pageOf([], 324, 500))).toBeCloseTo(1);
    expect((3 * 100 * 300) / (324 * 500)).toBeLessThan(0.6);
});

test('a first title that has room only at less than what is read at once is shown at that size, alone', () => {
    // 48 letters take the width of the page at 15 px.
    const { count, sizing } = planPage(pageOf([title(48, 9000), title(4, 8000)], ...PHONE))!;
    expect(count).toBe(1);
    expect(wantedSize(9000, sizing)).toBeCloseTo(15, 1);
});

test('blocks take the room of their own margins too, but the first and the last may stand at the edge', () => {
    const block = { width: 300, height: 100, margin: { width: 5, height: 10 } };
    const page = pageOf([], 1000, 1000);
    page.gapFor = () => ({ width: 0, height: 0 });
    expect(loadOf([block, block], page) * CAPACITY).toBeCloseTo((2 * 310 * 120) / 1000 ** 2);
    // Three of them one above another, with twice two margins between them.
    page.width = 500;
    page.height = 340;
    expect(loadOf([block, block, block], page)).toBeCloseTo(1);
    page.height = 100;
    expect(loadOf([block], { ...page, width: 300 })).toBeCloseTo((310 * 120) / (300 * 100) / CAPACITY);
});

test('of blocks with different gaps the two that ask for least stand at the ends', () => {
    const blockOf = (margin: number) => ({ width: 300, height: 100, margin: { width: margin, height: margin } });
    const page = { ...pageOf([], 500, 350), gapFor: () => ({ width: 0, height: 0 }) };
    // From top to bottom: 100, 5 + 20, 100, 20 + 5, 100.
    expect(loadOf([blockOf(20), blockOf(5), blockOf(5)], page)).toBeCloseTo(1);
});

test('with less room the plan takes less', () => {
    const page = pageOf(falling, ...PHONE);
    const { count, sizing, load } = planPage(page, 0.5)!;
    expect(load).toBeLessThanOrEqual(0.5);
    // But all of that: with a little bigger sizes it would be more.
    const bigger = { ...sizing, scale: sizing.scale * 1.01 };
    expect(
        loadOf(
            page.blocks.slice(0, count).map(({ sizeAt }) => sizeAt(bigger)),
            page,
        ),
    ).toBeGreaterThan(0.5);
    expect(count).toBeLessThan(planPage(page)!.count);
});

test('no room, or nothing to show', () => {
    expect(planPage(pageOf(falling, 800, 0))).toBeNull();
    expect(planPage(pageOf(falling, 0, 800))).toBeNull();
    expect(planPage(pageOf(falling, 60, 20))).toBeNull();
    expect(planPage(pageOf([], ...WIDE))).toBeNull();
});
