import { expect, test } from 'vite-plus/test';
import type { Box } from './boxes';
import {
    type Flight,
    LEAVING,
    LIT,
    WAVE,
    durationOf,
    drawnNow,
    linesBack,
    placesNow,
    planFlights,
    reachOf,
    restOf,
    springOf,
    transitionOf,
} from './flights';
import type { Placed } from './layout';

const area = { width: 1200, height: 900 };
const DIAGONAL = 1500;

const title = (name: string, lead: string, x: number, y: number, size = 20): Placed => ({
    title: name,
    views: 1000,
    peak: 100,
    lead,
    group: null,
    size,
    weight: 400,
    box: { x: x - size, y: y - size / 2, width: size * 2, height: size },
    words: [{ text: name, x: x - size, y: y - size / 2 }],
});
const lead = title('Cat', 'Cat', 600, 450, 80);
const mate = title('Cat food', 'Cat', 600, 530);
const near = title('Dog', 'Dog', 800, 450, 40);
const far = title('Emu', 'Emu', 60, 60, 30);
const farMate = title('Emu egg', 'Emu', 200, 200);
const cloud = [near, far, farMate, lead, mate];

/** Every title rises from a line right behind its middle. */
const lineOf = ({ box }: Placed) => ({
    x: box.x + box.width / 2 - 10,
    y: box.y + box.height / 2 - 5,
    width: 20,
});
const at = ({ box }: Placed) => [box];

function plan(titles: Placed[], more: Partial<Parameters<typeof planFlights>[0]> = {}) {
    const entries = titles.map((one) => ({ key: one.title, title: one }));
    const { flights, end } = planFlights({
        titles: entries,
        before: new Map<string, Box[]>(),
        about: [],
        area,
        lineOf,
        still: false,
        ...more,
    });
    return { of: ({ title }: Placed) => flights.get(title)!, flights: [...flights.values()], end };
}

test('a flight lasts by the square root of its way, and a second for the diagonal of the screen', () => {
    const from = { x: 0, y: 0, width: 0, height: 0 };
    const to = (part: number) => ({ ...from, x: area.width * part, y: area.height * part });
    expect(durationOf(from, to(1), area)).toBeCloseTo(1);
    expect(durationOf(from, to(1 / 4), area)).toBeCloseTo(1 / 2);
    expect(durationOf(from, to(1 / 100), area)).toBeCloseTo(1 / 10);
    // A title that only grows moves as far as its corners.
    expect(durationOf(from, { x: 0, y: 0, width: DIAGONAL / 4, height: 0 }, area)).toBeCloseTo(1 / 2);
});

test('a title reaches as far as it can go in the time in which what leaves goes back', () => {
    const from = { x: 0, y: 0, width: 0, height: 0 };
    expect(durationOf(from, { ...from, x: reachOf(area) }, area)).toBeCloseTo(LEAVING);
});

test('the lead is lit alone, and the others only when it rises', () => {
    const { of } = plan(cloud);
    expect(of(lead).lit).toBe(0);
    expect(of(lead).start).toBe(LIT);
    for (const other of [mate, near, far, farMate]) {
        expect(of(other).lit).toBeGreaterThanOrEqual(of(lead).start);
        expect(of(other).start - of(other).lit).toBeCloseTo(LIT);
    }
});

test('stories follow by their distance from the lead, all of them within the time of the wave', () => {
    const { of, flights } = plan(cloud);
    expect(of(far).lit).toBeGreaterThan(of(near).lit);
    expect(Math.max(...flights.map(({ lit }) => lit))).toBeLessThanOrEqual(LIT + WAVE);
    // The whole time only for what is as far as anything can be.
    const [first, last] = [title('Cat', 'Cat', 0, 0, 40), title('Dog', 'Dog', area.width, area.height)];
    expect(plan([first, last]).of(last).lit).toBeCloseTo(LIT + WAVE);
});

test('the titles of a story rise together', () => {
    const { of } = plan(cloud);
    expect(of(farMate).start).toBe(of(far).start);
});

test('where all titles are of one story they follow each other', () => {
    const [second, third] = [title('Dog', 'Cat', 700, 450), title('Emu', 'Cat', 900, 450)];
    const { of } = plan([lead, second, third]);
    expect(of(second).lit).toBeGreaterThan(of(lead).start);
    expect(of(third).lit).toBeGreaterThan(of(second).lit);
});

test('the wave starts at what the page is about, or else at what the page before was about', () => {
    expect(plan(cloud, { about: ['Dog', 'Emu'] }).of(near).lit).toBe(0);
    // An address that names no title of the page.
    expect(plan(cloud, { about: ['', 'Emu'] }).of(far).lit).toBe(0);
    const back = plan(cloud, { about: ['', 'Emu'], before: new Map([['Emu', at(farMate)]]) });
    // Already on the screen, so nobody has to be shown where it is.
    expect(back.of(farMate).lit).toBe(LEAVING);
    expect(back.of(lead).lit).toBeGreaterThan(back.of(farMate).lit);
    // Farther from Emu than the lead is.
    expect(back.of(near).lit).toBeGreaterThan(back.of(lead).lit);
});

test('what leaves has gone before the new lead is lit, while a title on both pages is on its way', () => {
    const { of } = plan(cloud, {
        before: new Map([
            ['Gnu', at(far)],
            ['Dog', at(far)],
        ]),
    });
    expect(of(near)).toMatchObject({ lit: 0, start: 0, from: far.box, isFromRest: true });
    expect(of(lead).lit).toBe(LEAVING);
});

test('a title caught in the air may be as far as where it came from', () => {
    const { of } = plan([near], { before: new Map([['Dog', [far.box, near.box]]]) });
    expect(of(near).isFromRest).toBe(false);
    expect(of(near).duration).toBeCloseTo(durationOf(far.box, near.box, area));
});

