import { cdxIconPause, cdxIconPlay } from '@wikimedia/codex-icons';
import { curveMonotoneX, line } from 'd3-shape';
import type { CSSProperties } from 'react';
import Icon from './Icon';
import type { Step } from './generated/Step';
import { dayName, monthOf, monthWord, stepName } from './steps';

interface Props {
    /** The days of a month, or the weeks of a year. */
    steps: Step[];
    /** What the steps are called together: "The whole month". */
    whole: string;
    /** One step in words, for buttons: "day" or "week". */
    unit: 'day' | 'week';
    /** Views in every step, for the line. */
    views: number[];
    at: number | null;
    playing: boolean;
    /** In seconds: how long the titles move from one step to the next, and the line with them. */
    moveTime: number;
    choose: (at: number | null) => void;
    play: () => void;
}

const WIDTH = 600;
const HEIGHT = 40;

/** Keys that do not move a slider that stands at its first step. */
const TO_FIRST = ['Home', 'ArrowLeft', 'ArrowDown', 'PageDown'];

/**
 * A line of the views in every step, below the titles. Choosing a step shows the titles as big as in it; while the
 * steps play, the line turns blue up to the step. The ends of a month are named by their days, those of a year by
 * their months.
 */
export default function Timeline({ steps, whole, unit, views, at, playing, moveTime, choose, play }: Props) {
    const most = Math.max(1, ...views);
    const xOf = (day: number) => (steps.length < 2 ? WIDTH / 2 : (day / (steps.length - 1)) * WIDTH);
    const yOf = (value: number) => HEIGHT - 2 - (value / most) * (HEIGHT - 6);
    const path = line<number>()
        .x((_, day) => xOf(day))
        .y(yOf)
        .curve(curveMonotoneX)(views);
    const label = at === null ? whole : stepName(steps[at]);
    const part = at === null ? 0 : xOf(at) / WIDTH;
    const endName = (day: string) => (unit === 'week' ? monthWord(monthOf(day)) : dayName(day));
    const chooseFirst = () => at === null && choose(0);
    const chart = (
        <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} preserveAspectRatio="none" aria-hidden="true">
            {path && <path d={path} />}
        </svg>
    );
    return (
        <div className="timeline">
            <button type="button" className="play" onClick={play} aria-label={playing ? 'Pause' : `Play the ${unit}s`}>
                <Icon path={(playing ? cdxIconPause : cdxIconPlay) as string} />
            </button>
            <button
                type="button"
                className="when"
                onClick={() => choose(null)}
                disabled={at === null}
                data-day={at !== null}
                aria-label={at === null ? undefined : `${label}. Show ${whole.replace(/^The/, 'the')}`}
            >
                {label}
            </button>
            {/* Its place is kept while the views are not known yet, or the titles above would be laid out twice. */}
            <div className="chart" style={{ '--moving': `${moveTime}s` } as CSSProperties}>
                {views.length > 0 && (
                    <>
                        {chart}
                        {/* The same line in blue, uncovered up to the chosen day. */}
                        <div
                            className="played"
                            style={{ clipPath: `inset(-4px ${((1 - part) * 100).toFixed(2)}% -4px 0)` }}
                        >
                            {chart}
                        </div>
                        {at !== null && (
                            <span
                                className="now"
                                style={{ left: `${part * 100}%`, top: `${(yOf(views[at]) / HEIGHT) * 100}%` }}
                            />
                        )}
                        <span className="end" aria-hidden="true">
                            {endName(steps[0].from)}
                        </span>
                        <span className="end last" aria-hidden="true">
                            {endName(steps[steps.length - 1].to)}
                        </span>
                        <input
                            type="range"
                            min={0}
                            max={steps.length - 1}
                            value={at ?? 0}
                            aria-label={unit === 'day' ? 'Day' : 'Week'}
                            aria-valuetext={label}
                            onChange={(event) => choose(Number(event.target.value))}
                            // While no step is chosen the slider stands at the first one, so choosing it is no change.
                            onClick={chooseFirst}
                            onKeyDown={({ key }) => TO_FIRST.includes(key) && chooseFirst()}
                        />
                    </>
                )}
            </div>
        </div>
    );
}
