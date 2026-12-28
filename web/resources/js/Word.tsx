import * as m from 'motion/react-m';
import { useEffect, useLayoutEffect, useRef } from 'react';
import { type Flight, LEAVING, transitionOf } from './flights';
import { type Measure, type Placed, hash, wordsOf } from './layout';
import type { Level } from './levels';
import { FONT_SIZE } from './measure';
import type { Line } from './textBehind';

const OPACITY: Record<Level, number> = { plain: 1, chosen: 1, related: 0.6, quiet: 0.12 };

/**
 * The words of a cloud float at rest. In between they are paused and not put back, or they would jump. While they fly
 * they lose it on the way, and then all begin again from their places.
 */
export type Floating = 'yes' | 'paused' | 'gone';

/** `translate` is added to the `transform` that puts the word in its place. */
const FLOATING = { translate: ['0 0', '4px -3px', '0 -6px', '-4px -3px', '0 0'], easing: 'ease-in-out' };

interface Props {
    word: Placed['words'][number];
    /** Which word of the title. */
    index: number;
    title: Placed;
    titleKey: string;
    level: Level;
    /** While the page changes: when and how long the title flies. */
    flight: Flight | undefined;
    /** The new page is being drawn, and nothing moves yet. */
    isWaiting: boolean;
    isOnDay: boolean;
    /** In seconds: how long words move from one day to the next. */
    moveTime: number;
    still: boolean;
    floating: Floating;
    measure: Measure;
}

/** A word of a title that comes out of the running text in the background and goes back there. */
export default function Word(props: Props) {
    const { word, index, title, titleKey, level, flight, isWaiting, isOnDay, moveTime, still, floating, measure } =
        props;
    // Its flight begins at once when it is on the screen already, also while it was going back into the text.
    const isHere = useRef(false);
    useEffect(() => {
        if (!isWaiting) {
            isHere.current = true;
        }
    }, [isWaiting]);

    const element = useRef<HTMLLIElement>(null);
    // Not an animation of the stylesheet: that begins again when the word gets another place in the document.
    const animation = useRef<Animation>(null);
    const floated = useRef('none');
    // All words are read before any is written to, or the browser would compute the styles again for each of them.
    useLayoutEffect(() => {
        if (floating === 'gone' && animation.current) {
            floated.current = getComputedStyle(element.current!).translate;
        }
    }, [floating]);
    useEffect(() => {
        if (floating === 'yes') {
            const story = hash(title.lead);
            // The words of a story float together.
            animation.current ??= element.current!.animate(FLOATING, {
                duration: (9 + (story % 7)) * 1000,
                direction: story % 2 ? 'reverse' : 'normal',
                iterations: Infinity,
            });
            animation.current.play();
        } else {
            animation.current?.pause();
        }
        if (floating === 'gone' && animation.current) {
            animation.current.cancel();
            animation.current = null;
            const back = { translate: [floated.current, 'none'], easing: 'ease-in-out' };
            element.current!.animate(back, LEAVING * 1000);
        }
    }, [floating, title.lead]);

    // All words of a title together are one line, as wide as the title is written in the text behind.
    const inText = ({ x, y, width }: Line) => {
        const whole = title.words.map(({ text }) => text).join(' ');
        const widthOf = (text: string) => measure(text, title.weight, title.isSource);
        const size = width / widthOf(whole);
        return transformAt(x + wordsOf(whole, widthOf)[index].before * size, y, size, false);
    };
    // Invisible, because the text behind shows the title already.
    // A title that was on the screen may have a word cut in two now, and the new piece comes from where the title was.
    const hidden = flight && { transform: inText(flight.line ?? flight.from), opacity: 0 };
    const place = {
        // Between days a title fades where it is: a flight into the text behind every day is too much.
        transform: transformAt(word.x, word.y, title.size, title.turned ?? false),
        opacity: title.isHidden ? 0 : OPACITY[level],
    };

    return (
        <m.li
            ref={element}
            className="word"
            // The names of sources are words of the interface, which is in English.
            lang={title.isSource ? 'en' : undefined}
            data-title={title.id ?? title.title}
            data-level={level}
            data-source={title.isSource}
            // One word per title is read aloud, with the whole title.
            aria-hidden={index > 0}
            aria-label={index === 0 ? title.title : undefined}
            style={{ fontSize: FONT_SIZE, fontWeight: title.weight }}
            initial={hidden ?? false}
            animate={isWaiting && !isHere.current && hidden ? hidden : place}
            // Known only when the word leaves, because the text behind has moved since it came.
            variants={{
                back: (back: Map<string, Line>) => ({
                    // Every title that is drawn during a change has a line (`linesBack`).
                    transform: inText(back.get(titleKey)!),
                    opacity: 0,
                    transition: still
                        ? { duration: 0 }
                        : {
                              transform: { duration: LEAVING, ease: 'easeInOut' },
                              // Evenly, so that it can still be seen when it is back in its row.
                              opacity: { duration: LEAVING, ease: 'linear' },
                          },
                }),
            }}
            exit="back"
            transition={transitionOf(flight, { isHere: isHere.current, isOnDay, moveTime, still })}
        >
            {word.text}
        </m.li>
    );
}

// Always with a rotation, so that a word can turn on its way: only the numbers of the same pattern are animated.
const transformAt = (x: number, y: number, size: number, turned: boolean) =>
    `translate(${x.toFixed(2)}px, ${y.toFixed(2)}px) rotate(${turned ? -90 : 0}deg) scale(${(size / FONT_SIZE).toFixed(4)})`;
