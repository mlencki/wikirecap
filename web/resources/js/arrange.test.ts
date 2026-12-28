import { expect, test } from 'vite-plus/test';
import { type Point, areApart, isInside, middle, wider } from './boxes';
import { arrange } from './arrange';
import { type Flow, flowsBetween, pointsOn } from './flows';
import type { Title } from './generated/Title';
import { fillStory } from './fill';
import { type Placed, moved, place } from './layout';

const WORD_SPACE = 0.25;
const measure = (text: string) => text.length * 0.5 - (text.split(' ').length - 1) * (0.5 - WORD_SPACE);
const NAMES = ['Cat', 'Café', 'Dog and cat (film)', 'Emu', 'Fox hunting', 'Gnu', 'Hen', 'Ibis', 'Jay', 'Koala'];
const titles: Title[] = NAMES.map((title, i) => ({ title, views: 90_000 / (i + 1), peak: 10, daily: [] }));
/** Everybody goes to the lead, and there is a ring of clicks between the others. */
const clicks = NAMES.slice(1).flatMap((title, i) => [
    { from: 'Cat', to: title, clicks: 900 - i * 50 },
    { from: title, to: NAMES[((i + 4) % 9) + 1], clicks: 300 - i * 10 },
]);

/** How many times streams run over other titles, and over each other away from a title they share. */
function crossings(flows: Flow[], placed: Placed[]) {
    const ways = flows.map((flow) => ({
        ...flow,
        points: pointsOn(flow.curve),
    }));
    const count = { titles: 0, streams: 0 };
    for (const [i, { from, to, width, points }] of ways.entries()) {
        count.titles += placed.filter(
            ({ title, box }) => title !== from && title !== to && points.some((point) => isInside(point, box)),
        ).length;
        const middle = points.slice(5, -5);
        count.streams += ways.slice(i + 1).filter((other) => {
            const near = (width + other.width) / 2;
            return middle.some(({ x, y }) =>
                other.points.slice(5, -5).some((point) => Math.hypot(point.x - x, point.y - y) < near),
            );
        }).length;
    }
    return count;
}

/** How long the streams are together, each as many times as it is wide. */
const lengthOf = (flows: Flow[]) =>
    flows.reduce(
        (sum, { width, curve: { start, end } }) => sum + width * Math.hypot(end.x - start.x, end.y - start.y),
        0,
    );

test.each([
    [1280, 720],
    [360, 640],
    [800, 290],
])('streams between linked titles become shorter and cross less: %d × %d', (width, height) => {
    const before = fillStory(titles, clicks, width, height, measure);
    const after = arrange(before, clicks, width, height, measure);
    const screen = { x: 0, y: 0, width, height };
    expect(after.map(({ title }) => title)).toEqual(before.map(({ title }) => title));
    const bad = (placed: typeof before) => crossings(flowsBetween(placed, clicks, screen), placed);
    expect(lengthOf(flowsBetween(after, clicks, screen))).toBeLessThan(lengthOf(flowsBetween(before, clicks, screen)));
    expect(bad(after).titles).toBeLessThanOrEqual(bad(before).titles);
    expect(bad(after).titles + bad(after).streams).toBeLessThan(bad(before).titles + bad(before).streams);
    for (const [i, { box }] of after.entries()) {
        expect(Math.min(box.x, box.y)).toBeGreaterThanOrEqual(-0.01);
        expect(box.x + box.width).toBeLessThanOrEqual(width + 0.01);
        expect(box.y + box.height).toBeLessThanOrEqual(height + 0.01);
        expect(after.slice(i + 1).every((other) => areApart(box, other.box, 0))).toBe(true);
    }
});

test('two joined titles stand nearer to each other than to a third', () => {
    const alike = ['Cat', 'Dog', 'Emu'].map((title): Title => ({ title, views: 9000, peak: 10, daily: [] }));
    // Not the first title: the lead stands in the middle, where it is near to both others without any stream.
    const joined = [{ from: 'Dog', to: 'Emu', clicks: 900 }];
    const placed = arrange(fillStory(alike, joined, 360, 640, measure), joined, 360, 640, measure);
    const [cat, dog, emu] = placed.map(({ box }) => middle(box));
    const distance = (a: Point, b: Point) => Math.hypot(a.x - b.x, a.y - b.y);
    expect(placed.map(({ title }) => title)).toEqual(['Cat', 'Dog', 'Emu']);
    expect(distance(dog, emu)).toBeLessThan(distance(dog, cat));
    expect(distance(dog, emu)).toBeLessThan(distance(emu, cat));
});

test('the same story always looks the same', () => {
    const before = fillStory(titles, clicks, 1400, 780, measure);
    const after = arrange(before, clicks, 1400, 780, measure);
    expect(after).not.toEqual(before);
    expect(arrange(before, clicks, 1400, 780, measure)).toEqual(after);
});

test('titles never come closer than the word spaces between them', () => {
    const [width, height, size] = [840, 300, 80];
    const at = (name: string, x: number, y: number) => {
        const placed = place({ title: name, views: 6400, peak: 10, daily: [] }, 'Cat', [name], size, measure);
        return moved(placed, x - placed.box.width / 2, y - placed.box.height / 2);
    };
    // They fill so much of the screen that moving them brings some close together.
    const crowd = [at('Cat', 260, 200), at('Dog', 420, 100), at('Emu', 100, 100), at('Fox', 660, 250)];
    const joined = [
        { from: 'Cat', to: 'Dog', clicks: 900 },
        { from: 'Emu', to: 'Fox', clicks: 900 },
    ];
    const after = arrange(crowd, joined, width, height, measure);
    expect(after).not.toEqual(crowd);
    for (const [i, { box }] of after.entries()) {
        expect(after.slice(i + 1).every((other) => areApart(box, other.box, 2 * WORD_SPACE * size - 0.01))).toBe(true);
    }
});

test.each([
    [740, 900],
    [800, 290],
    [1400, 780],
])(
    'where the page leaves room, titles keep half a stream and two word spaces away from the streams of others: %d × %d',
    (width, height) => {
        // On a page filled to its capacity, as on a phone, a title can stand nearer: that counts against a place, but does not rule it out.
        // Read almost alike, and all joined to the first one by streams of the same strength.
        const alike = titles.map((title, i) => ({ ...title, views: 90_000 / (i + 1) ** 0.3 }));
        const star = NAMES.slice(1).map((to) => ({ from: 'Cat', to, clicks: 900 }));
        const [lead, ...others] = arrange(fillStory(alike, star, width, height, measure), star, width, height, measure);
        expect(others).toHaveLength(NAMES.length - 1);
        // The strongest stream is an eighteenth of the shorter side wide.
        const half = Math.min(width, height) / 18 / 2;
        for (const end of others) {
            const [from, to] = [middle(lead.box), middle(end.box)];
            const way = Array.from({ length: 101 }, (_, i) => ({
                x: from.x + ((to.x - from.x) * i) / 100,
                y: from.y + ((to.y - from.y) * i) / 100,
            })).filter((point) => !isInside(point, lead.box) && !isInside(point, end.box));
            const near = others.filter(
                (other) =>
                    other !== end &&
                    way.some((point) => isInside(point, wider(other.box, half + 2 * WORD_SPACE * other.size))),
            );
            expect(near.map(({ title }) => title)).toEqual([]);
        }
    },
);
