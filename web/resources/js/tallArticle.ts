import type { Point } from './boxes';
import {
    type Article,
    type Figure,
    type Label,
    type Node,
    SPACE,
    cameFrom,
    figureWidth,
    idOf,
    linesOf,
    placeLabel,
    viewsBelow,
    wentTo,
} from './article';
import type { Way } from './flows';
import { staysHere } from './links';
import {
    type Measure,
    type Placed,
    LINE_HEIGHT,
    NUMBER_HEIGHT,
    SMALLEST,
    isNarrow,
    moved,
    place,
    weightOf,
    wrap,
} from './layout';

/** Part of the height for the article itself. */
const MIDDLE = 0.22;
/** Part of the width that it fills in more than one line. A narrower one would leave the streams no place at its ends. */
const FILLED = 0.8;
/** Part of the width for the streams side by side. */
const BAND = 0.2;
/** Font size of the title with the most clicks in each half. */
const BIGGEST = 22;
/** More would be a list, and leave no room for the streams. */
const MOST_ROWS = 7;
/** The inner radius of a corner. Rows are at least as far apart, so a stream has turned before the next row. */
const TURN = 12;
/** How much farther apart rows may stand when there is room. */
const MOST_AIR = 14;
/** A thinner stream could not be seen on a phone. */
const THINNEST = 3;
/** Between streams side by side. */
const BETWEEN = 2;
/** Of the digits, from the top of their line, and of a title, from the bottom of its last one, in parts of its size. */
const BASELINE = { number: 13.7, title: 0.21 };

interface Row {
    label: Label;
    /** How high its middle is. */
    middle: number;
    stream: number;
}

/** Taller than wide and narrow: a phone, but not one on its side. */
export const isTall = (width: number, height: number) => isNarrow(width) && height > width;

/**
 * The diagram of an article for a phone, read from top to bottom: rows of the places readers came from, the article,
 * and rows of the articles they went to. Streams run down into the article at the right and out of it at the left.
 * Each half has a scale of its own: on one scale the streams of the weaker half would all be too thin to see.
 */
export function fillTallArticle(article: Article, width: number, height: number, measure: Measure) {
    const { title } = article;
    const flat = middleTitle(article, width, height * MIDDLE, measure);
    const top = (height - flat.box.height - NUMBER_HEIGHT) / 2;
    const center = moved(flat, (width - flat.box.width) / 2, top);
    const bottom = top + center.box.height;

    // The streams must meet the article, also a short one.
    const outer = Math.max(width * (0.5 + BAND), center.box.x + center.box.width);
    const edge = outer - width * BAND - TURN - SPACE;
    const figure = viewsBelow(title, width, bottom);
    // Below a short article the streams would run over its number, so it stands beside them.
    figure.box.x = Math.max(figure.box.x, width - outer + width * BAND + SPACE);
    const leaves = (node: Node) => !node.isSource && !staysHere(article, node.title);
    const rowsOf = (nodes: Node[], space: number) => {
        const widthFor = (node: Node) => edge - SPACE - figureWidth(node.clicks.toLocaleString('en'), leaves(node));
        return rowsIn(labelled(nodes, space, widthFor, measure), space, width * BAND);
    };
    const space = top - TURN - SPACE;
    const above = rowsOf(cameFrom(article), space);
    const start = bottom + NUMBER_HEIGHT + TURN;
    const below = rowsOf(wentTo(article), height - start).map((row) => ({ ...row, middle: row.middle + start }));
    // Both stand as near to the article as they can.
    const lift = space - Math.max(0, ...above.map(({ label, middle, stream }) => middle + slotOf(label, stream) / 2));

    const titles: Placed[] = [center];
    const numbers: Figure[] = [figure];
    const ways: Way[] = [];
    for (const isAbove of [true, false]) {
        const rows = isAbove ? above.map((row) => ({ ...row, middle: row.middle + lift })) : below;
        // The lower half is the upper one seen in a mirror.
        const across = (x: number) => (isAbove ? x : width - x);
        // The row farthest from the article has the outermost stream, so streams never cross.
        let free = outer;
        const placeOf = new Map<Row, number>();
        for (const row of isAbove ? rows : rows.toReversed()) {
            placeOf.set(row, free - row.stream / 2);
            free -= row.stream + BETWEEN;
        }
        for (const row of rows) {
            const { label, middle, stream } = row;
            const { node } = label;
            // A title can be in both halves. The upper one flies from the view of the story.
            const isTwice = !isAbove && above.some((other) => other.label.node.title === node.title);
            const placed = {
                ...placeLabel(label, across(edge), middle - textHeight(label) / 2, isAbove, measure),
                id: idOf(node, isTwice),
            };
            titles.push(placed);
            numbers.push(numberBeside(placed, node, isAbove, leaves(node)));
            const points = corner(
                { x: edge + SPACE, y: middle },
                { x: placeOf.get(row)!, y: isAbove ? top : bottom },
                stream / 2 + TURN,
            ).map(({ x, y }) => ({ x: across(x), y }));
            ways.push({
                from: isAbove ? node.title : title.title,
                to: isAbove ? title.title : node.title,
                there: node.clicks,
                back: 0,
                width: stream,
                points: isAbove ? points : points.toReversed(),
                isInTheWay: false,
                isBent: true,
                isFromSource: node.isSource,
            });
        }
    }
    return { titles, numbers, ways };
}

