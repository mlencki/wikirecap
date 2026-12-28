import { expect, test } from 'vite-plus/test';
import { type Box, areApart } from './boxes';
import { fillArticle } from './article';
import { SMALLEST, withCount } from './layout';

const measure = (text: string) => text.length * 0.5;
const article = {
    title: { title: 'Cat', views: 600_000, peak: 90_000, daily: [] },
    story: ['Cat', 'Emu 0'],
    sources: { search: 400_000, external: 30_000, internal: 2_000, unknown: 50_000 },
    incoming: Array.from({ length: 12 }, (_, i) => ({
        title: `Dog ${i} and a very long name of a cat`,
        clicks: 9000 / (i + 1),
    })),
    outgoing: Array.from({ length: 12 }, (_, i) => ({ title: `Emu ${i}`, clicks: 20_000 / (i + 1) })),
};
const SCREENS = { phone: [360, 560], sideways: [800, 290], laptop: [1400, 780], wide: [2500, 960] };

const isOnScreen = ({ x, y, width, height }: Box, w: number, h: number) =>
    x >= -0.01 && y >= -0.01 && x + width <= w + 0.01 && y + height <= h + 0.01;

for (const [name, [width, height]] of Object.entries(SCREENS)) {
    test(`everything fits without overlapping: ${name}`, () => {
        const { titles, numbers } = fillArticle(article, width, height, measure);
        const boxes = [...titles.map(({ box }) => box), ...numbers.map(({ box }) => box)];
        for (const [i, box] of boxes.entries()) {
            expect(isOnScreen(box, width, height)).toBe(true);
            for (const other of boxes.slice(i + 1)) {
                expect(areApart(box, other, 0)).toBe(true);
            }
        }
    });
}

test('the article stands in the middle, written from the bottom up', () => {
    const { titles } = fillArticle(article, 1400, 780, measure);
    const cat = titles.find(({ title }) => title === 'Cat')!;
    expect(cat.turned).toBe(true);
    expect(Math.abs(cat.box.x + cat.box.width / 2 - 700)).toBeLessThan(1);
});

test('readers come from the left and go to the right, most of them first', () => {
    const { titles, ways } = fillArticle(article, 1400, 780, measure);
    const xOf = (title: string) => titles.find((placed) => placed.title === title)!.box.x;
    expect(xOf('Search engines')).toBeLessThan(700);
    expect(xOf('Emu 0')).toBeGreaterThan(700);
    expect(titles.find(({ title }) => title === 'Search engines')!.isSource).toBe(true);
    const into = ways.filter(({ to }) => to === 'Cat');
    expect(into[0].from).toBe('Search engines');
    expect(into.map(({ there }) => there)).toEqual(into.map(({ there }) => there).toSorted((a, b) => b - a));
});

test('titles at the sides are named with their clicks, only the article in the middle with its views', () => {
    const { titles } = fillArticle(article, 1400, 780, measure);
    const nameOf = (name: string) => withCount(titles.find(({ title }) => title === name)!);
    expect(nameOf('Cat')).toBe('Cat: 600,000 views');
    expect(nameOf('Emu 0')).toBe('Emu 0: 20,000 clicks');
    expect(titles.filter(({ views }) => views !== undefined).map(({ title }) => title)).toEqual(['Cat']);
});

test('a title can be at both sides, under two names for the page', () => {
    const both = { ...article, outgoing: [{ title: 'Dog 0 and a very long name of a cat', clicks: 50 }] };
    const ids = fillArticle(both, 1400, 780, measure).titles.map(({ id, title }) => id ?? title);
    expect(new Set(ids).size).toBe(ids.length);
});

test('a title too long for its place does not hide the titles after it', () => {
    const long = {
        ...article,
        outgoing: [
            { title: 'Emu'.repeat(80), clicks: 900 },
            { title: 'Fox', clicks: 10 },
        ],
    };
    const { titles } = fillArticle(long, 1400, 780, measure);
    expect(titles.map(({ title }) => title)).toContain('Fox');
    // Nor does it make them all as small as they can be.
    const sizeOf = (placed: typeof titles) => placed.find(({ title }) => title === 'Search engines')!.size;
    expect(sizeOf(titles)).toBe(sizeOf(fillArticle(article, 1400, 780, measure).titles));
    expect(sizeOf(titles)).toBeGreaterThan(SMALLEST);
});

