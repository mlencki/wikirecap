import type { StoryInMonth } from './generated/StoryInMonth';
import type { Title } from './generated/Title';
import { type Box, type Point, type Size, areApart, boundsOf, middle, wider } from './boxes';
import { largest } from './largest';
import { nearestPlace } from './nearestPlace';

/**
 * How big the titles of a page are: the scale times the square root of the views, so that the area follows the views.
 * With a contrast under 1 titles differ less than their views, and with 0 not at all.
 */
export interface Sizing {
    scale: number;
    contrast: number;
}

/** Clicks are not views: a title at the side of an article has only the clicks between the two. */
type Count = { views: number; peak: number; clicks?: undefined } | { clicks: number; views?: undefined };

/** A title on the screen. Every word has its own place, because words fly one by one. */
export type Placed = Count & {
    title: string;
    /** Views on every day of a month, or a day in every step of a year. */
    daily?: number[];
    /** The title that gives the story its name. */
    lead: string;
    group: number | null;
    size: number;
    /** That of its page (`Sizing`), where it can be under 1. Set by `fill.ts`. */
    contrast?: number;
    weight: number;
    box: Box;
    words: { text: string; x: number; y: number }[];
    /** Written from the bottom up. */
    turned?: boolean;
    /** Not an article, but another place readers came from. */
    isSource?: boolean;
    /** Unique on the screen, where the same title can stand twice. */
    id?: string;
    /** Too small to be read on the chosen day. */
    isHidden?: boolean;
};

/** For screen readers and the note below the titles. */
export const withCount = (title: Placed) => `${title.title}: ${countOf(title)}`;

export const countOf = ({ views, clicks }: Placed) =>
    clicks === undefined ? `${views.toLocaleString('en')} views` : `${clicks.toLocaleString('en')} clicks`;

/** The room of the letters of a title, and the space between two of its words. */
export interface Text extends Size {
    wordSpace: number;
}

/** Gives the width of a text at a font size of 1, in the type of titles, or with `plain` in that of the page. */
export type Measure = (text: string, weight: number, plain?: boolean) => number;

/**
 * No title is smaller. Its small letters are 0.13° high on a screen and 0.17° on a phone: about as in the short texts of
 * news sites, but under the 0.2° from which text is read at full speed.
 */
export const SMALLEST = 13;
/**
 * From this size on text is read at full speed: its small letters are 0.2° high at the distance a screen is made for.
 */
export const READ_AT_ONCE = 20;
/** How many times the area that its views ask for a title may take, to be big enough to read. */
const MOST_ENLARGED = 2;
/**
 * Whether the area of the titles is as narrow as on a phone held upright. The variant `phone` in app.css asks the same
 * of the window and ends at 40rem, where this area is 576 to 608 px wide, by the padding of the page.
 */
export const isNarrow = (width: number) => width < 600;
export const LINE_HEIGHT = 1.12;
/** The line of a number beside a title or on a stream, as `.clicks` in app.css. */
export const NUMBER_HEIGHT = 18;
/** The room for such a number. Every digit is 8 px wide, a comma less. */
export const roomForNumber = (text: string) => text.length * 8;
/** The weights of titles, from read evenly to read in the peak only. */
const LIGHTEST = 380;
const HEAVIEST = 600;
/** Titles too small to be read at full speed are at least of this weight. */
const SMALL_WEIGHT = 450;
/** With such a part of its views in the peak a title already has the full weight. Not measured, as the next one. */
const ALL_WEIGHT = 0.5;
/** Under 1, so that small differences between titles read almost evenly are seen too. */
const WEIGHT_CURVE = 0.7;
/** So many titles of a story are shown however much they have to be enlarged: fewer would not tell what it is about. */
export const FEWEST_TITLES = 3;

/*
 * Every gap is counted in the word spaces of the two titles it separates, and each title keeps its part of it free
 * around itself. What belongs together is seen by the ratio of the gaps, so they follow the text and not the screen.
 */

/** Two titles side by side are then two word spaces apart, so that they are not read as one line. */
export const MARGIN = 1;
/** Of a story towards other stories, and of a title towards a stream: twice as far as from a title it belongs to. */
export const WIDE_MARGIN = 2;
/** Of a title above or below another of its story: lines of one title touch, so half as much tells two titles apart. */
const MARGIN_ABOVE = MARGIN / 2;