/** The article flat, as big as fits in one to three lines. */
function middleTitle({ title }: Article, width: number, height: number, measure: Measure): Placed {
    const weight = weightOf(title, 100);
    const [one, ...more] = [1, 2, 3].map((count) => {
        const lines = wrap(title.title, count);
        const longest = Math.max(...lines.map((line) => measure(line, weight)));
        const size = Math.min(width / longest, height / (lines.length * LINE_HEIGHT));
        return { lines, size, isFilled: size * longest >= width * FILLED };
    });
    const { lines, size } = more
        .filter(({ isFilled }) => isFilled)
        .reduce((best, other) => (other.size > best.size ? other : best), one);
    return place(title, title.title, lines, size, measure);
}

const textHeight = ({ lines, size }: Label) => lines.length * size * LINE_HEIGHT;

/** The height that a row needs for its title, its number and its stream. */
const slotOf = (label: Label, stream: number) => Math.max(NUMBER_HEIGHT, textHeight(label), stream);

/** As many titles as fit one under another, the strongest first, sized by the square root of their clicks. */
function labelled(nodes: Node[], height: number, widthFor: (node: Node) => number, measure: Measure): Label[] {
    const labels: Label[] = [];
    let used = 0;
    for (const node of nodes) {
        const size = Math.max(SMALLEST, BIGGEST * Math.sqrt(node.clicks / nodes[0].clicks));
        const label = linesOf(node, size, widthFor(node), measure);
        // One very long word can be too wide even at the smallest size. It must not hide the titles after it.
        if (!label) {
            continue;
        }
        used += slotOf(label, THINNEST);
        if (used > height || labels.length === MOST_ROWS) {
            break;
        }
        used += TURN;
        labels.push(label);
    }
    return labels;
}

/** The rows from the top, with streams as wide as the band and the height have room for. */
function rowsIn(labels: Label[], height: number, band: number): Row[] {
    const strongest = labels[0]?.node.clicks ?? 1;
    const sum = (values: number[]) => values.reduce((all, value) => all + value, 0);
    const gaps = labels.length - 1;
    const streamsAt = (widest: number) =>
        labels.map(({ node }) => Math.max(THINNEST, (widest * node.clicks) / strongest));
    const heightAt = (widest: number) => sum(streamsAt(widest).map((stream, i) => slotOf(labels[i], stream)));
    let widest = band;
    while (
        widest > THINNEST &&
        (sum(streamsAt(widest)) + gaps * BETWEEN > band || heightAt(widest) + gaps * TURN > height)
    ) {
        widest *= 0.95;
    }
    const gap = TURN + Math.min(MOST_AIR, (height - heightAt(widest) - gaps * TURN) / Math.max(1, gaps));
    let y = 0;
    return streamsAt(widest).map((stream, i) => {
        const slot = slotOf(labels[i], stream);
        const row = { label: labels[i], middle: y + slot / 2, stream };
        y += slot + gap;
        return row;
    });
}

/** On the line of the title, at the side where no stream is. */
function numberBeside({ id, box, size }: Placed & { id: string }, node: Node, isAbove: boolean, leaves: boolean) {
    const text = node.clicks.toLocaleString('en');
    const width = figureWidth(text, leaves);
    return {
        title: node.title,
        id,
        text,
        box: {
            x: isAbove ? box.x - SPACE - width : box.x + box.width + SPACE,
            y: box.y + box.height - BASELINE.title * size - BASELINE.number,
            width,
            height: NUMBER_HEIGHT,
        },
        align: isAbove ? ('right' as const) : ('left' as const),
        leaves,
    };
}

/** Flat to the right, round one corner, and then up or down to the end. */
function corner(start: Point, end: Point, radius: number): Point[] {
    const down = Math.sign(end.y - start.y);
    const STEPS = 30;
    const arc = Array.from({ length: STEPS + 1 }, (_, i) => {
        const angle = ((i / STEPS) * Math.PI) / 2;
        return {
            x: end.x - radius + Math.sin(angle) * radius,
            y: start.y + down * (radius - Math.cos(angle) * radius),
        };
    });
    return [start, ...arc, end];
}