test('the movement ends when the last flight is at rest and what leaves has come to rest', () => {
    const landing = ({ start, duration, isFromRest }: Flight) => start + (isFromRest ? duration : restOf(duration));
    for (const before of [new Map<string, Box[]>(), new Map([['Dog', at(far)]])]) {
        const { flights, end } = plan(cloud, { before });
        expect(end).toBe(Math.max(...flights.map(landing)));
    }
    const { end } = plan([near], {
        before: new Map([
            ['Dog', at(near)],
            ['Gnu', at(far)],
        ]),
    });
    expect(end).toBe(restOf(LEAVING));
    // A spring is seen to arrive before it is at rest.
    expect(restOf(0.5)).toBeGreaterThan(0.5);
});

test('with reduced motion nothing waits and nothing flies', () => {
    expect(plan(cloud, { still: true })).toMatchObject({ flights: [], end: 0 });
});

test('every title that is drawn during a change has a line to go back to, also a new one that was never lit', () => {
    const line = (x: number) => ({ x, y: 0, width: 15 });
    const flight = (x: number, isNew: boolean) => ({
        from: { ...line(x), height: 11 },
        line: isNew ? line(x) : null,
        lit: 0,
        start: 0,
        duration: 1,
        isFromRest: false,
    });
    const back = linesBack(
        new Map([['leaving', line(1)]]),
        [{ key: 'old', title: title('Cat', 'Cat', 2, 0) }],
        new Map([
            ['old', flight(8, false)],
            ['new', flight(3, true)],
        ]),
        ({ box }) => line(box.x + box.width / 2),
    );
    expect(back.get('leaving')).toMatchObject({ x: 1 });
    expect(back.get('old')).toMatchObject({ x: 2 });
    expect(back.get('new')).toMatchObject({ x: 3 });
});

test('titles that are in the air stay so when the page changes again before it was drawn', () => {
    const cat = title('Cat', 'Cat', 100, 0);
    const from = { x: 0, y: 0, width: 15, height: 11 };
    const entries = [{ key: 'cat', title: cat }];
    const flights = new Map([['cat', { from, line: null, lit: 0, start: 0, duration: 1, isFromRest: false }]]);
    const flying = placesNow(entries, { phase: 'flying', places: new Map(), flights });
    expect(flying.get('cat')).toEqual([from, cat.box]);
    expect(placesNow(entries, { phase: 'waiting', places: flying, flights: new Map() }).get('cat')).toEqual([
        from,
        cat.box,
    ]);
    expect(placesNow(entries, { phase: 'landed', places: flying, flights }).get('cat')).toEqual([cat.box]);
});

test('a title that rises has a line of the text, and one that is on the screen has none', () => {
    const { of } = plan([near, far], { before: new Map([['Dog', at(near)]]) });
    expect(of(far).line).toEqual(lineOf(far));
    expect(of(near).line).toBeNull();
});

const flight: Flight = {
    from: far.box,
    line: lineOf(far),
    lit: 0.5,
    start: 0.8,
    duration: 0.6,
    isFromRest: false,
};
const atPage = { isHere: false, isOnDay: false, moveTime: 0.5, still: false };

test('a new word is lit in the text when its flight says so, and leaves it when it is lit', () => {
    const { opacity, transform } = transitionOf(flight, atPage) as Record<string, object>;
    expect(opacity).toEqual({ delay: 0.5, duration: expect.closeTo(0.3) });
    expect(transform).toEqual({ ...springOf(0.6), delay: 0.8 });
});

test('a word on the screen sets off at once: slowly from rest, and with its speed when it is in the air', () => {
    const here = { ...atPage, isHere: true };
    expect(transitionOf({ ...flight, isFromRest: true }, here)).toEqual({
        transform: { duration: 0.6, ease: 'easeInOut' },
        opacity: { duration: LIT },
    });
    expect(transitionOf(flight, here)).toEqual({ transform: springOf(0.6), opacity: { duration: LIT } });
});

test('between days a word moves in the time of a step, also when a flight has not ended', () => {
    const step = { duration: 0.5, ease: 'easeInOut' };
    for (const one of [undefined, flight]) {
        const onDay = transitionOf(one, { ...atPage, isHere: true, isOnDay: true });
        expect(onDay).toEqual({ transform: step, opacity: { duration: 0.5 } });
    }
    // Back to the whole month, or a title that is pointed at.
    expect(transitionOf(undefined, atPage)).toEqual({ transform: step, opacity: { duration: LIT } });
});

test('with reduced motion a word is in its place at once, whatever it does', () => {
    for (const one of [undefined, flight]) {
        for (const isOnDay of [false, true]) {
            expect(transitionOf(one, { ...atPage, isOnDay, still: true })).toEqual({ duration: 0 });
        }
    }
});

test('while a change waits the titles of both pages are drawn, those on the screen as they were', () => {
    const entry = (key: string, one: Placed) => ({ key, title: one });
    const [catBefore, gnu] = [entry('Cat', mate), entry('Gnu', far)];
    const [dog, cat] = [entry('Dog', near), entry('Cat', lead)];
    expect(drawnNow('unplanned', [dog, cat], [gnu, catBefore])).toEqual([gnu, catBefore]);
    expect(drawnNow('waiting', [dog, cat], [gnu, catBefore])).toEqual([dog, catBefore, gnu]);
    expect(drawnNow('flying', [dog, cat], [gnu, catBefore])).toEqual([dog, cat]);
    expect(drawnNow('landed', [dog, cat], [gnu, catBefore])).toEqual([dog, cat]);
});
