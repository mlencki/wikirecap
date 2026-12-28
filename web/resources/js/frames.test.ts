import { expect, test } from 'vite-plus/test';
import { watchFrames } from './frames';

/** Says whether the computer was found too slow, when every frame takes as long as given. */
function isSlow(frames: number[]) {
    const tooSlow = watchFrames();
    let time = 0;
    return frames.some((length) => tooSlow((time += length)));
}
const many = (length: number, count = 600) => Array.from({ length: count }, () => length);

test('a computer that is always slow is found', () => {
    expect(isSlow(many(50))).toBe(true);
});

test('a few slow frames now and then mean nothing', () => {
    expect(isSlow(many(17))).toBe(false);
    expect(isSlow(many(17).map((length, i) => (i % 24 < 5 ? 300 : length)))).toBe(false);
});

test('more than a third of the frames must be slow', () => {
    const slowFrames = (count: number) => many(17).map((length, i) => (i % 24 < count ? 300 : length));
    expect(isSlow(slowFrames(8))).toBe(false);
    expect(isSlow(slowFrames(9))).toBe(true);
});
