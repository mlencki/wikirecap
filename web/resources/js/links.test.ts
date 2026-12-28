import { expect, test } from 'vite-plus/test';
import type { Placed } from './layout';
import { linkOf, upFrom } from './links';
import type { ArticlePage, MonthPage, StoryPage, YearPage } from './page';

const common = { month: '2026-11', lang: 'en', languages: ['en'], months: [], years: [], background: [] };
const cat = { title: 'Cat', views: 1200, peak: 100, daily: [] };
const dog = { title: 'Dog and cat', views: 300, peak: 10, daily: [] };
const placed = (title: typeof cat): Placed => ({
    ...title,
    lead: 'Cat',
    group: null,
    size: 20,
    weight: 400,
    box: { x: 0, y: 0, width: 10, height: 10 },
    words: [],
});

const month: MonthPage = {
    component: 'Month',
    url: '/en/2026-11',
    props: { ...common, stories: [{ group: null, titles: [cat, dog], opens: 'story' }] },
};
const story: StoryPage = {
    component: 'Story',
    url: '',
    props: { ...common, titles: [cat, dog], clicks: [], opens: 'article' },
};
const article: ArticlePage = {
    component: 'Article',
    url: '',
    props: {
        ...common,
        lead: 'Cat',
        title: cat,
        story: ['Cat', 'Dog and cat'],
        sources: { search: 1, external: 0, internal: 0, unknown: 0 },
        incoming: [],
        outgoing: [],
    },
};
const { month: _, ...ofYear } = common;
const year: YearPage = {
    component: 'Year',
    url: '',
    props: {
        ...ofYear,
        year: '2026',
        covered: ['2026-10'],
        steps: [],
        stories: [
            { group: null, titles: [{ ...cat, steps: [], month: '2026-10', lead: 'Cat', opens: 'story' }] },
            { group: null, titles: [{ ...dog, steps: [], month: '2026-10', lead: 'Cat', opens: 'article' }] },
            {
                group: null,
                titles: [{ ...dog, title: 'Emu', steps: [], month: '2026-09', lead: 'Emu', opens: 'month' }],
            },
            {
                group: null,
                titles: [{ ...dog, title: 'Gnu', steps: [], month: '2016-09', lead: 'Hen', opens: 'story' }],
            },
        ],
    },
};

test('in a month every title leads to its story, and only the lead is visited with the keyboard', () => {
    expect(linkOf(month, placed(cat))).toMatchObject({ href: '/en/2026-11/Cat', isRepeated: false });
    expect(linkOf(month, placed(dog))).toMatchObject({ href: '/en/2026-11/Cat', isRepeated: true });
});

test('in a month a title of a story without a page opens Wikipedia', () => {
    const cafe = { title: 'Café', views: 80, peak: 60, daily: [] };
    const mostRead: MonthPage = {
        ...month,
        props: { ...common, stories: [{ group: null, titles: [cafe], opens: 'wikipedia' }] },
    };
    expect(linkOf(mostRead, { ...placed(cafe), lead: 'Café' })).toEqual({
        href: 'https://en.wikipedia.org/wiki/Caf%C3%A9',
        leaves: true,
        label: 'Café on Wikipedia, 80 views',
    });
    // A title of the view before, while the month is not laid out yet.
    expect(linkOf(mostRead, placed(cat))).toBeNull();
});

test('in a year a title leads to its article, story or month, where it was read most', () => {
    expect(linkOf(year, placed(cat))!.href).toBe('/en/2026-10/Cat');
    expect(linkOf(year, placed(dog))!.href).toBe('/en/2026-10/Cat/Dog_and_cat');
    expect(linkOf(year, placed({ ...dog, title: 'Emu' }))!.href).toBe('/en/2026-09');
    // In a story whose articles have no view of their own. Every title of a year is visited with the keyboard.
    expect(linkOf(year, placed({ ...dog, title: 'Gnu' }))).toEqual({
        href: '/en/2016-09/Hen',
        label: 'Gnu: 300 views, most in September 2016',
    });
    // A title of the view before, while the year is not laid out yet.
    expect(linkOf(year, placed({ ...dog, title: 'Fox' }))).toBeNull();
});

test('in a story a title leads to its article', () => {
    expect(linkOf(story, placed(dog))!.href).toBe('/en/2026-11/Cat/Dog_and_cat');
});

test('in a story whose articles have no view of their own a title opens Wikipedia', () => {
    const withoutArticles: StoryPage = { ...story, props: { ...story.props, opens: 'wikipedia' } };
    expect(linkOf(withoutArticles, placed(dog))).toEqual({
        href: 'https://en.wikipedia.org/wiki/Dog_and_cat',
        leaves: true,
        label: 'Dog and cat on Wikipedia, 300 views',
    });
});

test.each([
    // The same as in web/tests/text.rs: the server writes these addresses too.
    ['Cat/Dog (film)', 'Cat%2FDog_(film)'],
    ['Café & Co.?', 'Caf%C3%A9_%26_Co.%3F'],
    ["Cat's *!~", "Cat's_*!~"],
])('the address of %s is the one the server writes', (name, address) => {
    expect(linkOf(story, placed({ ...cat, title: name }))!.href).toBe(`/en/2026-11/Cat/${address}`);
});

test('in an article the titles of its story stay here, the others open Wikipedia', () => {
    expect(linkOf(article, placed(dog))!.href).toBe('/en/2026-11/Cat/Dog_and_cat');
    expect(linkOf(article, placed(cat))).toMatchObject({ href: 'https://en.wikipedia.org/wiki/Cat', leaves: true });
    expect(linkOf(article, placed({ ...dog, title: 'Emu' }))!.leaves).toBe(true);
});

test('the way up leads from an article to its story and from a story to its month', () => {
    expect(upFrom(article)).toBe('/en/2026-11/Cat');
    expect(upFrom(story)).toBe('/en/2026-11');
    expect(upFrom(month)).toBeNull();
    expect(upFrom(year)).toBeNull();
});
