import { expect, test } from 'vite-plus/test';
import { areApart, isInside, wider } from './boxes';
import { type Curve, flowsBetween, pairsBetween, pointOn, roomOfStream } from './flows';
import { type Placed } from './layout';

const SCREEN = { x: 0, y: 0, width: 500, height: 440 };

const placesOn = (curve: Curve) => Array.from({ length: 101 }, (_, i) => pointOn(curve, i / 100));

const at = (title: string, x: number): Placed => ({
    title,
    views: 1,
    peak: 1,
    lead: 'Cat',
    group: null,
    size: 20,
    weight: 400,
    words: [],
    box: { x, y: 0, width: 50, height: 20 },
});

test('clicks there and back are one stream between titles on the screen', () => {
    const clicks = [
        { from: 'Cat', to: 'Dog', clicks: 400 },
        { from: 'Emu', to: 'Cat', clicks: 300 },
        { from: 'Fox', to: 'Dog', clicks: 125 },
        { from: 'Dog', to: 'Cat', clicks: 100 },
    ];
    const flows = flowsBetween([at('Cat', 0), at('Dog', 200), at('Fox', 400)], clicks, SCREEN);
    expect(flows.map(({ from, to, there, back }) => [from, to, there, back])).toEqual([
        ['Cat', 'Dog', 400, 100],
        ['Fox', 'Dog', 125, 0],
    ]);
    // Four times as many clicks, a stream twice as wide.
    expect(flows[0].width).toBe(flows[1].width * 2);
});

test('the number of clicks never covers a title or another number', () => {
    const titles = [
        at('Cat', 0),
        at('Dog', 440),
        { ...at('Emu', 200), box: { x: 130, y: 0, width: 240, height: 300 } },
    ];
    const clicks = [
        { from: 'Cat', to: 'Dog', clicks: 400 },
        { from: 'Cat', to: 'Emu', clicks: 300 },
        { from: 'Emu', to: 'Dog', clicks: 200 },
    ];
    const places = flowsBetween(titles, clicks, SCREEN).flatMap(({ label }) => label ?? []);
    expect(places.length).toBeGreaterThan(0);
    const boxes = [...titles.map(({ box }) => box), ...places];
    for (const [i, a] of boxes.entries()) {
        expect(boxes.slice(i + 1).every((b) => areApart(a, b, 0))).toBe(true);
    }
});

test('a line goes around a title that stands in its way', () => {
    const clicks = [{ from: 'Cat', to: 'Dog', clicks: 1 }];
    const [free] = flowsBetween([at('Cat', 0), at('Dog', 400)], clicks, SCREEN);
    const wall = { ...at('Emu', 180), box: { x: 180, y: 0, width: 50, height: 60 } };
    const [around] = flowsBetween([at('Cat', 0), at('Dog', 400), wall], clicks, SCREEN);
    const isThrough = ({ curve }: typeof free) => placesOn(curve).some((point) => isInside(point, wall.box));
    expect(isThrough(free)).toBe(true);
    expect(isThrough(around)).toBe(false);
});

test('a line stays on the screen', () => {
    const clicks = [{ from: 'Cat', to: 'Dog', clicks: 1 }];
    // At the upper edge one of the two directions would bend out of the screen.
    for (const places of [
        [at('Cat', 0), at('Dog', 400)],
        [at('Cat', 400), at('Dog', 0)],
    ]) {
        const [flow] = flowsBetween(places, clicks, SCREEN);
        const { start, bend, end } = flow.curve;
        expect(Math.min(start.y, bend.y, end.y)).toBeGreaterThanOrEqual(0);
    }
});

