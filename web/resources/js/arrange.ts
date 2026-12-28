import type { Clicks } from './generated/Clicks';
import { middle } from './boxes';
import { type Pair, pairsBetween, roomOfStream, strengthOf, widthOfStream } from './flows';
import { type Measure, type Placed, MARGIN, WIDE_MARGIN, moved, spread, wordSpaceOf } from './layout';

/*
 * Moves the titles of a story so that their streams are short and cross neither other titles nor each other.
 * Simulated annealing after Davidson and Harel, "Drawing graphs nicely using simulated annealing" (1996):
 * thousands of small random changes, where a worse one is sometimes accepted, but less and less often.
 * Streams that cross are what makes such a drawing hardest to follow.
 */

type Numbers = Float64Array;

const MOVES = 6000;
/* None of the numbers from here to JUMP was measured: they were chosen by eye. */

/** What is wrong with a picture, and how much. Lengths are in parts of the shorter side of the screen. */
const PENALTY = {
    long: 1.2,
    short: 6,
    throughTitle: 4,
    crossing: 2.5,
    sameDirection: 1.5,
    emptyEdge: 1.2,
    leadAside: 1.2,
    crowd: 0.004,
};
/** The length of a stream counts by this and its strength, so that weak ones are kept short too. */
const EVERY_LENGTH = 0.4;
/** Two streams that leave a title at a smaller angle have almost the same direction. In radians, about 34 degrees. */
const SMALLEST_ANGLE = 0.6;
/** A picture worse by this is still accepted in about one of three cases at the beginning. It falls to 0. */
const HOTTEST = 0.6;
/** The span within which a title moves a little, in parts of the screen: at the end, and so much more at the beginning. */
const REACH = { end: 0.02, more: 0.4 };

/** The chance that a move swaps two titles, and the chance that it puts one anywhere. Otherwise one moves a little. */
const SWAP = 0.12;
const JUMP = 0.13;

/** The titles by number. Plain arrays, because they are read and changed thousands of times. */
interface Picture {
    width: number;
    height: number;
    /** Middles. */
    x: Numbers;
    y: Numbers;
    /** Half sizes. */
    w: Numbers;
    h: Numbers;
    wordSpace: Numbers;
}

/** The streams by number, the strongest first. */
interface Streams {
    /** The numbers of the titles at the ends. */
    from: number[];
    to: number[];
    /** From 0 to 1. */
    strength: number[];
    /** In pixels. */
    width: number[];
    /**
     * A shorter one would have no room for itself or its number. In pixels, and the same in every direction: with less
     * between titles that stand above each other more streams cross on a phone.
     */
    shortest: number;
    /** The ends of every stream, at the edges of its titles. They change with the picture. */
    ax: Numbers;
    ay: Numbers;
    bx: Numbers;
    by: Numbers;
}

export function arrange(titles: Placed[], clicks: Clicks[], width: number, height: number, measure: Measure): Placed[] {
    const pairs = pairsBetween(titles, clicks);
    if (pairs.length === 0) {
        return titles;
    }
    const picture: Picture = {
        width,
        height,
        x: Float64Array.from(titles, ({ box }) => middle(box).x),
        y: Float64Array.from(titles, ({ box }) => middle(box).y),
        w: Float64Array.from(titles, ({ box }) => box.width / 2),
        h: Float64Array.from(titles, ({ box }) => box.height / 2),
        wordSpace: Float64Array.from(titles, (title) => wordSpaceOf(title, measure)),
    };
    const shortest = roomOfStream(titles, clicks, width, height).width;
    const best = bestPlaces(picture, streamsOf(titles, pairs, picture, shortest));
    const arranged = titles.map((title, i) => {
        const { x, y } = middle(title.box);
        return moved(title, best.x[i] - x, best.y[i] - y);
    });
    return spread(arranged, width, height);
}

function streamsOf(titles: Placed[], pairs: Pair[], picture: Picture, shortest: number): Streams {
    const number = new Map(titles.map(({ title }, i) => [title, i]));
    const ends = () => new Float64Array(pairs.length);
    return {
        from: pairs.map((pair) => number.get(pair.from)!),
        to: pairs.map((pair) => number.get(pair.to)!),
        strength: pairs.map((pair) => strengthOf(pair, pairs[0])),
        width: pairs.map((pair) => widthOfStream(pair, pairs[0], picture.width, picture.height)),
        shortest,
        ax: ends(),
        ay: ends(),
        bx: ends(),
        by: ends(),
    };
}

