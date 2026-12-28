import { describe, expect, test } from 'vite-plus/test';
import { type Box, areApart, boundsOf } from './boxes';
import { cloudTask, fillMonth, fillStory } from './fill';
import type { Title } from './generated/Title';
import { type Placed, READ_AT_ONCE, SMALLEST } from './layout';

/** Of a font size of 1, about as in the font of the site. */
const WORD_SPACE = 0.25;
const measure = (text: string) => text.length * 0.5 - (text.split(' ').length - 1) * (0.5 - WORD_SPACE);
const NAMES = [
    'Cat',
    'Café',
    'Dog and cat (film)',
    'List of very long names of cats and dogs',
    'Emu',
    'Fox hunting',
    'Gnu',
    'Hen',
];

function story(number: number, views: number): Title[] {
    return NAMES.map((name, i) => ({
        title: `${name} ${number}`,
        views: views / (i + 1),
        peak: views / 10,
        daily: [],
    }));
}
const month = Array.from({ length: 30 }, (_, i) => ({
    group: [1, 4].includes(i) ? 7 : null,
    titles: story(i, 900_000 / (i + 1)),
}));

const SCREENS = { phone: [360, 560], sideways: [800, 290], tablet: [740, 900], laptop: [1400, 780], wide: [2500, 960] };

function check(titles: Placed[], width: number, height: number) {
    for (const { box, size } of titles) {
        expect(size).toBeGreaterThanOrEqual(SMALLEST);
        expect(Math.min(box.x, box.y)).toBeGreaterThanOrEqual(-0.01);
        expect(box.x + box.width).toBeLessThanOrEqual(width + 0.01);
        expect(box.y + box.height).toBeLessThanOrEqual(height + 0.01);
    }
    for (const [i, { box: a }] of titles.entries()) {
        for (const { box: b } of titles.slice(i + 1)) {
            const apart =
                a.x + a.width <= b.x + 0.01 ||
                b.x + b.width <= a.x + 0.01 ||
                a.y + a.height <= b.y + 0.01 ||
                b.y + b.height <= a.y + 0.01;
            expect(apart).toBe(true);
        }
    }
}

const filled = (titles: Placed[], width: number, height: number) =>
    titles.reduce((sum, { box }) => sum + box.width * box.height, 0) / (width * height);

describe.each(Object.entries(SCREENS))('%s', (_, [width, height]) => {
    test('the month fills the screen without overlaps', () => {
        const titles = fillMonth(month, width, height, measure);
        check(titles, width, height);
        expect(filled(titles, width, height)).toBeGreaterThan(0.3);
    });

    test('a more read title is never smaller', () => {
        const titles = fillMonth(month, width, height, measure).toSorted((a, b) => b.views! - a.views!);
        const sizes = titles.map((title) => title.size);
        expect(sizes).toEqual(sizes.toSorted((a, b) => b - a));
    });

    test('a story fits on the screen without overlaps', () => {
        const titles = fillStory(story(1, 500_000), [], width, height, measure);
        check(titles, width, height);
        expect(titles.length).toBeGreaterThan(2);
    });
});

const leads = (titles: Placed[]) => titles.filter(({ title, lead }) => title === lead);

describe('the gaps of a cloud are word spaces of the titles they separate', () => {
    const singles = month.map(({ group, titles }) => ({ group, titles: titles.slice(0, 1) }));
    /** Whether so many word spaces of both titles are between any two that `areCompared`. */
    const keep = (
        titles: Placed[],
        areCompared: (one: Placed, other: Placed) => boolean,
        beside: number,
        above = beside,
    ) =>
        titles.every((one, i) =>
            titles.slice(i + 1).every((other) => {
                const both = WORD_SPACE * (one.size + other.size);
                return (
                    !areCompared(one, other) || areApart(one.box, other.box, both * beside - 0.01, both * above - 0.01)
                );
            }),
        );
    const areOfOne = (one: Placed, other: Placed) => one.lead === other.lead;
    const areForeign = (one: Placed, other: Placed) => one.lead !== other.lead;

    test.each(Object.values(SCREENS))(
        'single titles keep one around them, stories two, at %i × %i',
        (width, height) => {
            expect(keep(fillMonth(singles, width, height, measure), areForeign, 1)).toBe(true);
            expect(keep(fillMonth(month, width, height, measure), areForeign, 2)).toBe(true);
        },
    );

    test('titles of one story are farther apart side by side than one above another', () => {
        const [width, height] = SCREENS.laptop;
        const titles = fillMonth(month, width, height, measure);
        expect(keep(titles, areOfOne, 1, 0.5)).toBe(true);
        expect(keep(titles, areOfOne, 1)).toBe(false);
    });
});