test('a number stands only on its own stream', () => {
    // Two streams that cross near the middle, where their long numbers would stand first.
    const titles = [at('Cat', 0), at('Dog', 440), at('Emu', 440), at('Fox', 0)].map((title, i) => ({
        ...title,
        box: { ...title.box, y: [40, 400, 40, 400][i] },
    }));
    const clicks = [
        { from: 'Cat', to: 'Dog', clicks: 4_000_000 },
        { from: 'Fox', to: 'Emu', clicks: 3_000_000 },
    ];
    const flows = flowsBetween(titles, clicks, SCREEN);
    expect(flows).toHaveLength(2);
    for (const { label } of flows) {
        const streams = flows.filter(({ curve }) => placesOn(curve).some((point) => isInside(point, label!)));
        expect(streams.length).toBe(1);
    }
});

test('a stream begins outside its title, also beside a wide one, and does not run back into it', () => {
    const wide = { ...at('Cat', 0), box: { x: 0, y: 100, width: 300, height: 180 } };
    const narrow = { ...at('Dog', 360), box: { x: 360, y: 180, width: 60, height: 20 } };
    const [{ curve }] = flowsBetween([wide, narrow], [{ from: 'Cat', to: 'Dog', clicks: 1 }], SCREEN);
    expect(placesOn(curve).filter((point) => isInside(point, wide.box) || isInside(point, narrow.box))).toEqual([]);
    expect(curve.start.x).toBeLessThan(curve.end.x);
});

test('at most twelve streams are shown, the strongest first', () => {
    const names = Array.from({ length: 14 }, (_, i) => `Cat ${i}`);
    const clicks = names.slice(1).map((to, i) => ({ from: names[0], to, clicks: 100 + i }));
    const pairs = pairsBetween(
        names.map((title) => ({ title })),
        clicks,
    );
    expect(pairs.map(({ there }) => there)).toEqual([112, 111, 110, 109, 108, 107, 106, 105, 104, 103, 102, 101]);
});

test('between two titles there is room for the widest stream or for its number, whichever is bigger', () => {
    const titles = [at('Cat', 0), at('Dog', 200)];
    const roomFor = (width: number, height: number) =>
        roomOfStream(titles, [{ from: 'Cat', to: 'Dog', clicks: 123_456 }], width, height);
    // Seven characters of 8 px, on a line of 18 px.
    expect(roomFor(270, 600)).toEqual({ width: 56, height: 18 });
    expect(roomFor(1800, 1440)).toEqual({ width: 80, height: 80 });
    expect(roomOfStream(titles, [], 1800, 1440)).toEqual({ width: 0, height: 0 });
});

test('a stream that cannot go around a title is marked', () => {
    const wall = { ...at('Emu', 200), box: { x: 200, y: 0, width: 50, height: 440 } };
    const clicks = [{ from: 'Cat', to: 'Dog', clicks: 1 }];
    expect(flowsBetween([at('Cat', 0), at('Dog', 400), wall], clicks, SCREEN)[0].isInTheWay).toBe(true);
    expect(flowsBetween([at('Cat', 0), at('Dog', 400)], clicks, SCREEN)[0].isInTheWay).toBe(false);
});

test('a stream counts as running over a title that only its edge touches, and bends away from it', () => {
    const clicks = [{ from: 'Cat', to: 'Dog', clicks: 1 }];
    const ends = [at('Cat', 0), at('Dog', 440)].map((title) => ({ ...title, box: { ...title.box, y: 200 } }));
    const [{ curve, width }] = flowsBetween(ends, clicks, SCREEN);
    const lowest = Math.max(...placesOn(curve).map(({ y }) => y));
    // It begins a few pixels below the middle line of the stream, which is 24 px wide.
    const beside = { ...at('Emu', 200), box: { x: 200, y: lowest + 4, width: 90, height: 14 } };
    const [flow] = flowsBetween([...ends, beside], clicks, SCREEN);
    expect(placesOn(flow.curve).filter((point) => isInside(point, wider(beside.box, width / 2)))).toEqual([]);
    // Between two walls there is no other way.
    const above = { ...at('Fox', 200), box: { x: 200, y: 0, width: 90, height: lowest - 4 } };
    const below = { ...beside, box: { ...beside.box, height: 440 - lowest - 4 } };
    expect(flowsBetween([...ends, above, below], clicks, SCREEN)[0].isInTheWay).toBe(true);
});
