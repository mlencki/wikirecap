import type { Point } from './boxes';
import { type Way, allClicks } from './flows';

interface Particle {
    /** Where it is at the beginning, in parts of the whole way. */
    start: number;
    /** From -1 to 1: how far from the middle of the stream. */
    side: number;
    speed: number;
    /** From 0 to 1: how far from a title it appears. */
    depth: number;
}

export interface Stream {
    flow: Way;
    /** How far along the way every point is, in pixels. */
    distances: number[];
    length: number;
    particles: Particle[];
    /** From 0 for grey to 1 for blue. */
    blue: number;
    strength: number;
}

/** The streams with their particles, `most` in all. */
export function streamsOf(ways: Way[], most: number): Stream[] {
    const measured = ways.map(({ points }) => {
        const distances = [0];
        for (let i = 1; i < points.length; i++) {
            distances.push(distances[i - 1] + Math.hypot(points[i].x - points[i - 1].x, points[i].y - points[i - 1].y));
        }
        return distances;
    });
    const lengthOf = (i: number) => Math.max(1, measured[i].at(-1)!);
    // Bent streams have a scale of clicks for each half of the page, so only their widths can be compared.
    const strengthOf = (way: Way) => (way.isBent ? way.width : allClicks(way));
    const whole = ways.reduce((sum, way, i) => sum + strengthOf(way) * lengthOf(i), 0);
    return ways.map((flow, i) => ({
        flow,
        distances: measured[i],
        length: lengthOf(i),
        blue: 0,
        strength: 0,
        particles: Array.from(
            { length: Math.max(2, Math.round((most * strengthOf(flow) * lengthOf(i)) / whole)) },
            () => ({
                start: Math.random(),
                side: Math.random() * 2 - 1,
                speed: 0.8 + Math.random() * 0.4,
                depth: Math.random(),
            }),
        ),
    }));
}

/** How long a stream takes to appear, in pixels: the wider, the longer. A bent one is short and has to be seen turning. */
export const edgeOf = ({ flow, length }: Stream) =>
    Math.min(length * 0.45, 14 + flow.width * (flow.isBent ? 0.3 : 1.1));

/** The place after part `t` of the way, moved to the side by part `side` of half the width. */
export function placeIn({ flow, distances, length }: Stream, t: number, side: number): Point {
    const { points, width } = flow;
    const wanted = t * length;
    let i = 1;
    while (i < points.length - 1 && distances[i] < wanted) {
        i++;
    }
    const [a, b] = [points[i - 1], points[i]];
    const piece = Math.max(1e-6, distances[i] - distances[i - 1]);
    const part = Math.min(1, Math.max(0, (wanted - distances[i - 1]) / piece));
    if (flow.upright) {
        return { x: a.x + (b.x - a.x) * part, y: a.y + (b.y - a.y) * part + (side * width) / 2 };
    }
    const away = (side * width) / 2 / piece;
    return {
        x: a.x + (b.x - a.x) * part - (b.y - a.y) * away,
        y: a.y + (b.y - a.y) * part + (b.x - a.x) * away,
    };
}
