import { expect, test } from 'vite-plus/test';
import { type Box, type Point, areApart, boundsOf, middle, wider } from './boxes';
import { nearestPlace } from './nearestPlace';

const MARGIN = 3;
/** Pixels between the places that are tried one after another. */
const STEP = 2;
const movedBy = (boxes: Box[], { x, y }: Point) => boxes.map((box) => ({ ...box, x: box.x + x, y: box.y + y }));

/** Ten blocks of a wide box and a small one below it, each a little smaller than the one before. */
const blocksFor = (width: number, height: number) =>
    Array.from({ length: 10 }, (_, i): Box[] => {
        const part = 0.45 / Math.sqrt(i + 1);
        const big = { x: 0, y: 0, width: width * part, height: height * part * 0.4 };
        return [big, { x: 5, y: big.height + 2, width: big.width / 3, height: big.height / 2 }];
    });

test.each([
    [180, 320],
    [300, 200],
    [400, 130],
])('no free place is nearer to the target than the one that is found: %i × %i', (width, height) => {
    const standing: Box[] = [];
    let found = 0;
    for (const [i, boxes] of blocksFor(width, height).entries()) {
        const target = { x: width * (i % 2 ? 0.95 : 0.05), y: height / 2 };
        const taken = standing.map((box) => wider(box, MARGIN));
        const isFree = (by: Point) => {
            const all = boundsOf([...standing, ...movedBy(boxes, by)]);
            const rooms = movedBy(boxes, by).map((box) => wider(box, MARGIN));
            return (
                all.width <= width + 0.01 &&
                all.height <= height + 0.01 &&
                rooms.every((room) => taken.every((other) => areApart(room, other, -0.01)))
            );
        };
        const away = (by: Point) => {
            const { x, y } = middle(boundsOf(movedBy(boxes, by)));
            return Math.hypot((x - target.x) / width, (y - target.y) / height);
        };
        const rooms = boxes.map((box) => wider(box, MARGIN));
        const place = nearestPlace(boxes, rooms, standing, taken, target, width, height);
        // Where none is found, any free place would be nearer.
        const nearest = place === null ? Infinity : away(place) - 1e-6;
        let nearer = 0;
        for (let x = -width; x < 2 * width; x += STEP) {
            for (let y = -height; y < 2 * height; y += STEP) {
                nearer += away({ x, y }) < nearest && isFree({ x, y }) ? 1 : 0;
            }
        }
        expect(nearer).toBe(0);
        if (place === null) {
            continue;
        }
        found++;
        expect(isFree(place)).toBe(true);
        standing.push(...movedBy(boxes, place));
    }
    // So many that the later ones have to look for a gap.
    expect(found).toBeGreaterThan(6);
});
