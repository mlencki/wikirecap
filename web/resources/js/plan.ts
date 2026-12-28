import type { Size } from './boxes';
import { largest } from './largest';
import type { Sizing } from './layout';

/*
 * How many titles a page shows and how big they are, from the room it has, before anything is placed.
 * Planned first, because finding the sizes by placing the titles again and again is slow.
 */

/**
 * How much of the screen the placement can fill with titles and the gaps around them before one finds no place: the
 * median of real pages of more than three titles or stories, measured by e2e/capacity.ts.
 */
export const CAPACITY = 0.93;

/**
 * From true to the views to nearly alike, but not quite: the most read title stays the biggest. Fine enough: a step
 * changes how much bigger a title is than one read ten times less by 6%.
 */
const CONTRASTS = Array.from({ length: 20 }, (_, i) => 1 - i / 20);

/** What stands on a page as one: a title, or in a cloud a story with its titles around the most read one. */
export interface Block {
    views: number;
    /** The size that its most read title has to reach for the block to be shown. The first block is shown at any. */
    smallest: number;
    sizeAt: (sizing: Sizing) => Room;
}

/** A block and what it keeps free at each of its sides, and above and below it. */
export interface Room extends Size {
    margin: Size;
}

/** What a page has to show, the most important first, and the room for it. */
export interface Page extends Size {
    blocks: Block[];
    /** What stands between any two of so many blocks, besides their own margins. */
    gapFor: (count: number) => Size;
}

export interface Plan {
    count: number;
    sizing: Sizing;
    /** How full the page is: 1 when nothing more should fit. */
    load: number;
}

/**
 * The most blocks that can be read at sizes true to their views, as big as they fit. Sizes differ less than the views
 * only when others are left out and those cannot fill the page, because one is as wide or as high as the screen: as
 * little less as changes that. Nothing when there is no room for one block.
 */
export function planPage(page: Page, mostLoad = 1): Plan | null {
    // Not `>`: a page without a width or a height has a load of NaN, and no room either.
    if (page.blocks.length === 0 || !(loadOf(sizesAt(page, 1, { scale: 0, contrast: 1 }), page) <= mostLoad)) {
        return null;
    }
    let most = { count: 0, scale: 0, contrast: 1 };
    for (const contrast of CONTRASTS) {
        const readable = { ...readableBlocks(page, contrast, mostLoad), contrast };
        const showsAll = readable.count === page.blocks.length;
        if (showsAll || isFilled(page, readable, mostLoad)) {
            return biggest(page, readable, mostLoad);
        }
        if (readable.count > most.count) {
            most = readable;
        }
    }
    return biggest(page, most, mostLoad);
}

/** So many blocks fit at this scale, at which the smallest title that has to be readable just is. */
interface Readable extends Sizing {
    count: number;
}

const sizesAt = ({ blocks }: Page, count: number, sizing: Sizing) =>
    blocks.slice(0, count).map(({ sizeAt }) => sizeAt(sizing));

const areInside = (sizes: Room[], page: Page) =>
    sizes.every(({ width, height }) => width <= page.width && height <= page.height);

function readableBlocks(page: Page, contrast: number, mostLoad: number): Omit<Readable, 'contrast'> {
    // One block is always shown, also where its titles have to be smaller than they should.
    let readable = { count: 1, scale: 0 };
    let scale = 0;
    for (const [i, { views, smallest }] of page.blocks.entries()) {
        scale = Math.max(scale, smallest / Math.sqrt(views) ** contrast);
        const sizes = sizesAt(page, i + 1, { scale, contrast });
        if (loadOf(sizes, page) > mostLoad || !areInside(sizes, page)) {
            break;
        }
        readable = { count: i + 1, scale };
    }
    return readable;
}

/** Whether the blocks take all the room they may, before one of them is as wide or high as the screen. */
function isFilled(page: Page, readable: Readable, mostLoad: number): boolean {
    const scale = largestScale(
        page,
        readable,
        (sizing) => loadOf(sizesAt(page, readable.count, sizing), page) <= mostLoad,
    );
    return areInside(sizesAt(page, readable.count, { ...readable, scale }), page);
}

function biggest(page: Page, readable: Readable, mostLoad: number): Plan {
    const { count, contrast } = readable;
    const isRight = (sizing: Sizing) => {
        const sizes = sizesAt(page, count, sizing);
        return loadOf(sizes, page) <= mostLoad && areInside(sizes, page);
    };
    const sizing = { scale: largestScale(page, readable, isRight), contrast };
    return { count, sizing, load: loadOf(sizesAt(page, count, sizing), page) };
}

/**
 * The largest scale, from the readable one on, at which the blocks are right, or one just above which they are not. A
 * larger one can be right again, because a title that grows is broken into more lines, or finds a place where a smaller
 * one did not; it is not looked for.
 */
export function largestScale(
    page: Page,
    { count, scale, contrast }: Readable,
    isRight: (sizing: Sizing) => boolean,
): number {
    const mostViews = Math.max(...page.blocks.slice(0, count).map(({ views }) => views));
    // At the highest one the most read title is as high as the screen.
    const highest = page.height / Math.sqrt(mostViews) ** contrast;
    return largest(scale, highest, (tried) => isRight({ scale: tried, contrast }));
}

/**
 * How much of what the page can hold these blocks take: of its area with the gaps around them, or of its height for
 * those too wide to stand side by side, or of its width for those too high to stand one above another.
 */
export function loadOf(sizes: Room[], { width, height, gapFor }: Page): number {
    const gap = gapFor(sizes.length);
    const across = sizes.map((size): Part => ({ length: size.width, gap: gap.width + 2 * size.margin.width }));
    const down = sizes.map((size): Part => ({ length: size.height, gap: gap.height + 2 * size.margin.height }));
    return Math.max(
        areaOf(sizes, gap) / (width * height * CAPACITY),
        lengthOf(down.filter((_, i) => lengthOf([across[i], across[i]]) > width)) / height,
        lengthOf(across.filter((_, i) => lengthOf([down[i], down[i]]) > height)) / width,
    );
}

/** The blocks with their margins and the gaps between them. */
export const areaOf = (sizes: Room[], gap: Size) =>
    sum(
        sizes.map(
            ({ width, height, margin }) =>
                (width + gap.width + 2 * margin.width) * (height + gap.height + 2 * margin.height),
        ),
    );

/** A block in a row or a column, and the gap to the next one if that keeps as much free. */
interface Part {
    length: number;
    gap: number;
}

/**
 * The first and the last block may stand at the edge of the screen, so half of the gap of each is not needed. These are
 * the ones with the smallest gaps, because the biggest are placed first and the others around them.
 */
function lengthOf(parts: Part[]): number {
    const gaps = parts.map(({ gap }) => gap).toSorted((a, b) => a - b);
    const [first = 0, last = first] = gaps;
    return sum(parts.map(({ length }) => length)) + sum(gaps) - (first + last) / 2;
}

const sum = (numbers: number[]) => numbers.reduce((all, number) => all + number, 0);
