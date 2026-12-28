/** As fine as a tenth of a pixel in the size of a title or in its place, on any screen. */
const HALVINGS = 14;

/**
 * The highest number between the two that is right, or one just above which they are not. A higher one can be right
 * again; it is not looked for. The lowest is taken to be right.
 */
export function largest(lowest: number, highest: number, isRight: (number: number) => boolean): number {
    if (isRight(highest)) {
        return highest;
    }
    let [low, high] = [lowest, highest];
    for (let i = 0; i < HALVINGS; i++) {
        const middle = (low + high) / 2;
        if (isRight(middle)) {
            low = middle;
        } else {
            high = middle;
        }
    }
    return low;
}
