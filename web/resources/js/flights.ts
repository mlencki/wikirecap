import { type Transition, calcGeneratorDuration, spring } from 'motion/react';
import { type Box, type Point, type Size, middle } from './boxes';
import type { Placed } from './layout';
import { type Line, ROW_SIZE } from './textBehind';

/*
 * When every title of a new page flies, and how long. All times are in seconds.
 */

/** A flight over the whole screen, from corner to corner: about the time in which a change of a chart is followed. */
const ACROSS = 1;
/**
 * How long a title takes to light up or to give way. In the text behind it is lit before it rises, so that the eye
 * finds it, and the lead alone. Set by eye.
 */
export const LIT = 0.3;
/** From the first to the last story: all of them are seen as one movement. */
export const WAVE = 0.5;
/** What leaves goes back into the text, all at once: a little less than a usual flight. Set by eye. */
export const LEAVING = 0.35;

/** A title on the screen, with what tells it from the same title in another language. */
export interface Entry {
    key: string;
    title: Placed;
}

export interface Flight {
    /** Where the title is when the change begins. */
    from: Box;
    /** The line of the text out of which it rises, or null when it is on the screen already. */
    line: Line | null;
    /** When the title begins to be lit in the text behind, and when it leaves. */
    lit: number;
    start: number;
    /** Until the eye sees it arrive. */
    duration: number;
    /** It stood still on the page before, so it begins slowly. */
    isFromRest: boolean;
}

/**
 * Where titles are, by their keys: each in its place, and one that is caught in the air anywhere between that and where
 * it came from.
 */
export type Places = Map<string, Box[]>;

export type Phase = 'waiting' | 'flying' | 'landed';

interface NewPage {
    titles: Entry[];
    /** Where the titles on the screen are. */
    before: Places;
    /** What the page is about, then what the one before was about: the eye is at the first of them that is here. */
    about: string[];
    area: Size;
    lineOf: (title: Placed) => Line;
    /** The reader wants no motion. */
    still: boolean;
}

/** What leaves, first; then the lead alone, and then the others as one wave from it. */
export function planFlights({ titles, before, about, area, lineOf, still }: NewPage) {
    const flights = new Map<string, Flight>();
    if (still) {
        return { flights, end: 0 };
    }
    const wave = waveOf(titles, before, about, area);
    // What leaves is removed a frame or two after `LEAVING`, and needs its line until then.
    let end = before.size > 0 ? restOf(LEAVING) : 0;
    for (const { key, title } of titles) {
        const old = before.get(key);
        const line = old ? null : lineOf(title);
        const from = line ? [{ ...line, height: ROW_SIZE }] : old!;
        const lit = old ? 0 : wave(title);
        const start = old ? 0 : lit + LIT;
        const duration = Math.max(...from.map((box) => durationOf(box, title.box, area)));
        const isFromRest = old?.length === 1;
        flights.set(key, { from: from[0], line, lit, start, duration, isFromRest });
        end = Math.max(end, start + (isFromRest ? duration : restOf(duration)));
    }
    return { flights, end };
}

/** Says when a title that was not on the screen is lit. */
function waveOf(entries: Entry[], before: Places, about: string[], { width, height }: Size) {
    const titles = entries.map(({ title }) => title);
    const first =
        about.flatMap((name) => titles.filter(({ title }) => title === name))[0] ??
        titles.reduce((a, b) => (b.size > a.size ? b : a));
    const isHere = entries.some(({ key, title }) => title === first && before.has(key));
    const cleared = before.size > 0 ? LEAVING : 0;
    const others = isHere ? cleared : cleared + LIT;

    // A story rises as one, from where its lead is. Where there is only one story, its titles follow each other.
    const isOneStory = titles.every(({ lead }) => lead === first.lead);
    const leads = new Map(titles.filter(({ title, lead }) => title === lead).map((title) => [title.lead, title]));
    const placeOf = (title: Placed) => middle(((!isOneStory && leads.get(title.lead)) || title).box);

    const center = middle(first.box);
    const awayOf = ({ x, y }: Point) => Math.hypot(x - center.x, y - center.y);
    // The farthest that anything can be from the first title.
    const reach = Math.max(...[0, width].flatMap((x) => [0, height].map((y) => awayOf({ x, y }))));
    return (title: Placed) => (title === first ? cleared : others + (WAVE * awayOf(placeOf(title))) / reach);
}

