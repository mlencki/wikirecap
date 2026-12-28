import { expect, test } from 'vite-plus/test';
import { type Box, areApart, isInside } from './boxes';
import { SMALLEST } from './layout';
import { fillTallArticle, isTall } from './tallArticle';

const measure = (text: string) => text.length * 0.5;
const article = {
    title: { title: 'Cat (animal)', views: 600_000, peak: 90_000, daily: [] },
    story: ['Cat (animal)', 'Emu 0'],
    sources: { search: 4_000_000, external: 30_000, internal: 2_000, unknown: 50_000 },
    incoming: Array.from({ length: 12 }, (_, i) => ({
        title: `Dog ${i} and a very long name of a cat`,
        clicks: 9000 / (i + 1),
    })),
    outgoing: Array.from({ length: 12 }, (_, i) => ({ title: `Emu ${i}`, clicks: 2000 / (i + 1) })),
};
const SCREENS = { 'small phone': [328, 480], phone: [358, 690], 'big phone': [398, 770] };
const TITLES = ['Cat (animal)', 'Cat', 'A very long name of a cat that nobody can say in one breath'];

const isOnScreen = ({ x, y, width, height }: Box, w: number, h: number) =>
    x >= -0.01 && y >= -0.01 && x + width <= w + 0.01 && y + height <= h + 0.01;

type Way = ReturnType<typeof fillTallArticle>['ways'][number];

/** Places along the middle of a stream and along both its edges, at most 2 px apart. */
function outlineOf({ points, width }: Way) {
    const steps = points.slice(1).flatMap((end, i) => {
        const start = points[i];
        const [dx, dy] = [end.x - start.x, end.y - start.y];
        const length = Math.hypot(dx, dy);
        const count = Math.ceil(length / 2);
        return Array.from({ length: count + 1 }, (_, step) => {
            const middle = { x: start.x + (dx * step) / count, y: start.y + (dy * step) / count };
            const aside = { x: ((-dy / length) * width) / 2, y: ((dx / length) * width) / 2 };
            return { middle, aside };
        });
    });
    return {
        middle: steps.map(({ middle }) => middle),
        edges: steps.flatMap(({ middle, aside }) => [
            { x: middle.x + aside.x, y: middle.y + aside.y },
            { x: middle.x - aside.x, y: middle.y - aside.y },
        ]),
    };
}

/** The streams into the article and those out of it. */
const halvesOf = (ways: Way[], title: string) => [
    ways.filter(({ to }) => to === title),
    ways.filter(({ from }) => from === title),
];

test('only a phone held upright is tall', () => {
    expect(isTall(358, 690)).toBe(true);
    expect(isTall(780, 260)).toBe(false);
    expect(isTall(704, 860)).toBe(false);
});

for (const [name, [width, height]] of Object.entries(SCREENS)) {
    for (const title of TITLES) {
        const one = { ...article, title: { ...article.title, title } };
        const { titles, numbers, ways } = fillTallArticle(one, width, height, measure);
        const boxes = [...titles, ...numbers].map(({ box }) => box);

        test(`titles and numbers fit and can be read: ${name}, ${title}`, () => {
            for (const [i, box] of boxes.entries()) {
                expect(isOnScreen(box, width, height)).toBe(true);
                expect(boxes.slice(i + 1).every((other) => areApart(box, other, 0))).toBe(true);
            }
            expect(titles.every(({ size }) => size >= SMALLEST)).toBe(true);
        });

        test(`no stream runs over a title, a number or another stream: ${name}, ${title}`, () => {
            for (const half of halvesOf(ways, title)) {
                expect(half.length).toBeGreaterThan(2);
                const outlines = half.map(outlineOf);
                for (const [i, { middle, edges }] of outlines.entries()) {
                    expect(edges.every(({ x, y }) => isOnScreen({ x, y, width: 0, height: 0 }, width, height))).toBe(
                        true,
                    );
                    expect(edges.some((point) => boxes.some((box) => isInside(point, box)))).toBe(false);
                    for (const [n, other] of outlines.entries().drop(i + 1)) {
                        const nearest = Math.min(
                            ...middle.flatMap((a) => other.middle.map((b) => Math.hypot(a.x - b.x, a.y - b.y))),
                        );
                        expect(nearest).toBeGreaterThanOrEqual((half[i].width + half[n].width) / 2);
                    }
                }
            }
        });
    }
}

test('it reads from top to bottom: where readers came from, the article, where they went, the strongest first', () => {
    const { titles, ways } = fillTallArticle(article, 358, 690, measure);
    const [cat, ...rows] = titles;
    const above = rows.filter(({ box }) => box.y < cat.box.y);
    const below = rows.filter(({ box }) => box.y > cat.box.y);
    expect(above[0].title).toBe('Search engines');
    expect(below[0].title).toBe('Emu 0');
    const [into, out] = halvesOf(ways, 'Cat (animal)');
    expect(above.map(({ title }) => title)).toEqual(into.map(({ from }) => from));
    expect(below.map(({ title }) => title)).toEqual(out.map(({ to }) => to));
    for (const half of [above, below]) {
        const [clicks, places] = [half.map(({ clicks }) => clicks!), half.map(({ box }) => box.y)];
        expect(clicks).toEqual(clicks.toSorted((a, b) => b - a));
        expect(places).toEqual(places.toSorted((a, b) => a - b));
    }
});

test('each half has at most seven rows, however much room there is', () => {
    const short = Array.from({ length: 9 }, (_, i) => ({ title: `Hen ${i}`, clicks: 100 - i }));
    const { ways } = fillTallArticle({ ...article, incoming: short, outgoing: short }, 398, 1200, measure);
    expect(halvesOf(ways, 'Cat (animal)').map(({ length }) => length)).toEqual([7, 7]);
});

test('a stream is as wide as its clicks beside the others of its half, and never too thin to be seen', () => {
    const { ways } = fillTallArticle(
        { ...article, sources: { search: 90_000, external: 60_000, internal: 30_000, unknown: 1 } },
        358,
        690,
        measure,
    );
    const [into, out] = halvesOf(ways, 'Cat (animal)');
    expect(into[0].width / into[1].width).toBeCloseTo(1.5, 6);
    expect(out[0].width / out[1].width).toBeCloseTo(2, 6);
    expect(Math.min(...ways.map(({ width }) => width))).toBe(3);
});

test('an article that nobody left by a link still stands with its sources', () => {
    const { titles, ways } = fillTallArticle({ ...article, incoming: [], outgoing: [] }, 358, 690, measure);
    expect(titles).toHaveLength(5);
    expect(ways).toHaveLength(4);
});
