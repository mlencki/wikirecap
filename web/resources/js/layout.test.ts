import { describe, expect, test } from 'vite-plus/test';
import { boundsOf, middle } from './boxes';
import {
    type Placed,
    READ_AT_ONCE,
    SMALLEST,
    asideOf,
    cloud,
    cluster,
    linesOf,
    scatter,
    shownInCloud,
    weightOf,
    wrap,
} from './layout';

const measure = (text: string) => text.length * 0.5 - (text.split(' ').length - 1) * (0.5 - 0.25);
const title = (name: string, views: number) => ({ title: name, views, peak: 10, daily: [] });

test('lines of a wrapped title have similar lengths', () => {
    expect(wrap('Cat and dog film', 2)).toEqual(['Cat and', 'dog film']);
    expect(wrap('Cat', 2)).toEqual(['Cat']);
});

test('a very long title is wrapped as well as a short one', () => {
    // Trying every way to break it without remembering any would take minutes.
    const lines = wrap(Array(40).fill('Cat').join(' '), 10);
    expect(lines).toEqual(Array(10).fill('Cat Cat Cat Cat'));
});

describe('a title is broken', () => {
    const lines = (name: string, size: number, width: number) =>
        linesOf(title(name, 100), size, width, measure).join(' / ');

    test('into the fewest lines that leave room for one like it beside it', () => {
        // The space between two words is 5 px wide.
        const name = 'Cats and dogs';
        const own = measure(name) * 20;
        expect(lines(name, 20, 2 * (own + 5) + 0.1)).toBe('Cats and dogs');
        expect(lines(name, 20, 2 * (own + 5) - 0.1)).toBe('Cats / and dogs');
        expect(lines(name, 40, 2 * (own + 5) + 0.1)).toBe('Cats / and / dogs');
    });

    test('into no more lines than make it as narrow as its widest word', () => {
        expect(lines('A cat of the mountains', 60, 360)).toBe('A cat / of the / mountains');
    });

    test('inside a word only where the word would be wider than the page, and at most 20 px high', () => {
        const word = 'Mountain'.repeat(5);
        const width = measure(word) * 16 + 1;
        expect(lines(`The ${word}`, SMALLEST, width)).toBe(`The / ${word}`);
        expect(lines(`The ${word}`, 16, width)).toBe(`The / ${word}`);
        const cut = `The / ${word.slice(0, 32)} / ${word.slice(32)}`;
        expect(lines(`The ${word}`, READ_AT_ONCE, width)).toBe(cut);
        // Bigger than that it is as wide as the page lets it.
        expect(lines(`The ${word}`, 2 * READ_AT_ONCE, width)).toBe(cut);
    });

    test('inside a word after a hyphen or a slash if it has one', () => {
        expect(lines('Cats-and-dogs/Mountains', READ_AT_ONCE, 200)).toBe('Cats-and-dogs/ / Mountains');
    });
});

test('titles are never heavier than semibold, as on Wikipedia', () => {
    expect(weightOf({ views: 100, peak: 100 }, 40)).toBe(600);
    expect(weightOf({ views: 300, peak: 10 }, 40)).toBe(380);
});

test('a title of a year is as heavy as one of a month: light when read evenly, heavy when read in one week', () => {
    const year = { peakDays: 7, allDays: 365 };
    // `peak` is the views on one day of the strongest week.
    expect(weightOf({ views: 36_500, peak: 100 }, 40, year)).toBe(380);
    expect(weightOf({ views: 7000, peak: 1000 }, 40, year)).toBe(600);
    // Half of a year's views in one week weigh about as much as half of a month's on one day.
    const half = weightOf({ views: 14_000, peak: 1000 }, 40, year);
    expect(Math.abs(half - weightOf({ views: 100, peak: 50 }, 40))).toBeLessThanOrEqual(10);
});

test('small titles are heavier, so that they can be read', () => {
    expect(weightOf({ views: 300, peak: 10 }, 14)).toBe(450);
    expect(weightOf({ views: 100, peak: 100 }, 14)).toBe(600);
});

test('a title after the third is left out when it would be drawn on more than twice the area its views ask for', () => {
    // Each size is the square root of the views. The smallest that is drawn is 13 px.
    const sizes = [40, 5, 5, 9.25, 9.15];
    const titles = sizes.map((size, i) => title(`Cat ${i}`, size ** 2));
    const shown = shownInCloud(titles, { scale: 1, contrast: 1 });
    expect(shown.map(({ size }) => size)).toEqual([40, 13, 13, 13]);
});

test('the titles of a story stand wider on a wide screen and higher on a tall one', () => {
    const titles = Array.from({ length: 8 }, (_, i) => title(`Cat ${i}`, 400));
    const proportions = [
        [500, 1000],
        [1000, 1000],
        [2500, 1000],
        [4000, 1000],
    ].map(([width, height]) => {
        const placed = cluster({ group: null, titles }, { scale: 1, contrast: 1 }, width, height, measure);
        const box = boundsOf(placed.map(({ box }) => box));
        return box.width / box.height;
    });
    expect(proportions).toEqual(proportions.toSorted((a, b) => a - b));
    expect(new Set(proportions).size).toBe(4);
});