/** Tries thousands of moves and gives the middles of the titles in the best picture seen. */
function bestPlaces(picture: Picture, streams: Streams): { x: Numbers; y: Numbers } {
    const { width, height, x, y, w, h } = picture;
    const random = randomNumbers();
    let now = badness(picture, streams);
    let best = { bad: now, x: x.slice(), y: y.slice() };
    for (let move = 0; move < MOVES; move++) {
        const heat = (1 - move / MOVES) ** 2;
        const i = Math.floor(random() * x.length);
        const j = Math.floor(random() * x.length);
        const [oldX, oldY, otherX, otherY] = [x[i], y[i], x[j], y[j]];
        const kind = random();
        if (kind < SWAP && i !== j) {
            [x[i], y[i], x[j], y[j]] = [otherX, otherY, oldX, oldY];
        } else if (kind < SWAP + JUMP) {
            x[i] = w[i] + random() * (width - 2 * w[i]);
            y[i] = h[i] + random() * (height - 2 * h[i]);
        } else {
            const reach = REACH.end + REACH.more * heat;
            x[i] += (random() - 0.5) * width * reach;
            y[i] += (random() - 0.5) * height * reach;
        }
        const next = isFree(picture, i) && isFree(picture, j) ? badness(picture, streams) : Infinity;
        if (next < now || random() < Math.exp((now - next) / (HOTTEST * heat + 1e-6))) {
            now = next;
            if (now < best.bad) {
                best = { bad: now, x: x.slice(), y: y.slice() };
            }
        } else {
            [x[j], y[j]] = [otherX, otherY];
            [x[i], y[i]] = [oldX, oldY];
        }
    }
    return best;
}

/**
 * The title is on the screen and not nearer to another than two texts may be. The room planned for the streams is not
 * kept free between all titles: the page is full with it, so hardly any title could move.
 */
function isFree({ width, height, x, y, w, h, wordSpace }: Picture, i: number): boolean {
    if (x[i] < w[i] || y[i] < h[i] || x[i] > width - w[i] || y[i] > height - h[i]) {
        return false;
    }
    for (let j = 0; j < x.length; j++) {
        const gap = MARGIN * (wordSpace[i] + wordSpace[j]);
        if (j !== i && Math.abs(x[i] - x[j]) < w[i] + w[j] + gap && Math.abs(y[i] - y[j]) < h[i] + h[j] + gap) {
            return false;
        }
    }
    return true;
}

/** Everything that is wrong with a picture, in one number. */
function badness(picture: Picture, streams: Streams): number {
    let bad = badTitles(picture);
    for (let e = 0; e < streams.from.length; e++) {
        // The ends of the earlier streams are already those of this picture.
        joinTitles(picture, streams, e);
        bad += badWay(picture, streams, e);
        for (let f = 0; f < e; f++) {
            bad += badMeeting(picture, streams, e, f);
        }
    }
    return bad;
}

/** The lead away from the middle, titles close together, and empty edges of the screen. */
function badTitles({ width, height, x, y, w, h }: Picture): number {
    const unit = Math.min(width, height);
    let bad = (PENALTY.leadAside * Math.hypot(x[0] - width / 2, y[0] - height / 2)) / unit;
    let [left, top, right, bottom] = [width, height, 0, 0];
    for (let i = 0; i < x.length; i++) {
        left = Math.min(left, x[i] - w[i]);
        top = Math.min(top, y[i] - h[i]);
        right = Math.max(right, x[i] + w[i]);
        bottom = Math.max(bottom, y[i] + h[i]);
        for (let j = 0; j < i; j++) {
            const dx = Math.max(0, Math.abs(x[i] - x[j]) - w[i] - w[j]);
            const dy = Math.max(0, Math.abs(y[i] - y[j]) - h[i] - h[j]);
            bad += (PENALTY.crowd * unit * unit) / (dx * dx + dy * dy + 1);
        }
    }
    return bad + PENALTY.emptyEdge * ((left + width - right) / width + (top + height - bottom) / height);
}

