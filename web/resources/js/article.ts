import type { Box, Point } from './boxes';
import { type Way, pointsAlong } from './flows';
import type { ArticlePage } from './generated/ArticlePage';
import type { Sources } from './generated/Sources';
import type { Title } from './generated/Title';
import { staysHere } from './links';
import {
    type Measure,
    type Placed,
    LINE_HEIGHT,
    NUMBER_HEIGHT,
    SMALLEST,
    isNarrow,
    roomForNumber,
    weightOf,
    wordsOf,
    wrap,
} from './layout';

/** The part of the page that is drawn as a diagram. */
export type Article = Pick<ArticlePage, 'title' | 'sources' | 'incoming' | 'outgoing' | 'story'>;

/** A number on the screen, under the title it belongs to. */
export interface Figure {
    title: string;
    id: string;
    text: string;
    box: Box;
    align: 'left' | 'right' | 'center';
    /** Its title opens Wikipedia, and a sign beside the number says so. */
    leaves: boolean;
}

export const SOURCE_NAMES: Record<keyof Sources, string> = {
    search: 'Search engines',
    external: 'Other websites',
    internal: 'Other Wikimedia sites',
    unknown: 'Unknown',
};

/** Font sizes of the titles at the sides, tried from the biggest. */
const SIZES = [30, 26, 22, 19, 16, 13];
/** Of the sign of a link to Wikipedia, with the space beside it. */
const SIGN_WIDTH = 16;
export const figureWidth = (text: string, leaves: boolean) => roomForNumber(text) + (leaves ? SIGN_WIDTH : 0);
/** Between the titles at one side. */
const GAP = 8;
/** Between a stream and its title. */
export const SPACE = 8;
const SIDE_WEIGHT = 450;
const MOST_LINES = 4;
const MOST_ON_PHONE = 6;

export interface Node {
    title: string;
    clicks: number;
    isSource: boolean;
}

export interface Label {
    node: Node;
    lines: string[];
    size: number;
}

/** A title at a side: how high its middle is, and where in the middle title its stream ends. */
interface Row {
    label: Label;
    middle: number;
    stream: number;
    joined: number;
}

/**
 * A Sankey diagram made of titles: the article in the middle, written from the bottom up, where its readers came
 * from at the left and where they went at the right. Streams are as wide as their clicks, on one scale.
 */
export function fillArticle(article: Article, width: number, height: number, measure: Measure) {
    const { title: center, figure } = middleTitle(article.title, width, height, measure);
    const isSmall = isNarrow(width);
    // On a narrow screen the titles need more of the side than the streams.
    const labelWidth = Math.min(280, center.box.x * (isSmall ? 0.62 : 0.45));
    // One very long word can be too wide even at the smallest size. It must not make all the others small.
    const canFit = (node: Node) => linesOf(node, SMALLEST, labelWidth, measure) !== null;
    // A phone has room for the strongest only.
    const most = isSmall ? MOST_ON_PHONE : Infinity;
    const left = cameFrom(article).filter(canFit).slice(0, most);
    const right = wentTo(article).filter(canFit).slice(0, most);

    const sides = biggestLabels(left, right, width, height, labelWidth, measure);
    const scale = widestScale(sides, center.box.height * 0.9, height);

    const titles: Placed[] = [center];
    const numbers: Figure[] = [figure];
    const ways: Way[] = [];
    for (const isLeft of [true, false]) {
        const edge = isLeft ? labelWidth : width - labelWidth;
        for (const row of rowsOf(isLeft ? sides.left : sides.right, scale, center.box, height)) {
            const { node } = row.label;
            // A title can be at both sides. The one at the left flies from the view of the story.
            const isTwice = !isLeft && sides.left.some((label) => label.node.title === node.title);
            const placed = {
                ...placeLabel(row.label, edge, row.middle - heightOf(row.label) / 2, isLeft, measure),
                id: idOf(node, isTwice),
            };
            titles.push(placed);
            numbers.push(numberBelow(placed, node, edge, isLeft, !node.isSource && !staysHere(article, node.title)));
            ways.push(streamOf(row, center, edge, isLeft));
        }
    }
    return { titles, numbers, ways };
}

/** The places readers came from: those that are not articles, and articles. */
export const cameFrom = ({ sources, incoming }: Article): Node[] =>
    sorted([
        ...Object.entries(sources).map(([key, clicks]) => ({
            title: SOURCE_NAMES[key as keyof Sources],
            clicks,
            isSource: true,
        })),
        ...incoming.map(({ title, clicks }) => ({ title, clicks, isSource: false })),
    ]);

export const wentTo = ({ outgoing }: Article): Node[] =>
    sorted(outgoing.map(({ title, clicks }) => ({ title, clicks, isSource: false })));