describe('blocks take turns beside the middle line', () => {
    test('half of the gap away from it, or at the edge when two of them would not fit side by side', () => {
        const gap = 40;
        const asides = [100, 480, 800, 1000].map((own) => [asideOf(0, own, gap, 1000), asideOf(1, own, gap, 1000)]);
        expect(asides).toEqual([
            [-70, 70],
            [-260, 260],
            [-100, 100],
            [-0, 0],
        ]);
    });

    const areInOneRow = (one: Placed, other: Placed) =>
        one.box.y < other.box.y + other.box.height && other.box.y < one.box.y + one.box.height;

    test('two titles of a cloud that fit side by side with their gap stand so', () => {
        const [width, height, size] = [1000, 1600, 59];
        const stories = ['Dogs and cats...', 'Cats and dogs...'].map((name) => ({
            group: null,
            titles: [title(name.replaceAll(' ', '_'), size ** 2)],
        }));
        const [one, other] = cloud(stories, { scale: 1, contrast: 1 }, width, height, measure)!;
        // As the plan counts them. They take nearly all of the width, so none can stand at the middle line.
        const row = 2 * one.box.width + 2 * 0.25 * size;
        expect(row).toBeLessThan(width);
        expect(row).toBeGreaterThan(0.97 * width);
        expect(areInOneRow(one, other)).toBe(true);
    });

    test.each([0, 1, 2])(
        'a related story stands above or below the first one and takes no turn from the %i others',
        (count) => {
            const storyOf = (name: string, group: number | null, size: number) => ({
                group,
                titles: [title(name, size ** 2)],
            });
            const others = ['Emus_in_town', 'Hens_in_town'].slice(0, count).map((name) => storyOf(name, null, 40));
            const stories = [storyOf('Cats_in_town', 7, 50), ...others, storyOf('Dogs_in_town', 7, 30)];
            const placed = cloud(stories, { scale: 1, contrast: 1 }, 1600, 900, measure)!;
            const find = (name: string) => placed.find((one) => one.title === name)!;
            const [first, second] = [find('Cats_in_town'), find('Dogs_in_town')];
            expect(middle(second.box).x).toBeGreaterThan(first.box.x);
            expect(middle(second.box).x).toBeLessThan(first.box.x + first.box.width);
            for (const [i, name] of others.map(({ titles }) => titles[0].title).entries()) {
                const isRight = middle(find(name).box).x > 800;
                expect(isRight).toBe(i === 0);
            }
        },
    );

    test('titles of a story that fit side by side with a stream between them need no more height than in rows of two', () => {
        const [width, size, stream] = [360, 24, 38];
        const names = ['Dogs_in_town', 'Cats_in_town', 'Emus_in_town', 'Hens_in_town'];
        const titles = [title('Cat', 30 ** 2), ...names.map((name) => title(name, size ** 2))];
        const spaces = 2 * 0.25 * size;
        expect(2 * 12 * 0.5 * size + stream + 2 * spaces).toBeLessThan(width);
        // Three rows: the first title in one, the others in two.
        const rows = 1.12 * (30 + 2 * size) + 2 * (stream + 2 * 0.25 * (30 + size));
        const gap = { width: stream, height: stream };
        const placed = scatter(titles, { scale: 1, contrast: 1 }, width, 1.01 * rows, gap, 2, measure)!;
        expect(placed).toHaveLength(5);
        const [second, third] = placed.slice(1).map(({ box }) => middle(box).x);
        expect(Math.min(second, third)).toBeLessThan(width / 2);
        expect(Math.max(second, third)).toBeGreaterThan(width / 2);
    });

    test.each([
        [1900, 840],
        [840, 1900],
    ])('at %i × %i', (width, height) => {
        const stories = ['Cat', 'Dog'].map((name) => ({ group: null, titles: [title(name, 160 ** 2)] }));
        const [cat, dog] = cloud(stories, { scale: 1, contrast: 1 }, width, height, measure)!;
        expect(middle(cat.box).x).toBeLessThan(width / 2);
        expect(middle(dog.box).x).toBeGreaterThan(width / 2);
    });
});

describe('blocks that fill the screen in one column or in one row all find a place', () => {
    const size = 40;
    const [letter, line, gap] = [0.5 * size, 1.12 * size, 2 * 0.25 * size];
    /** With a hundredth of a pixel for rounding. */
    const roomFor = (count: number, length: number) => 0.01 + count * length + (count - 1) * gap;
    const titles = (count: number, letters: number) =>
        Array.from({ length: count }, (_, i) => title('ABCDE'[i].repeat(letters), size ** 2));
    const sizing = { scale: 1, contrast: 1 };
    const none = { width: 0, height: 0 };

    test.each([2, 3, 4, 5])('%i of them', (count) => {
        const [column, row] = [titles(count, 10), titles(count, 1)];
        for (const [all, width, height] of [
            [column, 11 * letter, roomFor(count, line)],
            [row, roomFor(count, letter), 1.1 * line],
        ] as const) {
            const stories = all.map((one) => ({ group: null, titles: [one] }));
            for (const placed of [
                cloud(stories, sizing, width, height, measure),
                scatter(all, sizing, width, height, none, 1, measure),
            ]) {
                expect(placed).toHaveLength(count);
                const { x, y, ...bounds } = boundsOf(placed!.map(({ box }) => box));
                expect(Math.min(x, y)).toBeGreaterThanOrEqual(-0.01);
                expect(x + bounds.width).toBeLessThanOrEqual(width + 0.01);
                expect(y + bounds.height).toBeLessThanOrEqual(height + 0.01);
            }
        }
    });
});

test('two stories that need little of the height are spread over all of it', () => {
    // The bigger one is placed first, so the free room is at one side of the two until both stand.
    const stories = [title('A'.repeat(10), 50 ** 2), title('B'.repeat(10), 40 ** 2)].map((one) => ({
        group: null,
        titles: [one],
    }));
    const [width, height] = [260, 500];
    const placed = cloud(stories, { scale: 1, contrast: 1 }, width, height, measure)!;
    const { y, height: used } = boundsOf(placed.map(({ box }) => box));
    expect(y).toBeLessThan(0.1 * height);
    expect(used).toBeGreaterThan(0.85 * height);
});
