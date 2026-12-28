import type { Clicks } from './generated/Clicks';
import { type Box, type Point, type Size, areApart, isInside, middle, wider } from './boxes';
import { type Placed, NUMBER_HEIGHT, roomForNumber } from './layout';

/** A quadratic Bézier curve. */
export interface Curve {
    start: Point;
    bend: Point;
    end: Point;
}

/** All clicks between two titles, in both directions. */
export interface Flow extends Pair {
    width: number;
    curve: Curve;
    /** It runs over another title, so it is shown only when one of its ends is chosen. */
    isInTheWay: boolean;
    /** Where the number of clicks fits, if anywhere. */
    label: Box | null;
}

type Stream = { width: number; points: Point[] };

/** The strongest stream, in parts of the shorter side of the screen. */
const WIDEST = 1 / 18;
/** More streams would be a tangle. */
const SHOWN = 12;

export interface Pair {
    from: string;
    to: string;
    there: number;
    back: number;
}

/** The pairs of titles on the screen with the most clicks, the strongest first. */
export function pairsBetween(titles: Pick<Placed, 'title'>[], clicks: Clicks[]): Pair[] {
    const here = new Set(titles.map(({ title }) => title));
    const pairs = new Map<string, Pair>();
    for (const { from, to, clicks: count } of clicks) {
        const opposite = pairs.get(JSON.stringify([to, from]));
        if (opposite) {
            opposite.back = count;
        } else if (here.has(from) && here.has(to)) {
            pairs.set(JSON.stringify([from, to]), { from, to, there: count, back: 0 });
        }
    }
    return [...pairs.values()].sort((a, b) => allClicks(b) - allClicks(a)).slice(0, SHOWN);
}

/** From 0 to 1. By the square root, as the sizes of titles follow their views. */
export const strengthOf = (pair: Pair, strongest: Pair) => Math.sqrt(allClicks(pair) / allClicks(strongest));

export const widthOfStream = (pair: Pair, strongest: Pair, width: number, height: number) =>
    WIDEST * Math.min(width, height) * strengthOf(pair, strongest);

/** What stands between two joined titles at most: the widest stream or its number, whichever is bigger. */
export function roomOfStream(titles: Pick<Placed, 'title'>[], clicks: Clicks[], width: number, height: number): Size {
    const [strongest] = pairsBetween(titles, clicks);
    if (!strongest) {
        return { width: 0, height: 0 };
    }
    const stream = widthOfStream(strongest, strongest, width, height);
    const number = roomForNumber(allClicks(strongest).toLocaleString('en'));
    return { width: Math.max(stream, number), height: Math.max(stream, NUMBER_HEIGHT) };
}

/** Streams between the titles on the screen, the strongest first. */
export function flowsBetween(titles: Placed[], clicks: Clicks[], screen: Box): Flow[] {
    const boxes = new Map(titles.map(({ title, box }) => [title, box]));
    const shown = pairsBetween(titles, clicks);
    const othersOf = ({ from, to }: Pair) =>
        titles.filter(({ title }) => title !== from && title !== to).map(({ box }) => box);
    const streams: (Stream & { curve: Curve })[] = [];
    for (const pair of shown) {
        const width = widthOfStream(pair, shown[0], screen.width, screen.height);
        const curve = curveBetween(boxes.get(pair.from)!, boxes.get(pair.to)!, othersOf(pair), streams, width, screen);
        streams.push({ width, curve, points: pointsOn(curve) });
    }
    const taken = titles.map(({ box }) => box);
    return shown.map((pair, i) => {
        const { width, curve, points } = streams[i];
        const label = labelOn(
            curve,
            allClicks(pair),
            taken,
            streams.filter((_, other) => other !== i),
            screen,
        );
        if (label) {
            taken.push(label);
        }
        const isInTheWay = points.some((point) => runsOver(point, width, othersOf(pair)));
        return { ...pair, width, curve, isInTheWay, label };
    });
}

/** The way particles take: a line through many points, so that any shape of stream can be drawn. */
export interface Way extends Pair {
    width: number;
    points: Point[];
    /** The width is measured up and down, as in a Sankey diagram, so streams stacked at both ends never meet. */
    upright?: boolean;
    /** It turns one corner, flat at the side of its title and upright at the article (tallArticle.ts). */
    isBent?: boolean;
    isInTheWay: boolean;
    /** It comes from a place that is not an article. */
    isFromSource?: boolean;
}

export const wayOf = ({ curve, ...flow }: Flow): Way => ({ ...flow, points: pointsOn(curve) });