/** Puts the ends of a stream at the edges of its titles. */
function joinTitles({ x, y, w, h }: Picture, { from, to, ax, ay, bx, by }: Streams, e: number) {
    const [i, j] = [from[e], to[e]];
    const [dx, dy] = [x[j] - x[i], y[j] - y[i]];
    const start = Math.min(1, w[i] / Math.abs(dx || 1e-9), h[i] / Math.abs(dy || 1e-9));
    const end = Math.min(1, w[j] / Math.abs(dx || 1e-9), h[j] / Math.abs(dy || 1e-9));
    ax[e] = x[i] + dx * start;
    ay[e] = y[i] + dy * start;
    bx[e] = x[j] - dx * end;
    by[e] = y[j] - dy * end;
}

/** A stream that is too long or too short, or runs through other titles. */
function badWay({ width, height, x, y, w, h, wordSpace }: Picture, streams: Streams, e: number): number {
    const { from, to, strength, ax, ay, bx, by } = streams;
    const unit = Math.min(width, height);
    const length = Math.hypot(bx[e] - ax[e], by[e] - ay[e]) / unit;
    const shortest = streams.shortest / unit;
    let bad = PENALTY.long * (EVERY_LENGTH + strength[e]) * Math.max(0, length - shortest);
    bad += PENALTY.short * strength[e] * Math.max(0, shortest - length);
    for (let n = 0; n < x.length; n++) {
        if (n !== from[e] && n !== to[e]) {
            const room = streams.width[e] / 2 + WIDE_MARGIN * wordSpace[n];
            const part = partInside(ax[e], ay[e], bx[e], by[e], x[n], y[n], w[n] + room, h[n] + room);
            bad += part > 0 ? PENALTY.throughTitle * (1 + part * length) : 0;
        }
    }
    return bad;
}

/** Two streams that cross, or leave a title they share in almost the same direction. */
function badMeeting({ x, y }: Picture, { from, to, ax, ay, bx, by }: Streams, e: number, f: number): number {
    const isEndOfF = (title: number) => from[f] === title || to[f] === title;
    const shared = [from[e], to[e]].find(isEndOfF);
    if (shared === undefined) {
        return areCrossing(ax, ay, bx, by, e, f) ? PENALTY.crossing : 0;
    }
    const one = from[e] + to[e] - shared;
    const two = from[f] + to[f] - shared;
    const angle = angleBetween(x[one] - x[shared], y[one] - y[shared], x[two] - x[shared], y[two] - y[shared]);
    return PENALTY.sameDirection * Math.max(0, 1 - angle / SMALLEST_ANGLE);
}

/** Always the same ones, so a story always looks the same. The generator is called mulberry32. */
function randomNumbers() {
    let state = 1;
    return () => {
        state = (state + 0x6d2b79f5) | 0;
        let t = Math.imul(state ^ (state >>> 15), 1 | state);
        t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
        return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
    };
}

/** Which part of the line from a to b lies in the box with the given middle and half sizes. */
function partInside(ax: number, ay: number, bx: number, by: number, x: number, y: number, w: number, h: number) {
    const dx = bx - ax || 1e-9;
    const dy = by - ay || 1e-9;
    const [x1, x2] = [(x - w - ax) / dx, (x + w - ax) / dx];
    const [y1, y2] = [(y - h - ay) / dy, (y + h - ay) / dy];
    const enter = Math.max(0, Math.min(x1, x2), Math.min(y1, y2));
    const leave = Math.min(1, Math.max(x1, x2), Math.max(y1, y2));
    return Math.max(0, leave - enter);
}

function areCrossing(ax: Numbers, ay: Numbers, bx: Numbers, by: Numbers, e: number, f: number) {
    const side = (px: number, py: number, qx: number, qy: number, rx: number, ry: number) =>
        (qx - px) * (ry - py) - (qy - py) * (rx - px) > 0;
    return (
        side(ax[e], ay[e], bx[e], by[e], ax[f], ay[f]) !== side(ax[e], ay[e], bx[e], by[e], bx[f], by[f]) &&
        side(ax[f], ay[f], bx[f], by[f], ax[e], ay[e]) !== side(ax[f], ay[f], bx[f], by[f], bx[e], by[e])
    );
}

function angleBetween(ax: number, ay: number, bx: number, by: number) {
    return Math.abs(Math.atan2(ax * by - ay * bx, ax * bx + ay * by));
}