/** Both sides at the biggest size at which every title fits, or as many titles as fit at the smallest. */
function biggestLabels(
    left: Node[],
    right: Node[],
    width: number,
    height: number,
    labelWidth: number,
    measure: Measure,
): { left: Label[]; right: Label[] } {
    let sides = { left: [] as Label[], right: [] as Label[] };
    // Big titles would not fit beside each other on a narrow screen.
    for (const top of SIZES.filter((size) => size <= Math.max(SMALLEST, width / 18))) {
        sides = {
            left: labelled(left, top, labelWidth, height, measure),
            right: labelled(right, top, labelWidth, height, measure),
        };
        if (sides.left.length === left.length && sides.right.length === right.length) {
            break;
        }
    }
    return sides;
}

/** Pixels for one click: as many as both sides have room for. */
function widestScale({ left, right }: { left: Label[]; right: Label[] }, joinHeight: number, height: number): number {
    const clicksOf = (labels: Label[]) => labels.reduce((sum, { node }) => sum + node.clicks, 0);
    let scale = joinHeight / Math.max(1, clicksOf(left), clicksOf(right));
    while (scale > 1e-9 && !(fits(left, scale, height) && fits(right, scale, height))) {
        scale *= 0.95;
    }
    return scale;
}

/** The titles of one side spread from top to bottom, and their streams side by side at the title in the middle. */
function rowsOf(labels: Label[], scale: number, center: Box, height: number): Row[] {
    const slots = labels.map((label) => slotOf(label, scale));
    const free = height - slots.reduce((sum, slot) => sum + slot, 0) - GAP * (labels.length - 1);
    const gap = GAP + Math.min(40, free / Math.max(1, labels.length + 1));
    let y = (height - slots.reduce((sum, slot) => sum + slot + gap, -gap)) / 2;
    const thickness = labels.reduce((sum, { node }) => sum + streamWidth(node, scale), 0);
    let top = center.y + (center.height - thickness) / 2;
    return labels.map((label, i) => {
        const stream = streamWidth(label.node, scale);
        const row = { label, middle: y + slots[i] / 2, stream, joined: top + stream / 2 };
        y += slots[i] + gap;
        top += stream;
        return row;
    });
}

/** Unique on the screen: a title can be at both sides, and an article can have the name of a source ("Unknown"). */
export function idOf({ title, isSource }: Node, isTwice: boolean): string {
    if (isSource) {
        return `${title} (not an article)`;
    }
    return isTwice ? `${title} (where readers went)` : title;
}

function numberBelow({ id, box }: Placed & { id: string }, node: Node, edge: number, isLeft: boolean, leaves: boolean) {
    const text = node.clicks.toLocaleString('en');
    const width = figureWidth(text, leaves);
    return {
        title: node.title,
        id,
        text,
        box: { x: isLeft ? edge - width : edge, y: box.y + box.height, width, height: NUMBER_HEIGHT },
        align: isLeft ? ('right' as const) : ('left' as const),
        leaves,
    };
}

/** From the title at the side to the one in the middle, or back from it at the right. */
function streamOf({ label, middle, stream, joined }: Row, center: Placed, edge: number, isLeft: boolean): Way {
    const { node } = label;
    const { x, width } = center.box;
    const outer = { x: isLeft ? edge + SPACE : edge - SPACE, y: middle };
    const inner = { x: isLeft ? x - SPACE : x + width + SPACE, y: joined };
    return {
        from: isLeft ? node.title : center.title,
        to: isLeft ? center.title : node.title,
        there: node.clicks,
        back: 0,
        width: stream,
        points: isLeft ? sCurve(outer, inner) : sCurve(inner, outer),
        isInTheWay: false,
        upright: true,
        isFromSource: node.isSource,
    };
}

const sorted = (nodes: Node[]) => nodes.filter(({ clicks }) => clicks > 0).sort((a, b) => b.clicks - a.clicks);

const streamWidth = ({ clicks }: Node, scale: number) => Math.max(1, clicks * scale);

const heightOf = ({ lines, size }: Label) => lines.length * size * LINE_HEIGHT + NUMBER_HEIGHT;

/** The height that a title or its stream needs, whichever is bigger. */
const slotOf = (label: Label, scale: number) => Math.max(heightOf(label), streamWidth(label.node, scale));

const fits = (labels: Label[], scale: number, height: number) =>
    labels.reduce((sum, label) => sum + slotOf(label, scale) + GAP, -GAP) <= height;

