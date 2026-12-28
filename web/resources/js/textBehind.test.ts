import { expect, test } from 'vite-plus/test';
import type { Placed } from './layout';
import { DRIFT, GAP, type Place, ROW_HEIGHT, lineOf, reserve, writeRow } from './textBehind';

/** As if every letter were as wide as the others. */
const widthOf = (title: string) => title.length * 5;
const area = { width: 1000, height: 400 };
const atRest = [0, 0];
const REACH = 200;

const title = (name: string, x: number, y: number, size = 20): Placed => ({
    title: name,
    views: 1000,
    peak: 100,
    lead: name,
    group: null,
    size,
    weight: 400,
    box: { x, y, width: name.length * size * 0.5, height: size },
    words: [{ text: name, x, y }],
});
/** The middle of a title and of its place in the text, across. */
const middleOf = ({ x, width }: { x: number; width: number }) => x + width / 2;

/** Many titles of different lengths. */
const list = Array.from(
    { length: 60 },
    (_, i) => `${['Cat', 'Café', 'Dog and hen', 'Emu in the mountains'][i % 4]} ${i}`,
);

/** The whole text of a page, row by row. */
function written(titles: Placed[], shifts = atRest, running = list) {
    const reserved = reserve(titles, widthOf, shifts, area);
    const rows: Place[][] = [];
    let next = 0;
    for (let row = 0; row * ROW_HEIGHT < area.height; row++) {
        const own = reserved.filter((place) => place.row === row);
        const filled = writeRow(row, own, running, next, area.width + DRIFT, widthOf);
        next = filled.next;
        rows.push(filled.places);
    }
    return { reserved, rows };
}

const cloud = [
    title('Cat', 450, 180, 60),
    // Side by side and one above another, longer in one line than their room.
    title('Emu in the mountains 3', 300, 100, 14),
    title('Dog and hen 2', 320, 116, 14),
    title('Café in the old town', 340, 100, 14),
    title('Fox', 0, 0),
    title('Gnu', 970, 380),
];

test('every title of the page gets a place right behind its middle, and no two of them overlap', () => {
    const shifts = [-40, -200];
    const reserved = reserve(cloud, widthOf, shifts, area);
    expect(reserved.map((place) => place.title).toSorted()).toEqual(cloud.map((one) => one.title).toSorted());
    for (const place of reserved) {
        const { box } = cloud.find((one) => one.title === place.title)!;
        const left = place.x + shifts[place.row % 2];
        expect(left).toBeGreaterThanOrEqual(0);
        expect(left + place.width).toBeLessThanOrEqual(area.width);
        // No other title is in these rows.
        expect(left + place.width / 2).toBeCloseTo(middleOf(box));
        // At most the next row but one when the nearest are taken.
        expect(Math.abs(place.row * ROW_HEIGHT - box.y - box.height / 2)).toBeLessThan(2 * ROW_HEIGHT);
        for (const other of reserved.filter((one) => one !== place && one.row === place.row)) {
            expect(Math.abs(middleOf(place) - middleOf(other))).toBeGreaterThanOrEqual(
                (place.width + other.width) / 2 + GAP - 0.001,
            );
        }
    }
});

test('a title at the bottom edge rises from a row that is whole, because on a phone nothing is drawn below it', () => {
    // From four rows and nothing below them to four rows and nearly a fifth.
    for (let below = 0; below < ROW_HEIGHT; below++) {
        const screen = { width: 1000, height: 4 * ROW_HEIGHT + below };
        const cat = title('Cat', 500, screen.height - 20);
        expect(reserve([cat], widthOf, atRest, screen)[0].row).toBe(3);
        // Also where the running text goes on below the edge.
        const cut = [{ title: 'Cat', row: 4, x: 500, width: 15 }];
        expect(lineOf(cat, cut, widthOf, atRest, screen, REACH).y).toBe(3 * ROW_HEIGHT);
    }
});

test('a title gets the nearest free piece of a row when another one stands behind it', () => {
    // Right on row 6, so the rows above and below are 17 px away, and beside Cat there is room from x = 118.5 on.
    const cat = title('Cat', 85, 97.5);
    const [, near] = reserve([cat, title('Dog', 95, 97.5)], widthOf, atRest, area);
    expect(near).toMatchObject({ row: 6, x: 118.5 });
    const [, below] = reserve([cat, title('Dog', 90, 98)], widthOf, atRest, area);
    expect(below).toMatchObject({ row: 7, x: 97.5 });
});

