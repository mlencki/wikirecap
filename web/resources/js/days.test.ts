import { expect, test } from 'vite-plus/test';
import { middle } from './boxes';
import { onDay, perDay, risers, totals } from './days';
import type { Placed } from './layout';

const title = (name: string, daily: number[], size: number): Placed => ({
    title: name,
    views: daily.reduce((a, b) => a + b, 0),
    peak: Math.max(...daily),
    daily,
    lead: name,
    group: null,
    size,
    weight: 400,
    box: { x: 100, y: 100, width: size * 4, height: size },
    words: [{ text: name, x: 100, y: 100 }],
});
const DAYS = 14;
const even = title('Cat', Array(DAYS).fill(1000), 60);
const sudden = title('Café', [...Array(DAYS - 1).fill(10), 40_000], 80);

test('on its strongest day a title is never bigger than in the whole month', () => {
    for (const step of [0, DAYS - 1]) {
        const [cat, cafe] = onDay([even, sudden], step);
        expect(cat.size).toBeLessThanOrEqual(even.size + 1e-9);
        expect(cafe.size).toBeLessThanOrEqual(sudden.size + 1e-9);
    }
    const last = onDay([even, sudden], DAYS - 1);
    expect(last[1].size).toBeCloseTo(80);
});

test('one scale for all titles and days: area follows the views', () => {
    const [cat, cafe] = onDay([even, sudden], DAYS - 1);
    expect((cat.size / cafe.size) ** 2).toBeCloseTo(1000 / 40_000);
});

test('a title read far more than the others looks quiet on its quiet days, also where the sizes are nearly alike', () => {
    // 100 times the views, so with a quarter of the difference it is 100 ** 0.125 times as big.
    const most = { ...title('Emu', [...Array(DAYS - 1).fill(100_000), 200_000], 30 * 100 ** 0.125), contrast: 0.25 };
    const others = ['Cat', 'Café', 'Hen'].map((name) => ({
        ...title(name, [...Array(DAYS - 1).fill(1000), 2000], 30),
        contrast: 0.25,
    }));
    const [quiet] = onDay([most, ...others], 0);
    expect((quiet.size / most.size) ** 2).toBeCloseTo(0.5);
});

test('a title shrinks around its own middle', () => {
    const quarter = title('Cat', [250, 1000], 60);
    const [cat] = onDay([quarter], 0);
    // A quarter of the views, half of the size.
    expect(cat.box).toMatchObject({ width: quarter.box.width / 2, height: quarter.box.height / 2 });
    expect(middle(cat.box)).toEqual(middle(quarter.box));
});

test('a title read much more on one day than on others is not bigger than in the whole month', () => {
    const steady = title('Emu', Array(DAYS).fill(1000), 70);
    const [, cafe] = onDay([even, sudden, steady], DAYS - 1);
    expect(cafe.size).toBe(sudden.size);
});

test('a quiet day is hidden', () => {
    const [, cafe] = onDay([even, sudden], 0);
    expect(cafe.isHidden).toBe(true);
});

test('a title is hidden when it is too small to be read at all, and not already when it is only hard to read', () => {
    const quiet = (size: number) => onDay([title('Cat', [size ** 2, 60 ** 2], 60)], 0)[0];
    expect(quiet(8.5)).toMatchObject({ isHidden: false });
    expect(quiet(7.5)).toMatchObject({ isHidden: true });
});

test('the line below follows the views of all titles once', () => {
    expect(totals([even, even, sudden]).slice(0, 2)).toEqual([1010, 1010]);
});

test('the titles that rose most since the day before, if they rose by half at least', () => {
    const rising = title('Emu', [100, 100, 1000, 900], 40);
    const slightly = title('Fox', [1000, 1000, 1400, 1400], 40);
    const small = title('Gnu', [1, 1, 50, 50], 40);
    expect(risers([rising, slightly, small, even], 2)).toEqual(['Emu']);
    expect(risers([rising, slightly, small, even], 3)).toEqual([]);
    expect(risers([rising], 0)).toEqual([]);
});

test('of the titles that rose no more than four are named, the biggest rises first', () => {
    const rises = [3, 6, 2, 5, 4].map((times) => title(`Cat ${times}`, [1000, 1000 * times], 40));
    // Quiet ones, so that every one that rises is read more than the ordinary title of the day.
    const others = Array.from({ length: 6 }, (_, i) => title(`Dog ${i}`, [100, 100], 40));
    expect(risers([...rises, ...others], 1)).toEqual(['Cat 6', 'Cat 5', 'Cat 4', 'Cat 3']);
});

test('a title that stands in two stories counts once when the ordinary title of a day is found', () => {
    const loud = title('Cat', [5000, 5000], 40);
    const rising = title('Emu', [100, 1000], 40);
    const quiet = title('Fox', [10, 10], 40);
    expect(risers([loud, loud, loud, rising, quiet], 1)).toEqual(['Emu']);
});

test('steps of different length are compared by their views a day', () => {
    const steps = [
        { from: '2026-12-17', to: '2026-12-23', days: 7 },
        { from: '2026-12-24', to: '2026-12-31', days: 8 },
    ];
    const cat = { title: 'Cat', views: 1500, peak: 100, steps: [700, 800], month: '2026-12', lead: 'Cat' };
    const [story] = perDay([{ group: null, titles: [{ ...cat, opens: 'month' }] }], steps);
    expect(story.titles[0].daily).toEqual([100, 100]);
});