test('a story in a cloud is planned in the proportions of the screen, whatever they are', () => {
    // Of short names, so that no title alone is wider than that.
    const alike = Array.from({ length: 8 }, (_, i) => ({ title: `Cat ${i}`, views: 9000, peak: 10, daily: [] }));
    for (const width of [400, 600, 700, 800, 1000, 1600, 2000, 2400]) {
        const { page } = cloudTask([{ group: null, titles: alike }], width, 800, measure);
        const box = page.blocks[0].sizeAt({ scale: 20 / Math.sqrt(9000), contrast: 1 });
        expect(box.width / box.height).toBeCloseTo(width / 800);
    }
});

test('a small screen shows fewer titles', () => {
    const count = ([width, height]: number[]) => fillMonth(month, width, height, measure).length;
    expect(count(SCREENS.phone)).toBeLessThan(count(SCREENS.wide));
});

test('of two related stories fewer than half as many others are nearer than without a group', () => {
    const between = (a: Box, b: Box) =>
        Math.hypot(
            Math.max(0, a.x - b.x - b.width, b.x - a.x - a.width),
            Math.max(0, a.y - b.y - b.height, b.y - a.y - a.height),
        );
    /** How many stories are nearer to the first of the two than the second, on ten screens together. */
    const nearer = (stories: typeof month) =>
        Array.from({ length: 10 }, (_, i) => {
            const byStory = Map.groupBy(fillMonth(stories, 1000 + i * 100, 780, measure), ({ lead }) => lead);
            const boxes = new Map([...byStory].map(([lead, titles]) => [lead, boundsOf(titles.map(({ box }) => box))]));
            const [first, second] = month.filter(({ group }) => group === 7).map(({ titles }) => titles[0].title);
            const box = boxes.get(first)!;
            expect(boxes.size).toBeGreaterThan(10);
            boxes.delete(first);
            const way = between(box, boxes.get(second)!);
            return [...boxes.values()].filter((other) => between(box, other) < way).length;
        }).reduce((sum, count) => sum + count, 0);
    // Half, because placing the second right after the first, without aiming at it, already takes a third away.
    expect(nearer(month)).toBeLessThan(nearer(month.map((story) => ({ ...story, group: null }))) / 2);
    // Twenty whole layouts: about four seconds on a computer that does nothing else.
}, 20_000);

test('nothing is shown on a screen without a height or a width, or too narrow for any word', () => {
    for (const [width, height] of [
        [800, 0],
        [0, 800],
        [5, 800],
    ]) {
        expect(fillMonth(month, width, height, measure)).toEqual([]);
        expect(fillStory(story(1, 500_000), [], width, height, measure)).toEqual([]);
    }
});

describe('a title of one word that is wider than a phone at the smallest size', () => {
    // Not 360 px: exactly 36 letters of 10 px would fit, and rounding would decide.
    const [width, height] = [365, 560];
    const long = { ...story(1, 500_000)[0], title: 'Cat'.repeat(25) };
    const others = story(2, 400_000);
    const isWhole = ({ words }: Placed) => words.map(({ text }) => text).join('') === long.title;

    test.each([0, 1, 5])('is shown in pieces, with others after it, at place %i of a month and of a story', (place) => {
        expect(measure(long.title) * SMALLEST).toBeGreaterThan(width);
        const titles = others.toSpliced(place, 0, { ...long, views: others[place].views });
        const stories = titles.map((title) => ({ group: null, titles: [title] }));
        for (const shown of [
            fillMonth(stories, width, height, measure),
            fillStory(titles, [], width, height, measure),
        ]) {
            check(shown, width, height);
            expect(shown.length).toBeGreaterThan(place + 1);
            expect(shown.filter(isWhole)).toHaveLength(1);
        }
    });
});

test('a month of few stories shows them all', () => {
    const [width, height] = SCREENS.wide;
    const few = month.slice(0, 7).map((story, i) => ({ ...story, titles: [{ ...story.titles[0], views: 9000 - i }] }));
    expect(fillMonth(few, width, height, measure)).toHaveLength(7);
});

