import { useEffect, useMemo, useState } from 'react';
import { daysOf } from './days';
import type { Placed } from './layout';
import { type ShownPage, isCloud, periodOf } from './page';
import { stepsOfMonth } from './steps';

/** In seconds. */
const DAY_TIME = 0.8;
/** A year has almost twice as many steps as a month has days. */
const WEEK_TIME = 0.6;
/** The part of a step in which words move to it. The rest is held, so that the eye can see every real day. */
const MOVING_PART = 0.65;

/** The days of a month or the weeks of a year: which one is chosen, and playing them one after another. */
export function usePlaying(page: ShownPage, titles: Placed[]) {
    const [chosen, setChosen] = useState<number | null>(null);
    const [playing, setPlaying] = useState(false);
    // The chosen step belongs to its page, but the stage stays when the page changes.
    const [pageOfStep, setPageOfStep] = useState(page.url);
    if (pageOfStep !== page.url) {
        setPageOfStep(page.url);
        setChosen(null);
        setPlaying(false);
    }

    const period = periodOf(page);
    const stepsOfYear = page.component === 'Year' ? page.props.steps : null;
    const days = isCloud(page) ? daysOf(titles) : 0;
    const steps = useMemo(() => stepsOfYear ?? stepsOfMonth(period, days), [stepsOfYear, period, days]);
    const stepTime = stepsOfYear ? WEEK_TIME : DAY_TIME;
    // A month has no steps until it is laid out.
    const at = chosen !== null && chosen < steps.length ? chosen : null;
    useEffect(() => {
        if (!playing) {
            return;
        }
        const timer = setTimeout(() => {
            const last = at === null || at + 1 >= steps.length;
            setChosen(last ? null : at + 1);
            setPlaying(!last);
        }, stepTime * 1000);
        return () => clearTimeout(timer);
    }, [playing, at, steps, stepTime]);

    return {
        steps,
        /** In seconds: how long words move from one step to the next. */
        moveTime: stepTime * MOVING_PART,
        /** The chosen step, or null for all of them together. */
        at,
        playing,
        choose: (step: number | null) => {
            setPlaying(false);
            setChosen(step);
        },
        play: () => {
            setChosen(playing ? at : (at ?? 0));
            setPlaying(!playing);
        },
    };
}
