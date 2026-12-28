import type { Placed } from './layout';

/** How a title or a number looks while one is chosen. */
export type Level = 'plain' | 'chosen' | 'related' | 'quiet';

/** What is pointed at, and what belongs to it. */
export interface Pointed {
    /** The title pointed at, or in a cloud the lead of the story pointed at. */
    active: string | null;
    /** The view is a month or a year, where all titles of a story light up together. */
    isCloud: boolean;
    /** Titles joined to the active one by readers' clicks. */
    near: Set<string>;
    /** The group of the story pointed at. */
    group: number | null;
    /** Titles that rose on the chosen day; they are lit while nothing is pointed at. */
    rising: Set<string>;
}

/** How a title looks: the one pointed at is lit, what belongs to it a little less, the rest fades. */
export function levelOf({ title, lead, group }: Placed, pointed: Pointed): Level {
    if (pointed.active === null) {
        return pointed.rising.has(title) ? 'chosen' : 'plain';
    }
    if (title === pointed.active || (pointed.isCloud && lead === pointed.active)) {
        return 'chosen';
    }
    if (pointed.near.has(title) || (group !== null && group === pointed.group)) {
        return 'related';
    }
    return 'quiet';
}

/** How a number looks. `ends` are the titles it belongs to: two for a stream of a story, one in an article. */
export function levelOfNumber(
    { ends, isInTheWay }: { ends: string[]; isInTheWay: boolean },
    { active, near }: Pointed,
): Level {
    if (active === null) {
        return isInTheWay ? 'quiet' : 'plain';
    }
    if (ends.includes(active)) {
        return 'chosen';
    }
    // Two titles near the active one may have a stream of their own, which has nothing to do with it.
    return ends.length === 1 && near.has(ends[0]) ? 'related' : 'quiet';
}
