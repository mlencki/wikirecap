import { type Size, middle } from './boxes';
import type { Placed } from './layout';

/** The font size and the height of a row of the text behind, in pixels. */
export const ROW_SIZE = 11;
export const ROW_HEIGHT = 17;
/** Between two titles of a row. */
export const GAP = ROW_SIZE;
/** How far the rows slide, in pixels. */
export const DRIFT = 240;

/** Where a title is written in the text behind, in the coordinates of its picture. */
export interface Place {
    title: string;
    /** Even and odd rows are two pictures, which slide in opposite directions. */
    row: number;
    x: number;
    width: number;
}

/** A title as one line of the text behind, in the coordinates of `main`. */
export interface Line {
    x: number;
    /** The top of the row. */
    y: number;
    width: number;
}

/** Gives the width of a title in the type of the text behind. */
type WidthOf = (title: string) => number;

/** The last row that is whole. On a phone nothing is seen below it (`.background` in app.css). */
const lastRow = (height: number) => Math.floor(height / ROW_HEIGHT) - 1;

const between = (least: number, wanted: number, most: number) => Math.max(least, Math.min(most, wanted));

/**
 * Finds for every title of a page a free piece of a row, as near behind its place as there is one. `shifts` says how
 * far the pictures of the even and the odd rows are from the left edge of `main` now.
 */
export function reserve(titles: Placed[], widthOf: WidthOf, shifts: number[], { width, height }: Size): Place[] {
    const reserved: Place[] = [];
    for (const { title, box, isSource } of titles) {
        // The text is made of titles of articles.
        if (isSource) {
            continue;
        }
        const own = widthOf(title);
        const { x, y } = middle(box);
        let best: Place | null = null;
        let nearest = Infinity;
        for (let row = 0; row <= lastRow(height); row++) {
            const [left, right] = [-shifts[row % 2], width - shifts[row % 2]];
            const taken = reserved.filter((place) => place.row === row).toSorted((a, b) => a.x - b.x);
            // Every free piece of the row begins after one title and ends before the next.
            const begins = [left, ...taken.map((place) => place.x + place.width + GAP)];
            const ends = [...taken.map((place) => place.x - GAP), right];
            for (const [i, begin] of begins.entries()) {
                if (ends[i] - begin < own) {
                    continue;
                }
                const place = { title, row, x: between(begin, left + x - own / 2, ends[i] - own), width: own };
                const away = Math.hypot(place.x + own / 2 - left - x, row * ROW_HEIGHT + ROW_SIZE / 2 - y);
                if (away < nearest) {
                    [best, nearest] = [place, away];
                }
            }
        }
        if (best) {
            reserved.push(best);
        }
    }
    return reserved;
}

/**
 * Writes one row: the running list in its order, from `next` on, and between its titles those of the page, each before
 * or after a running title, wherever it is nearer to the place reserved for it. So the gaps are the same everywhere.
 */
export function writeRow(
    row: number,
    reserved: Place[],
    list: string[],
    next: number,
    end: number,
    widthOf: WidthOf,
): { places: Place[]; next: number } {
    const own = reserved.toSorted((a, b) => a.x - b.x);
    const names = new Set(own.map(({ title }) => title));
    // A title of the page is not written a second time in its row.
    const running = (from: number) => {
        while (names.has(list[from % list.length])) {
            from++;
        }
        return from;
    };
    const titleAt = (i: number) => list[i % list.length];

    // Every row begins somewhere else, or the left edge would be a straight line.
    let x = -((next * 37) % 90);
    if (own.length > 0) {
        // And so that the first title of the page then stands exactly in its place.
        x = own[0].x;
        for (let i = running(next); x > 0; i = running(i + 1)) {
            x -= widthOf(titleAt(i)) + GAP;
        }
    }
    const places: Place[] = [];
    const write = (title: string) => {
        const width = widthOf(title);
        places.push({ title, row, x, width });
        x += width + GAP;
    };
    while (x < end) {
        next = running(next);
        const title = titleAt(next);
        const after = x + widthOf(title) + GAP;
        if (own.length > 0 && own[0].x - x < after - own[0].x) {
            write(own.shift()!.title);
        } else {
            write(title);
            next++;
        }
    }
    return { places, next };
}

/**
 * The line of the text from which a title rises and to which it goes back: the nearest place where it is written and
 * can be seen, or else, when there is none within `reach`, the row behind it.
 */
export function lineOf(
    { title, box }: Placed,
    places: Place[],
    widthOf: WidthOf,
    shifts: number[],
    { width, height }: Size,
    reach: number,
): Line {
    const { x, y } = middle(box);
    const own = widthOf(title);
    let line = {
        x: between(0, x - own / 2, width - own),
        y: between(0, Math.round((y - ROW_SIZE / 2) / ROW_HEIGHT), lastRow(height)) * ROW_HEIGHT,
        width: own,
    };
    let nearest = reach;
    for (const place of places.filter(({ row }) => row <= lastRow(height))) {
        const left = place.x + shifts[place.row % 2];
        const top = place.row * ROW_HEIGHT;
        const away = Math.hypot(left + own / 2 - x, top + ROW_SIZE / 2 - y);
        if (place.title === title && left >= 0 && left + own <= width && away < nearest) {
            nearest = away;
            line = { x: left, y: top, width: own };
        }
    }
    return line;
}