test('a title that fits only at the smallest size is tried at that size', () => {
    // The place is 265 px wide, and 40 letters are 280 px at 14, where the title starts, but 260 px at 13.
    const narrow = {
        ...article,
        incoming: [],
        outgoing: [
            { title: 'Fox', clicks: 900 },
            { title: 'E'.repeat(40), clicks: 196 },
        ],
    };
    const { titles } = fillArticle(narrow, 1400, 780, measure);
    const sizes = titles.filter(({ box }) => box.x > 700).map(({ size }) => size);
    expect(sizes).toEqual([30, SMALLEST]);
});

test('an article with the name of a source is not taken for the source', () => {
    const unknown = { ...article, incoming: [{ title: 'Unknown', clicks: 900 }] };
    const { titles, numbers } = fillArticle(unknown, 1400, 780, measure);
    expect(titles.filter(({ title }) => title === 'Unknown')).toHaveLength(2);
    const ids = titles.map(({ id, title }) => id ?? title);
    expect(new Set(ids).size).toBe(ids.length);
    expect(numbers.map(({ id }) => id)).toEqual(ids);
});

test('every stream is as wide as its clicks, on both sides', () => {
    const { ways } = fillArticle(article, 1400, 780, measure);
    const wide = ways.filter(({ width }) => width > 2);
    expect(wide.length).toBeGreaterThan(3);
    for (const { width, there } of wide) {
        expect(width / there).toBeCloseTo(wide[0].width / wide[0].there, 6);
    }
    expect(ways.every(({ width }) => width >= 1)).toBe(true);
});

test('streams join the title in the order of their places, so they do not cross', () => {
    const { ways } = fillArticle(article, 1400, 780, measure);
    for (const side of [ways.filter(({ to }) => to === 'Cat'), ways.filter(({ from }) => from === 'Cat')]) {
        const ends = side.map(({ points }) => (side[0].to === 'Cat' ? points.at(-1)! : points[0]).y);
        const starts = side.map(({ points }) => (side[0].to === 'Cat' ? points[0] : points.at(-1)!).y);
        expect(ends).toEqual(ends.toSorted((a, b) => a - b));
        expect(starts).toEqual(starts.toSorted((a, b) => a - b));
    }
});

test('streams at one side never cover each other anywhere on their way', () => {
    const { ways } = fillArticle(article, 1400, 780, measure);
    for (const side of [ways.filter(({ to }) => to === 'Cat'), ways.filter(({ from }) => from === 'Cat')]) {
        expect(side.every(({ upright }) => upright)).toBe(true);
        for (let i = 0; i < side[0].points.length; i++) {
            const spans = side.map(({ points, width }) => [points[i].y - width / 2, points[i].y + width / 2]);
            for (let n = 1; n < spans.length; n++) {
                expect(spans[n][0]).toBeGreaterThanOrEqual(spans[n - 1][1] - 0.01);
            }
        }
    }
});

test('an article that nobody reached by a link still stands alone', () => {
    const lonely = {
        ...article,
        incoming: [],
        outgoing: [],
        sources: { search: 5, external: 0, internal: 0, unknown: 0 },
    };
    const { titles, ways } = fillArticle(lonely, 1400, 780, measure);
    expect(titles.map(({ title }) => title)).toEqual(['Cat', 'Search engines']);
    expect(ways).toHaveLength(1);
});

test('places that are not articles are measured in the type of the page', () => {
    const plain: string[] = [];
    fillArticle(article, 1400, 780, (text, weight, isPlain) => {
        if (isPlain) {
            plain.push(text);
        }
        return measure(text);
    });
    expect(plain).toContain('Search engines');
    expect(plain).not.toContain('Emu 0');
});

test('the number of an article outside the story has room for the sign of a link to Wikipedia', () => {
    const { numbers } = fillArticle(article, 1400, 780, measure);
    const numberOf = (title: string) => numbers.find((number) => number.title === title)!;
    expect(numberOf('Cat').leaves).toBe(true);
    expect(numberOf('Emu 0').leaves).toBe(false);
    expect(numberOf('Emu 1').leaves).toBe(true);
    expect(numberOf('Search engines').leaves).toBe(false);
    // Both numbers have six characters.
    expect(numberOf('Emu 1').text.length).toBe(numberOf('Emu 0').text.length);
    expect(numberOf('Emu 1').box.width).toBeGreaterThan(numberOf('Emu 0').box.width);
});
