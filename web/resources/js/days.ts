import { middle } from './boxes';
import type { Step } from './generated/Step';
import type { StoryInYear } from './generated/StoryInYear';
import type { Drawn, Placed } from './layout';

/**
 * A smaller title cannot be read at all: here small letters are 5 minutes of arc high on a screen, as in the line of
 * an eye test that a healthy eye can just read.
 */
const UNREADABLE = 8;

/**
 * The titles as big as their views on one day. One scale for all titles and days, so that a quiet day looks quiet.
 * With a scale that would let no title grow over its place, most would be too small to be read on most days, so the
 * scale is that of the middle title, and a title never grows over its size in the whole month. Where the month brings
 * the sizes of its titles closer together, so does the day, but the days of one title differ as much as ever.
 */
export function onDay(titles: Placed[], day: number): Placed[] {
    const sizeOf = ({ views = 1, contrast = 1 }: Placed, viewsOfDay: number) =>
        Math.sqrt(views) ** (contrast - 1) * Math.sqrt(viewsOfDay);
    const scales = titles
        .map((title) => title.size / sizeOf(title, Math.max(1, ...(title.daily ?? []))))
        .sort((a, b) => a - b);
    const scale = scales[Math.floor((scales.length - 1) / 2)];
    return titles.map((title) => {
        const size = Math.min(title.size, scale * sizeOf(title, title.daily?.[day] ?? 0));
        const part = size / title.size;
        const { x: cx, y: cy } = middle(title.box);
        const around = (x: number, y: number) => ({ x: cx + (x - cx) * part, y: cy + (y - cy) * part });
        return {
            ...title,
            size,
            box: {
                ...around(title.box.x, title.box.y),
                width: title.box.width * part,
                height: title.box.height * part,
            },
            words: title.words.map((word) => ({ ...word, ...around(word.x, word.y) })),
            isHidden: size < UNREADABLE,
        };
    });
}

/** How many days, or weeks of a year, the titles have views for. */
export const daysOf = (titles: Placed[]) => Math.max(0, ...titles.map(({ daily }) => daily?.length ?? 0));

/** Views of all titles on every day, each title counted once. */
export function totals(titles: Placed[]): number[] {
    const all = [...once(titles).values()];
    return Array.from({ length: daysOf(titles) }, (_, day) => all.reduce((sum, daily) => sum + (daily[day] ?? 0), 0));
}

/** The views on every day by title, because a title can stand in two stories. */
const once = (titles: Placed[]) => new Map(titles.map((title) => [title.title, title.daily ?? []]));

/** Highlighted on a day: at most this many titles. */
const MOST_RISERS = 4;
/** Smaller rises are ordinary ups and downs, for example between weekdays and weekends. */
const LEAST_RISE = 1.5;

/** The titles read much more than on the day before, the biggest rises first. Quiet titles do not count. */
export function risers(titles: Placed[], day: number): string[] {
    if (day === 0) {
        return [];
    }
    const all = [...once(titles)];
    const today = all.map(([, daily]) => daily[day] ?? 0).sort((a, b) => a - b);
    const ordinary = today[Math.floor(today.length / 2)];
    return all
        .map(([title, daily]) => ({
            title,
            views: daily[day] ?? 0,
            rise: (daily[day] ?? 0) / Math.max(1, daily[day - 1] ?? 0),
        }))
        .filter(({ views, rise }) => rise >= LEAST_RISE && views >= ordinary)
        .sort((a, b) => b.rise - a.rise)
        .slice(0, MOST_RISERS)
        .map(({ title }) => title);
}

/**
 * The stories of a year as those of a month are drawn, with the views a day in every step in the place of the views on
 * every day. So the longer last week of a year does not look like a rise.
 */
export const perDay = (stories: StoryInYear[], steps: Step[]): Drawn[] =>
    stories.map(({ group, titles }) => ({
        group,
        titles: titles.map((title) => ({
            ...title,
            daily: title.steps.map((views, step) => views / steps[step].days),
        })),
    }));
