import { type Box, type Point, boundsOf, middle } from './boxes';

/**
 * How far to move the boxes so that they are as near to the target as possible, where near follows the shape of the
 * screen, their rooms are clear of what is taken, and one screen holds them together with all that stand already.
 * Where the edges of that screen are stays open until the last one stands: a first block fixed at the middle would
 * leave two halves, and no place for a second one higher than a half.
 */
export function nearestPlace(
    boxes: Box[],
    rooms: Box[],
    standing: Box[],
    taken: Box[],
    target: Point,
    width: number,
    height: number,
): Point | null {
    const own = boundsOf(boxes);
    if (own.width > width || own.height > height) {
        return null;
    }
    const wanted = { x: target.x - middle(own).x, y: target.y - middle(own).y };
    if (standing.length === 0) {
        return wanted;
    }
    const all = boundsOf(standing);
    const [left, right] = [all.x + all.width - width - own.x, all.x + width - own.width - own.x];
    const [top, bottom] = [all.y + all.height - height - own.y, all.y + height - own.height - own.y];
    const blocked = rooms
        .flatMap((room) =>
            taken.map((other): Blocked => ({
                left: other.x - room.x - room.width,
                right: other.x + other.width - room.x,
                top: other.y - room.y - room.height,
                bottom: other.y + other.height - room.y,
            })),
        )
        .filter((one) => one.left < right && one.right > left && one.top < bottom && one.bottom > top);
    const from = (place: Point | null) =>
        place ? Math.hypot((place.x - wanted.x) / width, (place.y - wanted.y) / height) : Infinity;
    /** The nearest free place in any of the columns, the nearest column first, or `best` when none is nearer. */
    function nearestIn(columns: number[], inTheWay: Blocked[], best: Point | null): Point | null {
        const [startDown, startUp] = [Math.max(top, wanted.y), Math.min(bottom, wanted.y)];
        const below = inTheWay.filter((one) => one.bottom > startDown).sort((a, b) => a.top - b.top);
        const above = inTheWay.filter((one) => one.top < startUp).sort((a, b) => b.bottom - a.bottom);
        let nearest = from(best);
        for (const x of columns) {
            const aside = from({ x, y: wanted.y });
            if (aside >= nearest) {
                break;
            }
            // The farther a column is to the side, the less far up and down a place in it can still be the nearest.
            const down = Math.sqrt(nearest ** 2 - aside ** 2) * height;
            const [first, last] = [Math.max(top, wanted.y - down), Math.min(bottom, wanted.y + down)];
            for (const y of [freeBelow(x, startDown, last, below), freeAbove(x, startUp, first, above)]) {
                const place = { x, y };
                if (y >= first && y <= last && from(place) < nearest) {
                    best = place;
                    nearest = from(place);
                }
            }
        }
        return best;
    }

    // The nearest place is straight above or below the target, or where the boxes touch something at their sides.
    const nearestColumn = Math.min(right, Math.max(left, wanted.x));
    const straight = nearestIn([nearestColumn], blocked, null);
    // Only what is not farther than that one can stand in the way of a nearer one.
    const reach = from(straight);
    const [across, down] = [reach * width, reach * height];
    const near = blocked.filter(
        (one) =>
            one.left < wanted.x + across &&
            one.right > wanted.x - across &&
            one.top < wanted.y + down &&
            one.bottom > wanted.y - down,
    );
    const touching = new Set([left, right, ...near.flatMap((one) => [one.left, one.right])]);
    const columns = [...touching]
        .filter((x) => x >= left && x <= right)
        .sort((a, b) => Math.abs(a - wanted.x) - Math.abs(b - wanted.x));
    return nearestIn(columns, near, straight);
}

/** Moved to between these, a room would lie over what is taken. Moved to exactly one of them, it touches that. */
interface Blocked {
    left: number;
    right: number;
    top: number;
    bottom: number;
}

/** The first free place from `y` down to `last`, or one after that. What blocks it is in the order of its upper edges. */
function freeBelow(x: number, y: number, last: number, blocked: Blocked[]): number {
    for (const { left, right, top, bottom } of blocked) {
        if (top >= y || y > last) {
            break;
        }
        if (bottom > y && left < x && x < right) {
            y = bottom;
        }
    }
    return y;
}

/** The same up to `first`, where what blocks it is in the order of its lower edges, the lowest first. */
function freeAbove(x: number, y: number, first: number, blocked: Blocked[]): number {
    for (const { left, right, top, bottom } of blocked) {
        if (bottom <= y || y < first) {
            break;
        }
        if (top < y && left < x && x < right) {
            y = top;
        }
    }
    return y;
}