test('a title gets no piece that is too short for it', () => {
    // Between the first two there are 105 px, and the third one is 110 px long.
    const crowded = [title('Cat', 85, 100), title('Dog', 227, 100), title('Emu in the mountains 3', 61, 100)];
    expect(reserve(crowded, widthOf, atRest, area).map(({ row, x }) => [row, x])).toEqual([
        [6, 92.5],
        [6, 234.5],
        [7, 116],
    ]);
    expect(reserve([title('Cat '.repeat(60), 0, 100)], widthOf, atRest, area)).toEqual([]);
});

test('a place readers came from is not written into the text of titles', () => {
    expect(reserve([{ ...title('Search engines', 100, 100), isSource: true }], widthOf, atRest, area)).toEqual([]);
});

test('the first title of a row stands exactly in its place, the next ones at most half a running title away', () => {
    const longest = Math.max(...list.map(widthOf));
    const reserved = [
        { title: 'Fox', row: 0, x: 90, width: 15 },
        { title: 'Gnu', row: 0, x: 400, width: 15 },
        { title: 'Hen', row: 0, x: 710, width: 15 },
    ];
    // Wherever in the list the row begins.
    for (const next of list.keys()) {
        const { places } = writeRow(0, reserved, list, next, area.width, widthOf);
        const [first, ...others] = reserved.map(({ title, x }) => places.find((place) => place.title === title)!.x - x);
        expect(first).toBeCloseTo(0);
        for (const away of others) {
            expect(Math.abs(away)).toBeLessThanOrEqual((longest + GAP) / 2);
        }
    }
});

test('the text has no hole: it begins before the edge, ends after it, and has one gap everywhere', () => {
    for (const row of written(cloud).rows) {
        expect(row[0].x).toBeLessThanOrEqual(0);
        expect(row.at(-1)!.x + row.at(-1)!.width + GAP).toBeGreaterThanOrEqual(area.width + DRIFT);
        for (const [i, { x }] of row.slice(1).entries()) {
            expect(x - row[i].x - row[i].width).toBeCloseTo(GAP);
        }
    }
});

test('the list runs on in its order between the titles of the page, and no title stands twice in their rows', () => {
    const { reserved, rows } = written(cloud);
    const own = new Set(reserved.map((place) => place.title));
    const running = rows.flat().filter((place) => !own.has(place.title));
    const others = list.filter((name) => !own.has(name));
    expect(running.map((place) => place.title)).toEqual(running.map((_, i) => others[i % others.length]));
    for (const row of rows.filter((places) => places.some((place) => own.has(place.title)))) {
        const names = row.map((place) => place.title).filter((name) => own.has(name));
        expect(new Set(names).size).toBe(names.length);
    }
});

test('a title rises from the nearest place where it is written, where the rows have drifted to', () => {
    const places: Place[] = [
        { title: 'Cat', row: 1, x: 300, width: 15 },
        { title: 'Cat', row: 0, x: 100, width: 15 },
        { title: 'Dog', row: 0, x: 270, width: 15 },
    ];
    const cat = title('Cat', 270, 10);
    expect(lineOf(cat, places, widthOf, atRest, area, REACH)).toEqual({ x: 300, y: ROW_HEIGHT, width: 15 });
    expect(lineOf(cat, places, widthOf, [150, -250], area, REACH)).toEqual({ x: 250, y: 0, width: 15 });
});

test('a title that is not written near its place rises from the row behind it', () => {
    const cat = title('Cat', 800, 200);
    const behind = { x: 807.5, y: 12 * ROW_HEIGHT, width: 15 };
    expect(lineOf(cat, [], widthOf, atRest, area, REACH)).toEqual(behind);
    // Too far to be behind it.
    const far = [{ title: 'Cat', row: 12, x: 800 - REACH, width: 15 }];
    expect(lineOf(cat, far, widthOf, atRest, area, REACH)).toEqual(behind);
    // Partly outside the screen.
    const cut = [{ title: 'Cat', row: 12, x: 990, width: 15 }];
    expect(lineOf(cat, cut, widthOf, atRest, area, REACH)).toEqual(behind);
    const drifted = [{ title: 'Cat', row: 12, x: 5, width: 15 }];
    expect(lineOf(title('Cat', 0, 200), drifted, widthOf, [-10, 0], area, REACH).x).toBe(7.5);
});

test('the row behind a title at an edge is on the screen, and so is the whole line', () => {
    // Narrower than its line, as a title that is written upright.
    const upright = (x: number) => ({ ...title('Cat', x, 200), box: { x, y: 170, width: 6, height: 80 } });
    const behind = (one: Placed) => lineOf(one, [], widthOf, atRest, area, REACH);
    expect(behind(upright(0)).x).toBe(0);
    expect(behind(upright(area.width - 6)).x).toBe(area.width - 15);
    // The last whole row of 400 px.
    expect(behind(title('Cat', 500, 390)).y).toBe(22 * ROW_HEIGHT);
});
