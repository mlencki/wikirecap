// Writes made-up months for the browser tests: node e2e/fixtures.ts <folder>
import { mkdirSync, writeFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';

const FIRST = [
    'Cat',
    'Café',
    'Dog',
    'Emu',
    'Fox',
    'Gnu',
    'Hen',
    'Ibis',
    'Jay',
    'Kea',
    'Łoś',
    'Żółw',
    'Świnia',
    'Owl',
    'Pig',
];
const SECOND = [
    '',
    '_(film)',
    '_and_dog',
    '_hunting_in_the_mountains',
    '_from_the_Northern_Islands_(series)',
    '/Mouse',
    'ology',
];
/** The same "random" numbers in every run, so a failure can be repeated. */
function numbers(seed: number) {
    let state = seed;
    return () => (state = (state * 16807) % 2147483647) / 2147483647;
}

function story(number: number, total: number, days: number, random: () => number) {
    const count = 4 + Math.floor(random() * 30);
    const members = Array.from({ length: count }, (_, i) => {
        const views = Math.round(total / (1 + i * (0.4 + random())));
        const steady = random() ** 0.5;
        const daily = Array.from({ length: days }, (_, day) =>
            Math.round((views * steady) / days + (day === 9 ? views * (1 - steady) : 0)),
        );
        const name = FIRST[(number + i * 7) % FIRST.length] + SECOND[Math.floor(random() * SECOND.length)];
        return {
            title: `${name}_${number * 100 + i}`,
            total: daily.reduce((sum, day) => sum + day, 0),
            daily,
            sources: {
                search: Math.round(views * 0.6),
                empty: Math.round(views * 0.08),
                internal: Math.round(views * 0.01),
                external: Math.round(views * 0.04),
                other: 0,
            },
            incoming: [] as { title: string; clicks: number }[],
            outgoing: [] as { title: string; clicks: number }[],
        };
    }).toSorted((a, b) => b.total - a.total);
    // Readers come from and go to other articles of the story, and to articles outside it.
    for (const [i, member] of members.entries()) {
        const others = members.filter((other) => other !== member).slice(0, 6);
        const outside = (side: string) =>
            Array.from({ length: 4 }, (_, n) => ({
                title: `${SECOND[(i + n) % SECOND.length] ? 'Owl' : 'Pig'}_${side}${SECOND[(i + n) % SECOND.length]}_${n}`,
                // The last is small: a short number has the least room for the sign beside it.
                clicks: n === 3 ? 332 : Math.ceil(member.total / (40 + n * 30)),
            }));
        member.incoming = [
            ...others.map(({ title }, n) => ({ title, clicks: Math.ceil(member.total / (25 + n * 9)) })),
            ...outside('in'),
        ].toSorted((a, b) => b.clicks - a.clicks);
        member.outgoing = [
            ...others.map(({ title }, n) => ({ title, clicks: Math.ceil(member.total / (30 + n * 7)) })),
            ...outside('out'),
        ].toSorted((a, b) => b.clicks - a.clicks);
    }
    const clicks = members.slice(1).flatMap((_, i) => [
        { from: 0, to: i + 1, clicks: Math.ceil(total / 20 / (i + 1)) },
        { from: i + 1, to: i, clicks: Math.ceil(total / 60 / (i + 1)) },
    ]);
    return { strength: 1000 - number, members, clicks };
}

/** A story of one title in a month without a clickstream: nothing is known of where its readers came from and went. */
function alone(number: number, total: number, days: number, random: () => number) {
    const daily = Array.from({ length: days }, () => Math.round((total / days) * (0.5 + random())));
    const name = FIRST[number % FIRST.length] + SECOND[Math.floor(random() * SECOND.length)];
    const member = {
        title: `${name}_${number}`,
        total: daily.reduce((sum, day) => sum + day, 0),
        daily,
        sources: { search: 0, empty: 0, internal: 0, external: 0, other: 0 },
        incoming: [],
        outgoing: [],
    };
    return { strength: 1000 - number, members: [member], clicks: [] };
}

/** The stories of such a month: the three most read titles in one, every other title alone. */
function withoutClicks(days: number, random: () => number) {
    const [first, second, third, ...others] = Array.from({ length: 50 }, (_, i) =>
        alone(i + 1, 2_000_000 / (i + 1) ** 0.6, days, random),
    ).toSorted((a, b) => b.members[0].total - a.members[0].total);
    return [{ ...first, members: [first, second, third].flatMap(({ members }) => members) }, ...others];
}

const folder = process.argv[2];
mkdirSync(folder, { recursive: true });
for (const [name, lang, month, seed, kind] of [
    ['en', 'en', '2026-11', 11, 'stories'],
    ['pl', 'pl', '2026-11', 23, 'stories'],
    ['en-october', 'en', '2026-10', 37, 'stories'],
    ['en-2025', 'en', '2025-12', 53, 'stories'],
    ['pl-october', 'pl', '2026-10', 71, 'most_read'],
] as const) {
    const [year, number] = month.split('-').map(Number);
    const days = new Date(Date.UTC(year, number, 0)).getUTCDate();
    const random = numbers(seed);
    const stories =
        kind === 'most_read'
            ? withoutClicks(days, random)
            : Array.from({ length: 30 }, (_, i) =>
                  story(i + (lang === 'pl' ? 40 : 1), 2_000_000 / (i + 1) ** 1.2, days, random),
              );
    const document = {
        version: 1,
        pipeline: 'test',
        month,
        lang,
        days,
        kind,
        stories,
        groups: kind === 'most_read' ? [] : [[1, 3]],
        review: null,
        problems: [],
    };
    writeFileSync(`${folder}/${name}.json`, JSON.stringify(document));

    // The same articles as the extract of the month has them, for the page of the year: with one read in no story,
    // and one read almost only by programs, which must not be shown.
    const evenly = (views: number) => Array.from({ length: days }, () => Math.round(views / days));
    const articles = [
        ...stories.flatMap(({ members }) => members),
        {
            title: 'Zoo_without_a_story',
            // Read most in October, which is not the newest month, so the year must lead there.
            daily: evenly(month === '2026-10' ? 900_000 : 600_000),
            sources: { search: 60, empty: 8, internal: 1, external: 4, other: 0 },
        },
        {
            title: 'Robot_9000',
            daily: evenly(9_000_000),
            sources: { search: 1, empty: 99, internal: 0, external: 0, other: 0 },
        },
    ];
    const lines = articles.map(({ title, daily, sources }) =>
        [
            title,
            daily.join(';'),
            daily.reduce((sum, day) => sum + day, 0),
            0.5,
            sources.search,
            sources.empty,
            sources.internal,
            sources.external,
            sources.other,
        ].join('\t'),
    );
    const header =
        'title\tdaily\ttotal\tdesktop_share\tfrom_search\tfrom_empty\tfrom_internal\tfrom_external\tfrom_other';
    mkdirSync(`${folder}/extracts/${month}`, { recursive: true });
    writeFileSync(`${folder}/extracts/${month}/${lang}-articles.tsv.gz`, gzipSync([header, ...lines, ''].join('\n')));
}