/** How many days the peak of a title lasts, and out of how many: a day of a month, or a week of a year. */
export interface Span {
    peakDays: number;
    allDays: number;
}
const DAY_OF_MONTH: Span = { peakDays: 1, allDays: 30 };

/** Light for steady reading, heavy for interest that came on one day, or in one week of a year. */
export function weightOf(
    { views, peak }: Pick<Title, 'views' | 'peak'>,
    size: number,
    { peakDays, allDays } = DAY_OF_MONTH,
): number {
    // How much more of the views came in the peak than if every day were the same.
    const share = Math.max(0, (peak * peakDays) / views - peakDays / allDays);
    // Heavier serif titles would look like headlines of a tabloid, and small thin ones could not be read.
    const weight =
        Math.round((LIGHTEST + (HEAVIEST - LIGHTEST) * Math.min(1, share / ALL_WEIGHT) ** WEIGHT_CURVE) / 10) * 10;
    return size < READ_AT_ONCE ? Math.max(SMALL_WEIGHT, weight) : weight;
}

/** Breaks a title between words into at most `count` lines of similar lengths. */
export function wrap(title: string, count: number, known = new Map<string, string[]>()): string[] {
    const words = title.split(' ');
    if (count === 1 || words.length === 1) {
        return [title];
    }
    // The same end of a title comes back after every way to break its beginning: a million times for 22 words.
    const key = `${count} ${title}`;
    if (known.has(key)) {
        return known.get(key)!;
    }
    let best = [title];
    for (let i = 1; i < words.length; i++) {
        const lines = [words.slice(0, i).join(' '), ...wrap(words.slice(i).join(' '), count - 1, known)];
        if (longest(lines) < longest(best)) {
            best = lines;
        }
    }
    known.set(key, best);
    return best;
}

const longest = (lines: string[]) => Math.max(...lines.map((line) => line.length));

/** The words of a line, and how far from its beginning each one stands. */
export function wordsOf(line: string, widthOf: (text: string) => number): { text: string; before: number }[] {
    const words = line.split(' ');
    return words.map((text, i) => ({ text, before: i === 0 ? 0 : widthOf(`${words.slice(0, i).join(' ')} `) }));
}

/** What the layout reads of a story. `perDay` in days.ts makes it of the stories of a year. */
export type Drawn = Pick<StoryInMonth, 'group' | 'titles'>;

/**
 * The order in which stories find their places: the biggest first, as in other word clouds, because the small ones
 * still fit in what is left. Related stories follow each other, so that they are placed next to each other.
 */
function inOrder(clusters: Placed[][]): Placed[][] {
    const roomOf = (titles: Placed[]) => {
        const { width, height } = boundsOf(titles.map(({ box }) => box));
        return width * height;
    };
    const bySize = clusters.toSorted((a, b) => roomOf(b) - roomOf(a));
    const first = ([{ group }]: Placed[], i: number) =>
        group === null ? i : bySize.findIndex(([other]) => other.group === group);
    return bySize
        .map((titles, i) => ({ titles, first: first(titles, i) }))
        .sort((a, b) => a.first - b.first)
        .map(({ titles }) => titles);
}

/** The size that the views of a title ask for. It is drawn at least as big as the smallest text. */
export const wantedSize = (views: number, { scale, contrast }: Sizing) => scale * Math.sqrt(views) ** contrast;

/** The space between two words of a title, in pixels. */
export const wordSpaceOf = ({ weight, size }: Pick<Placed, 'weight' | 'size'>, measure: Measure) =>
    measure(' ', weight) * size;

/** What the titles of so big a story in a cloud keep free towards other stories, in their word spaces. */
export const marginOfStory = (titles: number) => (titles === 1 ? MARGIN : WIDE_MARGIN);

/** The room of the titles of one story in a cloud, with the gaps between them. */
export const roomInStory = (texts: Text[]) =>
    texts.reduce(
        (sum, { width, height, wordSpace }) =>
            sum + (width + 2 * MARGIN * wordSpace) * (height + 2 * MARGIN_ABOVE * wordSpace),
        0,
    );

/** The titles of a story that a cloud shows at such sizes, each with its size. */
export function shownInCloud(titles: Title[], sizing: Sizing): { title: Title; size: number }[] {
    const wanted = titles.map((title) => ({ title, size: wantedSize(title.views, sizing) }));
    return wanted
        .filter(({ size }, i) => i < FEWEST_TITLES || size >= SMALLEST / Math.sqrt(MOST_ENLARGED))
        .map(({ title, size }) => ({ title, size: Math.max(SMALLEST, size) }));
}

