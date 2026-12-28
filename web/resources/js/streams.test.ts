import { expect, test } from 'vite-plus/test';
import type { Way } from './flows';
import { edgeOf, placeIn, streamsOf } from './streams';

const way = (more: Partial<Way>): Way => ({
    from: 'Cat',
    to: 'Dog',
    there: 100,
    back: 0,
    width: 10,
    points: [
        { x: 0, y: 0 },
        { x: 100, y: 0 },
    ],
    isInTheWay: false,
    ...more,
});
const long = [
    { x: 0, y: 0 },
    { x: 300, y: 0 },
];
const counts = (ways: Way[], most: number) => streamsOf(ways, most).map(({ particles }) => particles.length);

test('as many particles pass by in a stream as its clicks say, however long it is', () => {
    // Three times as many clicks both ways, and three times as long.
    expect(counts([way({}), way({ there: 200, back: 100 }), way({ points: long })], 700)).toEqual([100, 300, 300]);
    // A weak stream still shows that somebody went there.
    expect(counts([way({ there: 100_000 }), way({ there: 1 })], 700)).toEqual([700, 2]);
});

test('streams that turn a corner are compared by their widths, because each half has a scale of its own', () => {
    const ways = [way({ isBent: true, width: 5 }), way({ isBent: true, width: 15, there: 1 })];
    expect(counts(ways, 400)).toEqual([100, 300]);
});

test('a particle keeps to the piece of the way it is on, at its side of the stream', () => {
    // Along the top, and then down at the right.
    const points = [
        { x: 0, y: 0 },
        { x: 100, y: 0 },
        { x: 100, y: 300 },
    ];
    const [stream] = streamsOf([way({ points })], 10);
    expect(placeIn(stream, 0.125, 0)).toEqual({ x: 50, y: 0 });
    expect(placeIn(stream, 0.125, 1)).toEqual({ x: 50, y: 5 });
    expect(placeIn(stream, 0.625, 0)).toEqual({ x: 100, y: 150 });
    expect(placeIn(stream, 0.625, 1)).toEqual({ x: 95, y: 150 });
    expect(placeIn(stream, 1, 0)).toEqual({ x: 100, y: 300 });
    // The width of a stream of an article is measured up and down.
    const [upright] = streamsOf([way({ upright: true, points: [points[0], { x: 100, y: 100 }] })], 10);
    expect(placeIn(upright, 0.5, 1)).toEqual({ x: 50, y: 55 });
});

test('a stream appears over a longer way the wider it is, but never over more than nearly half of it', () => {
    const edgesOf = (ways: Way[]) => streamsOf(ways, 10).map(edgeOf);
    const [thin, wide, short] = edgesOf([way({ points: long }), way({ points: long, width: 40 }), way({ width: 90 })]);
    expect(wide).toBeGreaterThan(thin);
    expect(short).toBeCloseTo(45);
});
