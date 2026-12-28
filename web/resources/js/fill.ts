import type { Clicks } from './generated/Clicks';
import type { Title } from './generated/Title';
import { roomOfStream } from './flows';
import {
    type Breaks,
    type Drawn,
    type Measure,
    type Placed,
    type Span,
    MARGIN,
    READ_AT_ONCE,
    WIDE_MARGIN,
    cloud,
    drawnOnStory,
    leastOnStory,
    linesOf,
    marginOfStory,
    roomInStory,
    scatter,
    shownInCloud,
    sizeOfText,
} from './layout';
import { type Block, type Page, type Plan, planPage } from './plan';

/** More stories of several titles would make a crowd, in which no story stands out. */
const MOST_STORIES = 15;
/** Stories of one title take less room, so there can be more of them while all their titles are no more than this. */
const MOST_TITLES = 50;
/**
 * How much of the box around it a story in a cloud fills with its titles and the gaps between them, standing in rings
 * around the most read one: the median of real stories, measured by e2e/capacity.ts.
 */
const PACKING = 0.74;

/** What there is to show, and how it is placed once the plan says how much of it and how big. */
export interface Task {
    page: Page;
    place: (plan: Plan) => Placed[] | null;
}

/** A cloud of the most read stories. */
export const fillMonth = (stories: Drawn[], width: number, height: number, measure: Measure, span?: Span) =>
    fill(cloudTask(stories, width, height, measure, span));

/** The titles of one story around the most read one, spread over the whole screen, with room for their streams. */
export const fillStory = (titles: Title[], clicks: Clicks[], width: number, height: number, measure: Measure) =>
    fill(storyTask(titles, clicks, width, height, measure));

/**
 * The plan knows how much room the titles need, but not their places. When one finds none, the page is planned again
 * for a tenth less room: usually with fewer titles, the last ones left out, and not with all of them a tenth smaller.
 * Sizes made more alike would keep the titles, but then they would no longer follow the views. This ends, because a
 * plan never takes more room than it is given, and with too little for one title there is none.
 */
function fill({ page, place }: Task): Placed[] {
    let plan = planPage(page);
    while (plan) {
        const placed = place(plan);
        if (placed) {
            const { contrast } = plan.sizing;
            return placed.map((title) => ({ ...title, contrast }));
        }
        plan = planPage(page, plan.load * 0.9);
    }
    return [];
}

export function cloudTask(stories: Drawn[], width: number, height: number, measure: Measure, span?: Span): Task {
    const offered = stories.filter(
        (_, i) => i < MOST_STORIES || stories.slice(0, i + 1).flatMap(({ titles }) => titles).length <= MOST_TITLES,
    );
    const breaks: Breaks = new Map();
    const blocks = offered.map(({ titles }): Block => ({
        views: titles[0].views,
        smallest: READ_AT_ONCE,
        sizeAt: (sizing) => {
            const texts = shownInCloud(titles, sizing).map(({ title, size }) =>
                sizeOfText(title, linesOf(title, size, width, measure, span, breaks), size, measure, span),
            );
            // The widest title reaches the sides of a story, and mostly small ones its top and bottom.
            const widest = texts.reduce((a, b) => (b.width > a.width ? b : a));
            const leastSpace = Math.min(...texts.map(({ wordSpace }) => wordSpace));
            const spaces = marginOfStory(texts.length);
            const margin = { width: spaces * widest.wordSpace, height: spaces * leastSpace };
            if (texts.length === 1) {
                return { ...widest, margin };
            }
            // Blocks in the proportions of the screen fill it evenly.
            const area = roomInStory(texts) / PACKING;
            const across = Math.max(widest.width, Math.sqrt((area * width) / height));
            return { width: across, height: area / across, margin };
        },
    }));
    return {
        page: { width, height, blocks, gapFor: () => ({ width: 0, height: 0 }) },
        place: ({ count, sizing }) => cloud(offered.slice(0, count), sizing, width, height, measure, span),
    };
}

export function storyTask(titles: Title[], clicks: Clicks[], width: number, height: number, measure: Measure): Task {
    // The more titles, the stronger the strongest stream between them can be.
    const gaps = titles.map((_, i) => roomOfStream(titles.slice(0, i + 1), clicks, width, height));
    // A stream stands as far from its titles as they would stand from each other.
    const margin = gaps.at(-1)?.width ? WIDE_MARGIN : MARGIN;
    const gapFor = (count: number) => gaps[count - 1];
    const breaks: Breaks = new Map();
    const blocks = titles.map((title, i): Block => {
        return {
            views: title.views,
            smallest: leastOnStory(i),
            sizeAt: (sizing) => {
                const { size, lines } = drawnOnStory(title, sizing, width, measure, breaks);
                const text = sizeOfText(title, lines, size, measure);
                return { ...text, margin: { width: margin * text.wordSpace, height: margin * text.wordSpace } };
            },
        };
    });
    return {
        page: { width, height, blocks, gapFor },
        place: ({ count, sizing }) =>
            scatter(titles.slice(0, count), sizing, width, height, gapFor(count), margin, measure),
    };
}