/** As many titles as fit above each other, sized by the square root of their clicks. */
function labelled(nodes: Node[], top: number, width: number, height: number, measure: Measure): Label[] {
    const most = nodes[0]?.clicks ?? 1;
    const labels: Label[] = [];
    let used = -GAP;
    for (const node of nodes) {
        const size = Math.max(SMALLEST, top * Math.sqrt(node.clicks / most));
        const label = linesOf(node, size, width, measure);
        if (!label || used + heightOf(label) + GAP > height) {
            break;
        }
        used += heightOf(label) + GAP;
        labels.push(label);
    }
    return labels;
}

/** In as few lines as fit, made smaller if they do not. */
export function linesOf(node: Node, size: number, width: number, measure: Measure): Label | null {
    const wrapped = Array.from({ length: MOST_LINES }, (_, i) => wrap(node.title, i + 1));
    for (let smaller = size; ; smaller = Math.max(SMALLEST, smaller - 2)) {
        const lines = wrapped.find((lines) =>
            lines.every((line) => measure(line, SIDE_WEIGHT, node.isSource) * smaller <= width),
        );
        if (lines) {
            return { node, lines, size: smaller };
        }
        if (smaller === SMALLEST) {
            return null;
        }
    }
}

export function placeLabel(
    { node, lines, size }: Label,
    edge: number,
    top: number,
    isLeft: boolean,
    measure: Measure,
): Placed {
    const widthOf = (text: string) => measure(text, SIDE_WEIGHT, node.isSource) * size;
    const lineWidths = lines.map(widthOf);
    const blockWidth = Math.max(...lineWidths);
    const blockHeight = lines.length * size * LINE_HEIGHT;
    const words = lines.flatMap((line, i) => {
        const start = isLeft ? edge - lineWidths[i] : edge;
        return wordsOf(line, widthOf).map(({ text, before }) => ({
            text,
            x: start + before,
            y: top + i * size * LINE_HEIGHT,
        }));
    });
    return {
        title: node.title,
        clicks: node.clicks,
        lead: node.title,
        group: null,
        size,
        weight: SIDE_WEIGHT,
        box: { x: isLeft ? edge - blockWidth : edge, y: top, width: blockWidth, height: blockHeight },
        words,
        isSource: node.isSource,
    };
}

/** The biggest the article can be in the middle, in one to three lines turned upright. */
function middleTitle(title: Title, width: number, height: number, measure: Measure): { title: Placed; figure: Figure } {
    // Always big.
    const weight = weightOf(title, 100);
    const room = { across: Math.min(width * 0.16, 220), along: (height - NUMBER_HEIGHT - GAP) * 0.92 };
    let best = { lines: [title.title], size: 0 };
    for (let count = 1; count <= 3; count++) {
        const lines = wrap(title.title, count);
        const longest = Math.max(...lines.map((line) => measure(line, weight)));
        const size = Math.min(room.along / longest, room.across / (lines.length * LINE_HEIGHT));
        if (size > best.size * 1.15) {
            best = { lines, size };
        }
    }
    const { lines, size } = best;
    const widthOf = (text: string) => measure(text, weight) * size;
    const lengths = lines.map(widthOf);
    const along = Math.max(...lengths);
    const across = lines.length * size * LINE_HEIGHT;
    const box = {
        x: (width - across) / 2,
        y: (height - NUMBER_HEIGHT - GAP - along) / 2,
        width: across,
        height: along,
    };
    const bottom = box.y + along;
    const words = lines.flatMap((line, i) =>
        wordsOf(line, widthOf).map(({ text, before }) => ({
            text,
            x: box.x + i * size * LINE_HEIGHT,
            y: bottom - (along - lengths[i]) / 2 - before,
        })),
    );
    return {
        title: { ...title, lead: title.title, group: null, size, weight, box, words, turned: true },
        figure: viewsBelow(title, width, bottom + GAP),
    };
}

/** The views of the article, in the middle of the screen. */
export function viewsBelow({ title, views }: Title, width: number, y: number): Figure {
    const text = `${views.toLocaleString('en')} views`;
    const numberWidth = figureWidth(text, true);
    return {
        title,
        id: title,
        text,
        box: { x: (width - numberWidth) / 2, y, width: numberWidth, height: NUMBER_HEIGHT },
        align: 'center',
        leaves: true,
    };
}

/** Leaves and joins the titles flat, like the streams of a Sankey diagram. */
function sCurve(start: Point, end: Point): Point[] {
    const bend = (end.x - start.x) / 2;
    return pointsAlong((t) => {
        const [a, b, c, d] = [(1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t ** 2 * (1 - t), t ** 3];
        return {
            x: a * start.x + b * (start.x + bend) + c * (end.x - bend) + d * end.x,
            y: (a + b) * start.y + (c + d) * end.y,
        };
    });
}