/**
 * The size that the views of a title have to reach for it to be shown on the page of a story, by its place there: the
 * first is read at once, and the next two are shown however small, as in a cloud. None after them is drawn bigger than
 * its views ask for, unlike in a cloud: this page shows only how the titles of one story compare.
 */
export function leastOnStory(place: number): number {
    if (place === 0) {
        return READ_AT_ONCE;
    }
    return place < FEWEST_TITLES ? 0 : SMALLEST;
}

/** A way to break a title, and how wide it is at a font size of 1. */
interface Broken {
    lines: string[];
    width: number;
}

/** The ways to break the titles of one page, which are asked for again and again, at many sizes. */
export type Breaks = Map<string, Broken[]>;

/**
 * A title in the fewest lines that leave room for one like it beside it, with the gap between the two. Where a word is
 * too wide for that, in as few as make the title no wider than the word.
 */
export function linesOf(
    title: Title,
    size: number,
    width: number,
    measure: Measure,
    span?: Span,
    known: Breaks = new Map(),
): string[] {
    const weight = weightOf(title, size, span);
    const widthOf = (text: string) => measure(text, weight);
    const key = `${weight} ${title.title}`;
    if (!known.has(key)) {
        known.set(key, waysToBreak(title.title.split(' '), widthOf));
    }
    let ways = known.get(key)!;
    // A word is cut only where the title would otherwise have to be smaller than what is read at once.
    const longest = width / Math.min(size, READ_AT_ONCE);
    if (ways.at(-1)!.width > longest) {
        const pieces = title.title.split(' ').flatMap((word) => cut(word, (text) => widthOf(text) <= longest));
        ways = waysToBreak(pieces, widthOf);
    }
    const room = (width - 2 * MARGIN * wordSpaceOf({ weight, size }, measure)) / 2;
    return (ways.find((way) => way.width * size <= room) ?? ways.at(-1)!).lines;
}

/** How big a title is on the page of a story, and its lines there. */
export function drawnOnStory(title: Title, sizing: Sizing, width: number, measure: Measure, known?: Breaks) {
    const size = Math.max(SMALLEST, wantedSize(title.views, sizing));
    return { size, lines: linesOf(title, size, width, measure, undefined, known) };
}

/** In one line, in two and so on, until the title is as narrow as its widest word. */
function waysToBreak(words: string[], widthOf: (text: string) => number): Broken[] {
    const widest = (texts: string[]) => Math.max(...texts.map(widthOf));
    const known = new Map<string, string[]>();
    const ways: Broken[] = [];
    do {
        const lines = wrap(words.join(' '), ways.length + 1, known);
        ways.push({ lines, width: widest(lines) });
    } while (ways.length < words.length && ways.at(-1)!.width > widest(words));
    return ways;
}

/**
 * A word whole if it fits, or else in the longest pieces that do: after a hyphen or a slash, which join whole words
 * (`Cat-and-dog`, `Cats/Films`), and inside a word only when it alone is too wide.
 */
function cut(word: string, fits: (text: string) => boolean): string[] {
    if (fits(word)) {
        return [word];
    }
    const pieces: string[] = [];
    for (const part of word.split(/(?<=[-/])/).flatMap((part) => (fits(part) ? [part] : Array.from(part)))) {
        const longer = (pieces.at(-1) ?? '') + part;
        if (pieces.length > 0 && fits(longer)) {
            pieces[pieces.length - 1] = longer;
        } else {
            pieces.push(part);
        }
    }
    return pieces;
}

/**
 * The stories by turns left and right of the middle line, each at the free place nearest to where it aims, and related
 * ones around the first of them, or nothing when one finds no place. When all stand, they are moved to the middle of
 * the screen together and spread to its edges.
 */
