import { useEffect, useRef } from 'react';
import { type Way, allClicks } from './flows';
import { watchFrames } from './frames';
import { isNarrow } from './layout';
import { type Stream, edgeOf, placeIn, streamsOf } from './streams';

/** Split between the streams so that in every one as many pass by as its clicks say. */
const MOST = 1500;
/** In a narrow area, which has less room for them, however high it is. */
const MOST_IF_NARROW = 700;
/** In pixels per second. */
const SPEED = 45;
/** In pixels. */
const TAIL = 12;
/** In milliseconds. */
const APPEARING = 800;
/** Colours change softly, like those of the words: this part of the change in every sixtieth of a second. */
const SOFT = 0.15;
/** How visible the streams are while no title is chosen. */
const REST = 0.48;

type Colour = [number, number, number];
const GREY: Colour = [114, 119, 125];
/** The colour of links, as in app.css. */
const BLUE: Colour = [51, 102, 204];

interface Props {
    ways: Way[];
    /** How visible the trails are. */
    trail: number;
    active: string | null;
    width: number;
    height: number;
    still: boolean;
}

/**
 * Streams of clicks between titles, like roads with two directions. They show how many people went
 * where in the whole month, not when. Drawn on a flat canvas, which is fast without a graphics card, unlike WebGL.
 */
export default function Particles({ ways, trail, active, width, height, still }: Props) {
    const canvas = useRef<HTMLCanvasElement>(null);
    // Read while drawing, so that pointing at a title does not start the streams again.
    const chosen = useRef(active);
    const redraw = useRef(() => {});
    useEffect(() => {
        chosen.current = active;
        redraw.current();
    }, [active]);

    useEffect(() => {
        const pen = canvas.current!.getContext('2d')!;
        const scale = Math.min(2, window.devicePixelRatio);
        canvas.current!.width = width * scale;
        canvas.current!.height = height * scale;
        pen.scale(scale, scale);
        const streams = streamsOf(ways, isNarrow(width) ? MOST_IF_NARROW : MOST);

        /** `step` is how much of a change of colour is made now. */
        const drawAll = (seconds: number, visible: number, shown: number, step: number) => {
            pen.clearRect(0, 0, width, height);
            for (const stream of streams) {
                const { from, to, isInTheWay } = stream.flow;
                const isNear = from === chosen.current || to === chosen.current;
                const strength = isNear ? 0.9 : isInTheWay ? 0 : chosen.current === null ? REST : 0.18;
                stream.blue += ((isNear ? 1 : 0) - stream.blue) * step;
                stream.strength += (strength - stream.strength) * step;
                draw(pen, stream, seconds, stream.strength * visible, shown, trail);
            }
        };
        if (still) {
            redraw.current = () => drawAll(0, 1, 1, 1);
            redraw.current();
            return () => {
                redraw.current = () => {};
            };
        }

        const tooSlow = watchFrames();
        let shown = 1;
        let begin = 0;
        let before = 0;
        let frame = requestAnimationFrame(function next(time) {
            begin ||= time;
            const after = time - begin;
            // By the time that passed, or colours would change twice as fast on a screen with 120 frames a second.
            const step = 1 - (1 - SOFT) ** (((time - before) * 60) / 1000);
            before = time;
            if (after > 0) {
                // Every stream loses the same part, so they can still be compared.
                shown = tooSlow(time) ? Math.max(0.2, shown / 2) : shown;
                drawAll(after / 1000, Math.min(1, after / APPEARING), shown, step);
            }
            frame = requestAnimationFrame(next);
        });
        return () => cancelAnimationFrame(frame);
    }, [ways, trail, width, height, still]);

    return <canvas ref={canvas} className="particles" aria-hidden="true" />;
}

function draw(
    pen: CanvasRenderingContext2D,
    stream: Stream,
    seconds: number,
    strength: number,
    shown: number,
    trail: number,
) {
    const { flow, length, particles, blue } = stream;
    const { points } = flow;
    const [start, end] = [points[0], points.at(-1)!];
    const colour = GREY.map((grey, i) => Math.round(grey + (BLUE[i] - grey) * blue)).join(' ');

    // The trail: always there, fading out just before the titles.
    // Round a corner it is measured across and down together, or the flat part would be lost in the fading.
    const half = (end.x - start.x + end.y - start.y) / 2;
    const until = flow.isBent ? { x: start.x + half, y: start.y + half } : end;
    const gradient = pen.createLinearGradient(start.x, start.y, until.x, until.y);
    const edge = edgeOf(stream) / length;
    for (const [part, opacity] of [
        [0, 0],
        [edge * 0.4, 0.03],
        [edge, 0.16],
        [1 - edge, 0.16],
        [1 - edge * 0.4, 0.03],
        [1, 0],
    ]) {
        gradient.addColorStop(part, `rgb(${colour} / ${Math.min(1, opacity * trail) * strength})`);
    }
    pen.globalAlpha = 1;
    pen.beginPath();
    if (flow.upright) {
        const half = Math.max(0.75, flow.width / 2);
        for (const { x, y } of points) {
            pen.lineTo(x, y - half);
        }
        for (const { x, y } of points.toReversed()) {
            pen.lineTo(x, y + half);
        }
        pen.fillStyle = gradient;
        pen.fill();
    } else {
        for (const { x, y } of points) {
            pen.lineTo(x, y);
        }
        pen.lineWidth = Math.max(1.5, flow.width);
        pen.strokeStyle = gradient;
        pen.stroke();
    }

    // Each direction has a part of the width as big as its part of the clicks.
    const border = (flow.there / allClicks(flow)) * 2 - 1;
    const heads = [];
    pen.beginPath();
    for (let i = 0; i < particles.length * shown; i++) {
        const { start, side, speed, depth } = particles[i];
        const gone = (start + (seconds * SPEED * speed) / length) % 1;
        const [t, behind] = side < border ? [gone, -1] : [1 - gone, 1];
        // Every particle appears at another distance from the title, or wide streams would begin with a hard line.
        const fade = Math.min(1, Math.max(0, (Math.min(t, 1 - t) / edge - depth * 0.7) * 2));
        const head = placeIn(stream, t, side);
        const tail = placeIn(stream, Math.min(1, Math.max(0, t + (behind * TAIL * fade) / length)), side);
        pen.moveTo(tail.x, tail.y);
        pen.lineTo(head.x, head.y);
        heads.push({ ...head, size: 1.8 * fade });
    }
    pen.lineWidth = 1;
    pen.strokeStyle = pen.fillStyle = `rgb(${colour})`;
    pen.globalAlpha = 0.4 * strength;
    pen.stroke();
    pen.globalAlpha = strength;
    for (const { x, y, size } of heads) {
        pen.fillRect(x - size / 2, y - size / 2, size, size);
    }
}
