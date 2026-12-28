import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { Finder } from './Background';
import type { Size } from './boxes';
import {
    type Entry,
    type Flight,
    type Phase,
    type Places,
    drawnNow,
    linesBack,
    placesNow,
    planFlights,
} from './flights';
import type { Placed } from './layout';
import type { Level } from './levels';
import { type ShownPage, nameOf, storyOf } from './page';
import type { Line } from './textBehind';

/** A title as it stands on the screen. */
interface Shown extends Entry {
    level: Level;
}

/**
 * The change from one page to the next. While it is `waiting` the titles of both are on the screen, the new ones not
 * yet lit: the first frame of a page takes long to draw, and what moved during it would not be seen.
 */
interface Change {
    page: ShownPage | null;
    titles: Placed[];
    /** Where the titles on the screen were when the change began. */
    places: Places;
    flights: Map<string, Flight>;
    /** Where what leaves goes. */
    back: Map<string, Line>;
    /** In seconds. */
    end: number;
    phase: Phase;
}

const NOTHING: Change = {
    page: null,
    titles: [],
    places: new Map(),
    flights: new Map(),
    back: new Map(),
    end: 0,
    phase: 'landed',
};

interface Props {
    page: ShownPage;
    /** The titles laid out for the page, and as they are now, on the chosen day. */
    titles: Placed[];
    entries: Shown[];
    area: Size;
    still: boolean;
}

/** Takes the titles from one page to the next: out of the text behind (Background.tsx) and back into it. */
export function useFlights({ page, titles, entries, area, still }: Props) {
    const finder = useRef<Finder>(null);
    const [change, setChange] = useState(NOTHING);
    const onScreen = useRef<Shown[]>([]);

    // Before the browser shows anything of the new page.
    useLayoutEffect(() => {
        // The text behind has to be written for this page, because its titles come out of it.
        if (titles === change.titles || titles !== finder.current?.titles) {
            return;
        }
        const before = onScreen.current;
        const places = placesNow(before, change);
        const last = change.page;
        const lineOf = finder.current.look();
        const { flights, end } = planFlights({
            titles: entries,
            before: places,
            about: [nameOf(page), ...(last ? [nameOf(last), storyOf(last)] : [])],
            area,
            lineOf,
            still,
        });
        const leaving = change.phase === 'landed' ? NOTHING.back : change.back;
        setChange({
            page,
            titles,
            places,
            flights,
            end,
            back: linesBack(leaving, before, flights, lineOf),
            phase: still ? 'flying' : 'waiting',
        });
    });

    const { flights, back, end } = change;
    useEffect(() => {
        if (change.phase === 'waiting') {
            // The second frame begins when the first one has been drawn.
            let frame = requestAnimationFrame(() => {
                frame = requestAnimationFrame(() => setChange({ ...change, phase: 'flying' }));
            });
            return () => cancelAnimationFrame(frame);
        }
        if (change.phase === 'flying') {
            const timer = setTimeout(() => setChange({ ...change, phase: 'landed' }), end * 1000);
            return () => clearTimeout(timer);
        }
    }, [change, end]);

    // Compared while drawing, so a new page counts as moving from its very first frame.
    const phase = titles === change.titles ? change.phase : 'unplanned';
    const isWaiting = phase === 'waiting';
    const drawn = drawnNow(phase, entries, onScreen.current);
    useEffect(() => {
        if (!isWaiting) {
            onScreen.current = drawn;
        }
    });

    return {
        finder,
        drawn,
        flights,
        back,
        isWaiting,
        isFlying: phase === 'flying',
        moving: phase !== 'landed',
    };
}