describe('a month of single titles', () => {
    const singles = Array.from({ length: 50 }, (_, i) => ({
        group: null,
        titles: [
            {
                title: `${NAMES[i % NAMES.length]} ${i}`,
                views: 900_000 / (i + 1) ** 0.6,
                peak: 90_000 / (i + 1) ** 0.6,
                daily: [],
            },
        ],
    }));

    test('shows more than a month of stories on a laptop, none of them small', () => {
        const [width, height] = SCREENS.laptop;
        const titles = fillMonth(singles, width, height, measure);
        check(titles, width, height);
        expect(titles.length).toBeGreaterThan(15);
        expect(Math.min(...titles.map(({ size }) => size))).toBeGreaterThanOrEqual(READ_AT_ONCE);
    });

    test('shows fewer on a small phone, and not smaller ones', () => {
        const titles = fillMonth(singles, 360, 640, measure);
        check(titles, 360, 640);
        const [width, height] = SCREENS.laptop;
        expect(titles.length).toBeLessThan(fillMonth(singles, width, height, measure).length);
    });
});

describe('a month whose first title has far more views than the others', () => {
    const single = (title: string, views: number) => ({
        group: null,
        titles: [{ title, views, peak: views / 10, daily: [] }],
    });
    const others = Array.from({ length: 49 }, (_, i) => single(`${NAMES[i % NAMES.length]} ${i}`, 10_000));
    const byViews = (titles: Placed[]) => titles.toSorted((a, b) => b.views! - a.views!).map(({ size }) => size);

    const { phone, ...roomy } = SCREENS;
    test.each(Object.values(roomy))('still shows several titles at %i × %i', (width, height) => {
        const titles = fillMonth([single('Dog and cat (film)', 500_000), ...others], width, height, measure);
        check(titles, width, height);
        expect(titles.length).toBeGreaterThanOrEqual(3);
        const [first, ...rest] = byViews(titles);
        expect(first).toBeGreaterThan(Math.max(...rest));
    });

    test('stands alone where it fills the screen at its true size', () => {
        const [width, height] = phone;
        const titles = fillMonth([single('Dog and cat (film)', 500_000), ...others], width, height, measure);
        check(titles, width, height);
        expect(titles).toHaveLength(1);
        expect(filled(titles, width, height)).toBeGreaterThan(0.55);
    });

    test('leaves room for the others on a wide screen', () => {
        const [width, height] = [1900, 840];
        const second = NAMES.map((name, i) => ({
            title: `${name} of cats`,
            views: 700_000 / (i + 1),
            peak: 100,
            daily: [],
        }));
        const singles = Array.from({ length: 40 }, (_, i) => single(`${NAMES[i % NAMES.length]} ${i}`, 150_000 - i));
        const stories = [single('Cats and dogs', 3_000_000), { group: null, titles: second }, ...singles];
        const titles = fillMonth(stories, width, height, measure);
        check(titles, width, height);
        expect(leads(titles).length).toBeGreaterThanOrEqual(10);
        expect(filled(titles, width, height)).toBeGreaterThan(0.25);
    });

    test('leaves room for others on a phone where it is long', () => {
        const [width, height] = SCREENS.phone;
        const long = Array.from({ length: 10 }, (_, i) =>
            single(`${Array(6).fill('List of cats and dogs').join(' ')} ${i}`, i === 0 ? 500_000 : 10_000),
        );
        const titles = fillMonth(long, width, height, measure);
        check(titles, width, height);
        expect(titles.length).toBeGreaterThanOrEqual(3);
    });

    test('has room for a big story that was read less than a single wide title', () => {
        const [width, height] = SCREENS.phone;
        const big = { group: null, titles: story(1, 280_000) };
        const titles = fillMonth([single('Dog and cat (film)', 350_000), big, ...others], width, height, measure);
        check(titles, width, height);
        expect(leads(titles).length).toBeGreaterThanOrEqual(2);
    });

    test('shows several titles of its only story, the more read ones bigger', () => {
        const [width, height] = SCREENS.phone;
        const titles = NAMES.map((title, i) => ({
            title,
            views: i === 0 ? 5_000_000 : 1000 - i,
            peak: 100,
            daily: [],
        }));
        const shown = fillMonth([{ group: null, titles }], width, height, measure);
        check(shown, width, height);
        expect(shown.length).toBeGreaterThanOrEqual(3);
        expect(byViews(shown)).toEqual(byViews(shown).toSorted((a, b) => b - a));
    });

    test('shows all three when there are no more', () => {
        const [width, height] = SCREENS.phone;
        const three = [single('Cat', 500_000), single('Café', 10_000), single('Emu', 9000)];
        expect(fillMonth(three, width, height, measure)).toHaveLength(3);
    });
});

