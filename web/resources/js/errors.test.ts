import { expect, test } from 'vite-plus/test';
import { explain } from './errors';

test('every status the site can answer with is explained in plain words', () => {
    for (const status of [400, 404, 405, 408, 413, 429, 500, 502, 503, 504]) {
        const { title, text } = explain(status);
        expect(title.length, `${status}`).toBeGreaterThan(5);
        expect(text.length, `${status}`).toBeGreaterThan(20);
    }
    expect(explain(404).title).toBe('This page is not here');
});

test('an unknown status gets the words of its kind', () => {
    expect(explain(400).title).toBe('This request cannot be answered');
    expect(explain(500).title).toBe('The page could not be made');
    expect(explain(418)).toEqual(explain(400));
    expect(explain(599)).toEqual(explain(500));
});

test('failures of the server, a slow request and too many requests are worth trying again', () => {
    const again = [400, 404, 405, 408, 413, 418, 429, 500, 502, 503, 504].filter((status) => explain(status).again);
    expect(again).toEqual([408, 429, 500, 502, 503, 504]);
});