export function cloud(
    stories: Drawn[],
    sizing: Sizing,
    width: number,
    height: number,
    measure: Measure,
    span?: Span,
): Placed[] | null {
    const taken: Box[] = [];
    const clusters: Placed[][] = [];
    const middles = new Map<number, Point>();
    let turns = 0;
    for (const titles of inOrder(stories.map((story) => cluster(story, sizing, width, height, measure, span)))) {
        const [{ group }] = titles;
        const boxes = titles.map(({ box }) => box);
        const rooms = roomsOf(titles, measure);
        const own = boundsOf(boxes).width;
        let target = group === null ? undefined : middles.get(group);
        if (!target) {
            const aside = asideOf(turns, own, boundsOf(rooms).width - own, width);
            target = { x: width / 2 + aside, y: height / 2 };
            turns++;
        }
        const standing = clusters.flat().map(({ box }) => box);
        const spot = nearestPlace(boxes, rooms, standing, taken, target, width, height);
        if (!spot) {
            return null;
        }
        const placed = titles.map((title) => moved(title, spot.x, spot.y));
        clusters.push(placed);
        taken.push(...roomsOf(placed, measure));
        if (group !== null && !middles.has(group)) {
            middles.set(group, middle(placed[0].box));
        }
    }
    return stretched(clusters, width, height, measure).flat();
}

/** The titles of a story in a cloud, each with what it keeps free towards other stories. */
const roomsOf = (story: Placed[], measure: Measure) =>
    story.map((title) => wider(title.box, marginOfStory(story.length) * wordSpaceOf(title, measure)));

/**
 * How far from the middle of the screen a block aims that follows no related one: by turns left and right of the middle
 * line, half of its gap away from it, so that another one like it fits at the other side. A block too wide for two in a
 * row aims at the edge. If all aimed at the middle, a narrow screen would have one column with empty sides.
 */
export const asideOf = (turn: number, own: number, gap: number, width: number) =>
    ((turn % 2 ? 1 : -1) * Math.min(own + gap, width - own)) / 2;

/** The places tried for a title of a story: in so many directions from the lead, on rings so many pixels apart. */
const DIRECTIONS = 24;
const BETWEEN_RINGS = 4;

/** The titles of a story around the most read one, each at the side that its name happens to give. */
export function cluster(
    { titles, group }: Drawn,
    sizing: Sizing,
    width: number,
    height: number,
    measure: Measure,
    span?: Span,
): Placed[] {
    const placed: Placed[] = [];
    for (const [i, { title, size }] of shownInCloud(titles, sizing).entries()) {
        const lines = linesOf(title, size, width, measure, span);
        const one = { ...place(title, titles[0].title, lines, size, measure, span), group };
        const { width: w, height: h } = one.box;
        if (i === 0) {
            placed.push(moved(one, -w / 2, -h / 2));
            continue;
        }
        // Asked for hundreds of places, so the word spaces are measured once.
        const others = placed.map((other) => ({
            box: other.box,
            both: wordSpaceOf(one, measure) + wordSpaceOf(other, measure),
        }));
        const isFree = (x: number, y: number) =>
            others.every(({ box, both }) =>
                areApart({ x, y, width: w, height: h }, box, MARGIN * both, MARGIN_ABOVE * both),
            );
        const turn = (hash(title.title) % DIRECTIONS) / DIRECTIONS;
        // Rings around the lead, in the shape of the screen.
        for (let ring = 0; ; ring++) {
            const distance = (placed[0].box.height + h) / 2 + ring * BETWEEN_RINGS;
            const free = Array.from({ length: DIRECTIONS }, (_, step) => {
                const angle = (turn + step / DIRECTIONS) * 2 * Math.PI;
                const [across, down] = [distance * (width / height), distance];
                return { x: Math.cos(angle) * across - w / 2, y: Math.sin(angle) * down - h / 2 };
            }).find(({ x, y }) => isFree(x, y));
            if (free) {
                placed.push(moved(one, free.x, free.y));
                break;
            }
        }
    }
    return placed;
}

/** Boxes that touch can overlap by less than this, in pixels, after they were moved. */
const ROUNDING = 0.001;

/** Moves the stories to the middle of the screen together, and apart until they reach the edges or would touch each other. */
function stretched(clusters: Placed[][], width: number, height: number, measure: Measure): Placed[][] {
    const bounds = clusters.map((titles) => boundsOf(titles.map(({ box }) => box)));
    const movedBy = (part: number) => {
        const moves = movesToEdges(bounds, width, height, part);
        return clusters.map((titles, i) => titles.map((title) => moved(title, moves[i].x, moves[i].y)));
    };
    // Titles of two stories can come closer on the way, where the bounds of their stories reach into each other.
    const areAllApart = (part: number) => {
        const rooms = movedBy(part).map((titles) => roomsOf(titles, measure));
        return rooms.every((a, i) =>
            rooms.slice(i + 1).every((b) => a.every((one) => b.every((other) => areApart(one, other, -ROUNDING)))),
        );
    };
    return movedBy(largest(0, 1, areAllApart));
}