test('all titles of a page differ in size by the same rule, which the days follow', () => {
    const [width, height] = SCREENS.phone;
    for (const titles of [
        fillMonth(month, width, height, measure),
        fillStory(story(1, 9000), [], width, height, measure),
    ]) {
        const scales = titles
            .filter(({ size }) => size > SMALLEST)
            .map(({ size, views, contrast }) => size / Math.sqrt(views!) ** contrast!);
        expect(Math.max(...scales) / Math.min(...scales)).toBeCloseTo(1);
    }
});

test('a month of stories of several titles shows at most fifteen of them', () => {
    const [width, height] = SCREENS.wide;
    // Read almost alike and with short names, so there is room for more.
    const alike = month.map((_, i) => ({
        group: null,
        titles: ['Cat', 'Dog', 'Emu', 'Fox'].map((name, n) => ({
            title: `${name} ${i}`,
            views: n === 0 ? 9000 - i : 900,
            peak: 100,
            daily: [],
        })),
    }));
    expect(leads(fillMonth(alike, width, height, measure))).toHaveLength(15);
});

describe('the page of a story', () => {
    const [width, height] = [1900, 840];
    const names = Array.from({ length: 16 }, (_, i) => `The film of cats ${i}`);
    const read = (views: number[]) => views.map((views, i) => ({ title: names[i], views, peak: 10, daily: [] }));

    test('shows all titles when they were read almost alike', () => {
        const titles = fillStory(read([1630, 1550, 1280, 1000, 990, 870]), [], width, height, measure);
        check(titles, width, height);
        expect(titles).toHaveLength(6);
    });

    test('shows all titles when their views fall steeply, the first one much the biggest', () => {
        const titles = fillStory(read(names.map((_, i) => 900_000 / (i + 1) ** 2)), [], width, height, measure);
        check(titles, width, height);
        expect(titles).toHaveLength(16);
        expect(titles[0].size).toBeGreaterThan(titles[1].size * 1.5);
    });

    test('leaves out the titles that would be too small on a phone', () => {
        const steep = read(names.map((_, i) => 900_000 / (i + 1) ** 2)).map(({ title, ...rest }) => ({
            ...rest,
            title: `${title} and many dogs in towns`,
        }));
        const titles = fillStory(steep, [], 360, 560, measure);
        check(titles, 360, 560);
        expect(titles.length).toBeGreaterThanOrEqual(3);
        expect(titles.length).toBeLessThan(16);
        // As big as their views ask for, not only made bigger so that they can be read.
        const [lead] = titles;
        for (const { size, views, contrast } of titles.slice(3)) {
            expect(size / lead.size).toBeCloseTo(Math.sqrt(views! / lead.views!) ** contrast!);
        }
    });

    test('leaves room for streams only where there are clicks', () => {
        const titles = read(names.map((_, i) => 900_000 / (i + 1)));
        const clicks = names.slice(1).map((to) => ({ from: names[0], to, clicks: 12_000 }));
        const [without, withStreams] = [[], clicks].map((some) => fillStory(titles, some, width, height, measure));
        check(withStreams, width, height);
        const areAll = (placed: Placed[], room: number, spaces: number) =>
            placed.every(({ box, size }, i) =>
                placed.slice(i + 1).every((other) => {
                    const gap = room + spaces * WORD_SPACE * (size + other.size);
                    return areApart(box, other.box, gap - 0.01);
                }),
            );
        // The widest stream, an eighteenth of the height, and two word spaces of both titles beside it.
        expect(areAll(withStreams, height / 18, 2)).toBe(true);
        expect(areAll(without, height / 18, 2)).toBe(false);
        expect(areAll(without, 0, 1)).toBe(true);
        expect(without[0].size).toBeGreaterThan(withStreams[0].size);
    });
});

test('nothing to show', () => {
    expect(fillMonth([], 800, 600, measure)).toEqual([]);
});
