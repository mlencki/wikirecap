import { expect, test } from 'vite-plus/test';
import { largest } from './largest';

test('the largest number that is right is found', () => {
    expect(largest(0, 1, (part) => part <= 0.9)).toBeCloseTo(0.9, 3);
    expect(largest(0, 1, (part) => part <= 0.9)).toBeLessThanOrEqual(0.9);
    expect(largest(0, 1, () => true)).toBe(1);
    expect(largest(0, 1, (part) => part === 0)).toBeCloseTo(0, 3);
});