/**
 * How far to move each box so that all of them stand around the middle of the screen, and as many times farther from
 * it as the edges let them, or a part of that way.
 */
function movesToEdges(boxes: Box[], width: number, height: number, part = 1): Point[] {
    const from = middle(boundsOf(boxes));
    const timesX = Math.min(...boxes.map((box) => timesToEdge(middle(box).x - from.x, box.width, width)));
    const timesY = Math.min(...boxes.map((box) => timesToEdge(middle(box).y - from.y, box.height, height)));
    return boxes.map((box) => {
        const { x, y } = middle(box);
        return {
            x: width / 2 - from.x + (x - from.x) * (timesX - 1) * part,
            y: height / 2 - from.y + (y - from.y) * (timesY - 1) * part,
        };
    });
}

/** How many times farther from the middle of the screen a box can stand before it reaches the edge, at least once. */
const timesToEdge = (away: number, size: number, whole: number) =>
    Math.max(1, (whole - size) / 2 / Math.max(1, Math.abs(away)));

export function moved(title: Placed, dx: number, dy: number): Placed {
    return {
        ...title,
        box: { ...title.box, x: title.box.x + dx, y: title.box.y + dy },
        words: title.words.map((word) => ({ ...word, x: word.x + dx, y: word.y + dy })),
    };
}

/** Looks random, but is always the same for the same text. */
export function hash(text: string): number {
    let result = 7;
    for (const letter of text) {
        result = (result * 31 + letter.codePointAt(0)!) % 1_000_003;
    }
    return result;
}

/** As wide as the widest line. */
export function sizeOfText(title: Title, lines: string[], size: number, measure: Measure, span?: Span): Text {
    const weight = weightOf(title, size, span);
    return {
        wordSpace: wordSpaceOf({ weight, size }, measure),
        width: Math.max(...lines.map((line) => measure(line, weight))) * size,
        height: lines.length * size * LINE_HEIGHT,
    };
}

/** A title with its lines centred, in the upper left corner until it is moved to its place. */
export function place(
    title: Title,
    lead: string,
    lines: string[],
    size: number,
    measure: Measure,
    span?: Span,
): Placed {
    const weight = weightOf(title, size, span);
    const widthOf = (text: string) => measure(text, weight) * size;
    const { width, height } = sizeOfText(title, lines, size, measure, span);
    const box = { x: 0, y: 0, width, height };
    const words = lines.flatMap((line, i) =>
        wordsOf(line, widthOf).map(({ text, before }) => ({
            text,
            x: (box.width - widthOf(line)) / 2 + before,
            y: i * size * LINE_HEIGHT,
        })),
    );
    return { ...title, lead, group: null, size, weight, box, words };
}

/**
 * Moves the titles to the middle of the screen together, and apart until they reach the edges. They only get farther from
 * each other.
 */
export function spread(titles: Placed[], width: number, height: number): Placed[] {
    const moves = movesToEdges(
        titles.map(({ box }) => box),
        width,
        height,
    );
    return titles.map((title, i) => moved(title, moves[i].x, moves[i].y));
}

/**
 * The titles of one story around the most read one, or nothing when one finds no place. Between two of them stay the
 * gap and their margins, which are counted in word spaces.
 */
export function scatter(
    titles: Title[],
    sizing: Sizing,
    width: number,
    height: number,
    gap: Size,
    margin: number,
    measure: Measure,
): Placed[] | null {
    const placed: Placed[] = [];
    for (const [i, title] of titles.entries()) {
        const { size, lines } = drawnOnStory(title, sizing, width, measure);
        const one = place(title, titles[0].title, lines, size, measure);
        const own = margin * wordSpaceOf(one, measure);
        const taken = placed.map((other) => {
            const margins = own + margin * wordSpaceOf(other, measure);
            return wider(other.box, gap.width + margins, gap.height + margins);
        });
        const aside = i === 0 ? 0 : asideOf(i, one.box.width, gap.width + 2 * own, width);
        const target = { x: width / 2 + aside, y: height / 2 };
        const standing = placed.map(({ box }) => box);
        const spot = nearestPlace([one.box], [one.box], standing, taken, target, width, height);
        if (!spot) {
            return null;
        }
        placed.push(moved(one, spot.x, spot.y));
    }
    return spread(placed, width, height);
}