/**
 * By the square root of the way, as for a body that is pushed and then braked with one force: a near title is not slow
 * and a far one does not rush. The way is that of the corner that moves most, because titles also grow.
 */
export function durationOf(from: Box, to: Box, { width, height }: Size) {
    const ways = [0, 1].flatMap((right) =>
        [0, 1].map((down) =>
            Math.hypot(
                to.x + right * to.width - from.x - right * from.width,
                to.y + down * to.height - from.y - down * from.height,
            ),
        ),
    );
    return ACROSS * Math.sqrt(Math.max(...ways) / Math.hypot(width, height));
}

/**
 * How far a title goes in the time in which what leaves goes back. A place in the text that is farther is not behind
 * it: on the way there it would rush.
 */
export const reachOf = ({ width, height }: Size) => (LEAVING / ACROSS) ** 2 * Math.hypot(width, height);

/** A spring goes on from where a title is and with its speed, so a flight can be turned at any moment. */
export const springOf = (duration: number) => ({ type: 'spring', visualDuration: duration, bounce: 0 }) as const;

/** When a spring that is seen to arrive after `duration` is at rest. Motion moves every value from 0 to 100%. */
export const restOf = (duration: number) =>
    calcGeneratorDuration(spring({ ...springOf(duration), keyframes: [0, 100] })) / 1000;

interface Moment {
    /** The word is on the screen already, also while it is going back into the text. */
    isHere: boolean;
    isOnDay: boolean;
    /** In seconds: how long words move from one day to the next. */
    moveTime: number;
    still: boolean;
}

/** How a word gets to its place: by the flight of its title, when there is one, or from one day to the next. */
export function transitionOf(flight: Flight | undefined, { isHere, isOnDay, moveTime, still }: Moment): Transition {
    if (still) {
        return { duration: 0 };
    }
    if (!flight || isOnDay) {
        return {
            transform: { duration: moveTime, ease: 'easeInOut' },
            opacity: { duration: isOnDay ? moveTime : LIT },
        };
    }
    const { lit, start, duration, isFromRest } = flight;
    if (isHere) {
        return {
            transform: isFromRest ? { duration, ease: 'easeInOut' } : springOf(duration),
            opacity: { duration: LIT },
        };
    }
    return {
        transform: { ...springOf(duration), delay: start },
        opacity: { duration: start - lit, delay: lit },
    };
}

/**
 * The titles to draw: those `onScreen` until the change is planned; then, while it waits, those of both pages, the
 * ones that stay as they were; then only the new ones.
 */
export function drawnNow<T extends Entry>(phase: Phase | 'unplanned', entries: T[], onScreen: T[]): T[] {
    if (phase === 'unplanned') {
        return onScreen;
    }
    if (phase !== 'waiting') {
        return entries;
    }
    const old = new Map(onScreen.map((entry) => [entry.key, entry]));
    const stays = new Set(entries.map(({ key }) => key));
    // In the order of the new page, so that nothing changes its place in the document when the flights begin.
    return [...entries.map((entry) => old.get(entry.key) ?? entry), ...onScreen.filter(({ key }) => !stays.has(key))];
}

/** Where the titles on the screen are when the page changes again, during a change or after it. */
export function placesNow(
    onScreen: Entry[],
    { phase, places, flights }: { phase: Phase; places: Places; flights: Map<string, Flight> },
): Places {
    // Nothing has set off for the new page yet.
    if (phase === 'waiting') {
        return places;
    }
    return new Map(
        onScreen.map(({ key, title }) => {
            const flight = phase === 'flying' && flights.get(key);
            return [key, flight ? [flight.from, title.box] : [title.box]];
        }),
    );
}

/**
 * The line of the text to which every title goes back that may have to during a change: those still `leaving` since the
 * change before, those that were on the page, and the new ones, which can be replaced before they were ever lit.
 */
export function linesBack(
    leaving: Map<string, Line>,
    before: Entry[],
    flights: Map<string, Flight>,
    lineOf: (title: Placed) => Line,
): Map<string, Line> {
    return new Map([
        ...leaving,
        ...[...flights].flatMap(([key, { line }]): [string, Line][] => (line ? [[key, line]] : [])),
        ...before.map(({ key, title }): [string, Line] => [key, lineOf(title)]),
    ]);
}