/** Enough points for a smooth way, where `place` gives the one after part `t`, from 0 to 1. */
export const pointsAlong = (place: (t: number) => Point): Point[] =>
    Array.from({ length: 41 }, (_, i) => place(i / 40));

export const allClicks = ({ there, back }: { there: number; back: number }) => there + back;

/** Where on a stream its number may stand, in parts of the way: from the middle to both sides, but not at its titles. */
const PARTS = [0.5, 0.42, 0.58, 0.34, 0.66, 0.26, 0.74, 0.18, 0.82];

/** The free place for the number that is nearest to the middle of the stream. */
function labelOn(curve: Curve, clicks: number, taken: Box[], streams: Stream[], screen: Box): Box | null {
    const width = roomForNumber(clicks.toLocaleString('en'));
    const height = NUMBER_HEIGHT;
    const places = PARTS.map((t) => {
        const { x, y } = pointOn(curve, t);
        return { x: x - width / 2, y: y - height / 2, width, height };
    });
    const fits = (box: Box) =>
        box.x >= screen.x &&
        box.y >= screen.y &&
        box.x + width <= screen.x + screen.width &&
        box.y + height <= screen.y + screen.height;
    const isOnOther = (box: Box) =>
        streams.some((stream) => stream.points.some((point) => isInside(point, wider(box, stream.width / 2))));
    return (
        places.find((box) => fits(box) && taken.every((other) => areApart(box, other, 0)) && !isOnOther(box)) ?? null
    );
}

/** Whether a stream so wide, with its middle at the point, covers a part of one of the titles. */
const runsOver = (point: Point, width: number, titles: Box[]) =>
    titles.some((box) => isInside(point, wider(box, width / 2)));

/** How much worse it is to run over a title than over another stream: a title can then not be read. Chosen by eye. */
const TITLE_CROSSED = 3;
/**
 * How far from its title a stream ends, in pixels: less above and below, where a line of text already has some room
 * around its letters. Chosen by eye.
 */
const BESIDE = 10;
const ABOVE = 4;
/** How far a stream bends to a side, in parts of the way between its titles. Tried from the flattest. */
const BENDS = [0.12, -0.12, 0.25, -0.25, 0.4, -0.4, 0.6, -0.6, 0.8, -0.8];

/** The flattest curve that stays on the screen and away from other titles and streams, or crosses the fewest. */
function curveBetween(from: Box, to: Box, others: Box[], streams: Stream[], width: number, screen: Box): Curve {
    // Bent beside the middle of what is free between the two, not of all: that can lie inside a wide title.
    const [a, b] = [wayOut(from, middle(to)), wayOut(to, middle(from))];
    const curves = BENDS.map((strength) => {
        const bend = { x: (a.x + b.x) / 2 - (b.y - a.y) * strength, y: (a.y + b.y) / 2 + (b.x - a.x) * strength };
        const [start, end] = [wayOut(from, bend, BESIDE, ABOVE), wayOut(to, bend, BESIDE, ABOVE)];
        const points = pointsOn({ start, bend, end });
        const onTitles = points.filter((point) => !isInside(point, screen) || runsOver(point, width, others)).length;
        const onStreams = points.filter((point) =>
            streams.some((other) =>
                other.points.some(({ x, y }) => Math.hypot(x - point.x, y - point.y) < (width + other.width) / 2),
            ),
        ).length;
        const crossed = onTitles * TITLE_CROSSED + onStreams;
        return { crossed, curve: { start, bend, end } };
    });
    const fewest = Math.min(...curves.map(({ crossed }) => crossed));
    return curves.find(({ crossed }) => crossed === fewest)!.curve;
}

/** The place after part `t` of the way, from 0 to 1. */
export function pointOn({ start, bend, end }: Curve, t: number): Point {
    const [a, b, c] = [(1 - t) ** 2, 2 * t * (1 - t), t ** 2];
    return { x: a * start.x + b * bend.x + c * end.x, y: a * start.y + b * bend.y + c * end.y };
}

export const pointsOn = (curve: Curve) => pointsAlong((t) => pointOn(curve, t));

/** Where the way from the middle of the box to the point leaves the box, or so far beside or above it, up to the point. */
function wayOut(box: Box, to: Point, beside = 0, above = 0): Point {
    const { x, y } = middle(box);
    const [dx, dy] = [to.x - x, to.y - y];
    const part = Math.min(
        (box.width / 2 + beside) / Math.abs(dx || 1e-6),
        (box.height / 2 + above) / Math.abs(dy || 1e-6),
        1,
    );
    return { x: x + dx * part, y: y + dy * part };
}
