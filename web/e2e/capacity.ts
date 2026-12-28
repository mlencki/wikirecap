/*
 * Measures the two numbers of the layout that only its own placement can tell, with real titles in the real fonts:
 * how much of a screen it can fill (CAPACITY in plan.ts) and how much of its room a story in a cloud fills (PACKING in
 * fill.ts). Run by `task web:capacity` on published months; the results are the values of these two constants.
 */
import { readFile } from 'node:fs/promises';
import { chromium } from '@playwright/test';
import ts from 'typescript';
import type { ShownPage } from '../resources/js/page.ts';
import type { Measured } from './capacityInPage.ts';

const SITE = process.env.SITE ?? 'http://localhost:8000';
const SCREENS = [
    { width: 360, height: 560 },
    { width: 844, height: 290 },
    { width: 800, height: 600 },
    { width: 1280, height: 720 },
    { width: 1900, height: 840 },
];
/** So many addresses of each kind, spread evenly over all languages and months. */
const SAMPLE = 200;

/** The width of the screen limits pages of so few titles or stories, not its area, which the capacity is about. */
const FEW = 3;

const textOf = async (address: string) => (await fetch(address)).text();
const middleOf = (numbers: number[]) => numbers.toSorted((a, b) => a - b)[Math.floor(numbers.length / 2)];

async function addresses(): Promise<string[]> {
    const maps = [...(await textOf(`${SITE}/sitemap.xml`)).matchAll(/<loc>.*?(\/sitemaps\/[^<]*)/g)];
    const all: string[] = [];
    for (const [, map] of maps) {
        const found = (await textOf(SITE + map)).matchAll(/<loc>https?:\/\/[^/<]*\/([^<]*)/g);
        all.push(...[...found].map(([, path]) => path.replaceAll('&#039;', "'")));
    }
    // A cloud is at /en/2026-11 or /en/2026, a story one level below it.
    return [2, 3].flatMap((parts) => {
        const kind = all.filter((path) => path.split('/').length === parts);
        const step = Math.max(1, kind.length / SAMPLE);
        return Array.from({ length: Math.min(SAMPLE, kind.length) }, (_, i) => kind[Math.floor((i + 0.5) * step)]);
    });
}

async function pageAt(path: string): Promise<ShownPage> {
    const html = await textOf(`${SITE}/${path}`);
    return JSON.parse(/<script data-page="app" type="application\/json">(.*?)<\/script>/s.exec(html)![1]) as ShownPage;
}

const pages: ShownPage[] = [];
for (const path of await addresses()) {
    pages.push(await pageAt(path));
}
const browser = await chromium.launch();
const tab = await browser.newPage();
// The layout as it is written, not as it is built, because the built one can only draw whole pages.
await tab.route('**/source/**', async (route) => {
    const source = await readFile(`${new URL(route.request().url()).pathname.slice('/source/'.length)}.ts`, 'utf8');
    const { outputText } = ts.transpileModule(source, {
        compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext },
    });
    await route.fulfill({ contentType: 'text/javascript', body: outputText });
});
// Any page of the site has the fonts.
await tab.goto(`${SITE}/about`);
const measured: Measured = await tab.evaluate(
    async ([address, pages, screens]) => {
        const { measureAll } = await import(address);
        return measureAll(pages, screens);
    },
    ['/source/e2e/capacityInPage', pages, SCREENS] as const,
);
await browser.close();

const row = (name: string, numbers: number[]) =>
    console.log(
        name.padEnd(46),
        String(numbers.length).padStart(5),
        [0.1, 0.5, 0.9]
            .map((part) => numbers.toSorted((a, b) => a - b)[Math.floor(numbers.length * part)].toFixed(2))
            .join('  '),
    );
console.log(`${''.padEnd(46)} pages   10%   50%   90%`);
for (const [name, capacities] of Object.entries(Object.groupBy(measured.capacities, ({ name }) => name))) {
    row(
        name,
        capacities!.map(({ capacity }) => capacity),
    );
}
const many = measured.capacities.filter(({ blocks }) => blocks > FEW).map(({ capacity }) => capacity);
row('all pages of more than three', many);
for (const [name, packings] of Object.entries(Object.groupBy(measured.packings, ({ name }) => name))) {
    row(
        `${name} packing of a story in a cloud`,
        packings!.map(({ packing }) => packing),
    );
}
const all = measured.packings.map(({ packing }) => packing);
row('packing of all these', all);
console.log(`CAPACITY ${middleOf(many).toFixed(2)}, PACKING ${middleOf(all).toFixed(2)}`);
