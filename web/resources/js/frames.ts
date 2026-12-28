import { useEffect, useState } from 'react';

/** In milliseconds. A screen shows a new frame every 17 ms or faster. */
const SLOW_FRAME = 30;
const WATCHED = 24;

/** Called with the time of every frame, says when more than a third of the last ones were slow. Single slow ones are normal. */
export function watchFrames(): (time: number) => boolean {
    let before = Infinity;
    let frames = 0;
    let slow = 0;
    return (time) => {
        slow += time - before > SLOW_FRAME ? 1 : 0;
        before = time;
        if (++frames < WATCHED) {
            return false;
        }
        const tooSlow = slow > WATCHED / 3;
        frames = slow = 0;
        return tooSlow;
    };
}

/** What may move at rest: the words, and how many of the two pictures of the background. */
interface Pace {
    words: boolean;
    rows: number;
}

/**
 * Less and less for a computer that is too slow. With one picture only every second row moves, which still looks like
 * two directions.
 */
const PACES: Pace[] = [
    { words: true, rows: 2 },
    { words: false, rows: 1 },
    { words: false, rows: 0 },
];
const LAST = PACES.length - 1;

/** What may move now. A computer that was too slow once gets no faster pace again. */
export function usePace(resting: boolean): Pace {
    const [pace, setPace] = useState(0);
    useEffect(() => {
        if (!resting || pace === LAST) {
            return;
        }
        const tooSlow = watchFrames();
        let frame = requestAnimationFrame(function next(time) {
            if (tooSlow(time)) {
                setPace(pace + 1);
            } else {
                frame = requestAnimationFrame(next);
            }
        });
        return () => cancelAnimationFrame(frame);
    }, [resting, pace]);
    return PACES[resting ? pace : LAST];
}
