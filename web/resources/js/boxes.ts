export interface Size {
    width: number;
    height: number;
}

export interface Box extends Size {
    x: number;
    y: number;
}

export interface Point {
    x: number;
    y: number;
}

export const middle = ({ x, y, width, height }: Box): Point => ({ x: x + width / 2, y: y + height / 2 });

export const areApart = (a: Box, b: Box, gap: number, gapAbove = gap) =>
    a.x >= b.x + b.width + gap ||
    b.x >= a.x + a.width + gap ||
    a.y >= b.y + b.height + gapAbove ||
    b.y >= a.y + a.height + gapAbove;

export const wider = ({ x, y, width, height }: Box, by: number, above = by): Box => ({
    x: x - by,
    y: y - above,
    width: width + 2 * by,
    height: height + 2 * above,
});

export function boundsOf(boxes: Box[]): Box {
    const x = Math.min(...boxes.map((box) => box.x));
    const y = Math.min(...boxes.map((box) => box.y));
    return {
        x,
        y,
        width: Math.max(...boxes.map((box) => box.x + box.width)) - x,
        height: Math.max(...boxes.map((box) => box.y + box.height)) - y,
    };
}

export const isInside = ({ x, y }: Point, box: Box) =>
    x > box.x && x < box.x + box.width && y > box.y && y < box.y + box.height;
