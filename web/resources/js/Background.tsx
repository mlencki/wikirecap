import { type CSSProperties, type Ref, useImperativeHandle, useLayoutEffect, useRef, useState } from 'react';
import { reachOf } from './flights';
import type { Placed } from './layout';
import { DRIFT, type Line, type Place, ROW_HEIGHT, ROW_SIZE, lineOf, reserve, writeRow } from './textBehind';

/** What the text behind says to the page once it is written for its titles, so that they can come out of it. */
export interface Finder {
    titles: Placed[];
    /**
     * Looks how far the rows have slid, and tells the line of the text from which a title rises now and to which it
     * goes back. Looks once for all titles, because the browser may have to lay the page out for it.
     */
    look: () => (title: Placed) => Line;
}

/** For the stylesheet, which slides the pictures and on a phone cuts them after a whole row. */
const SIZES = { '--drift': `${DRIFT}px`, '--row': `${ROW_HEIGHT}px` } as CSSProperties;

interface Props {
    list: string[];
    /** The titles of the page, which are written behind their places; none until they are laid out. */
    titles: Placed[];
    /** The size of `main`. */
    width: number;
    height: number;
    /** How many of the two pictures move. */
    drifting: number;
    /** Null until there are titles. */
    finder: Ref<Finder | null>;
}

/**
 * Titles of the month as very faint running text: how much there is to read. Odd and even rows are two pictures
 * that slide in opposite directions, because sliding a picture is cheap even without a graphics card, and sliding
 * text is not. Words of the page come out of this text and go back into it.
 */
export default function Background({ list, titles, width, height, drifting, finder }: Props) {
    const rows = useRef<HTMLDivElement>(null);
    const [widthOf] = useState(measureText);
    // What is drawn, and what it depends on.
    const picture = useRef<{ text: string; height: number; reserved: Place[]; places: Place[] }>(null);
    useLayoutEffect(() => {
        if (titles.length === 0) {
            return;
        }
        const text = [width, ...list].join('\n');
        const last = picture.current;
        if (last?.text !== text || last.height !== height) {
            // Kept while the text is the same: a story opened from a month, and the way back, must not change it. Their
            // heights differ, so a new height only adds rows or takes them away, and after it titles rise from the
            // row behind them.
            const reserved =
                last?.text === text
                    ? last.reserved
                    : reserve(titles, widthOf, shiftsOf(rows.current!), { width, height });
            const canvases = [...rows.current!.querySelectorAll('canvas')];
            // Wider than `main`: the text runs to the edges of the screen (app.css).
            const across = rows.current!.clientWidth + DRIFT;
            const places = canvases.flatMap((canvas, i) =>
                draw(canvas, list, reserved, i, across, Math.ceil(height), widthOf),
            );
            picture.current = { text, height, reserved, places };
        }
    }, [list, titles, width, height, widthOf]);

    // After the drawing above and before the effects of the page, which asks in the same turn.
    useImperativeHandle<Finder | null, Finder | null>(
        finder,
        () =>
            titles.length === 0
                ? null
                : {
                      titles,
                      look: () => {
                          const area = { width, height };
                          const { places } = picture.current!;
                          const shifts = shiftsOf(rows.current!);
                          return (title) => lineOf(title, places, widthOf, shifts, area, reachOf(area));
                      },
                  },
        [titles, width, height, widthOf],
    );

    return (
        <div ref={rows} className="background" style={SIZES} aria-hidden="true">
            {[0, 1].map((layer) => (
                // Paused and not removed, or the text would jump.
                <div
                    key={layer}
                    className="layer"
                    style={{ animationPlayState: layer < drifting ? 'running' : 'paused' }}
                >
                    <canvas />
                </div>
            ))}
        </div>
    );
}

/** How far the pictures are from the left edge of `main` now: they move by an animation that only the browser knows. */
function shiftsOf(rows: HTMLElement) {
    const main = rows.parentElement!.getBoundingClientRect();
    return [...rows.querySelectorAll('.layer')].map((layer) => layer.getBoundingClientRect().left - main.left);
}

const FONT = `${ROW_SIZE}px "Inter Tight Variable", sans-serif`;

/** Measures titles in the type of the text, each only once: the text is written anew for every page. */
function measureText() {
    const pen = document.createElement('canvas').getContext('2d')!;
    pen.font = FONT;
    const known = new Map<string, number>();
    return (title: string) => {
        if (!known.has(title)) {
            known.set(title, pen.measureText(title).width);
        }
        return known.get(title)!;
    };
}

/** Pixels of one picture. Safari refuses pictures that are much bigger, and then the page is not drawn at all. */
const MOST_PIXELS = 4_000_000;

/** Draws every second row, beginning with the given one, and tells where every title is. */
function draw(
    canvas: HTMLCanvasElement,
    list: string[],
    reserved: Place[],
    layer: number,
    width: number,
    height: number,
    widthOf: (title: string) => number,
): Place[] {
    // The text is faint, so on a big screen it may have fewer pixels than the screen.
    const scale = Math.min(2, window.devicePixelRatio, Math.sqrt(MOST_PIXELS / (width * height)));
    canvas.width = Math.round(width * scale);
    canvas.height = Math.round(height * scale);
    // Exactly one pixel of the picture for one of the screen.
    canvas.style.width = `${canvas.width / scale}px`;
    canvas.style.height = `${canvas.height / scale}px`;
    const pen = canvas.getContext('2d')!;
    pen.scale(scale, scale);
    pen.font = FONT;
    pen.fillStyle = getComputedStyle(canvas).color;
    // Every title three times: a half in its place and a quarter a pixel to each side. Small text that slides by
    // parts of a pixel gets sharp and soft by turns, which looks like jumping; text that is a little soft from the
    // beginning stays the same.
    pen.globalCompositeOperation = 'lighter';
    const pixel = 1 / scale;
    const places: Place[] = [];
    let next = layer * Math.floor(list.length / 2);
    for (let row = layer; row * ROW_HEIGHT < height; row += 2) {
        const own = reserved.filter((place) => place.row === row);
        const filled = writeRow(row, own, list, next, width, widthOf);
        next = filled.next;
        for (const { title, x } of filled.places) {
            for (const [shift, part] of [
                [-pixel, 0.25],
                [0, 0.5],
                [pixel, 0.25],
            ]) {
                pen.globalAlpha = part;
                pen.fillText(title, x + shift, row * ROW_HEIGHT + ROW_SIZE);
            }
        }
        places.push(...filled.places);
    }
    return places;
}
