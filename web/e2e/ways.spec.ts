import { type Page } from '@playwright/test';
import {
    MONTH,
    MOST_READ_MONTH,
    SCREENS,
    expect,
    openArticle,
    openMonth,
    openStory,
    secondTitle,
    settled,
    test,
    titleBoxes,
} from './page';

// Readers mostly have motion on, so these paths are walked with the words flying.
test.describe('with motion', () => {
    test.use({ reducedMotion: 'no-preference' });

    /** Where the titles stand, without their floating. */
    async function places(page: Page) {
        const style = await page.addStyleTag({ content: '.word { translate: none !important }' });
        // WebKit keeps the moving value of an animation for a moment after a rule has overridden it.
        await page.waitForFunction(() =>
            [...document.querySelectorAll('.word')].every((word) => getComputedStyle(word).translate === 'none'),
        );
        const boxes = await titleBoxes(page);
        // The words float again, or the next change would not begin as readers see it.
        await style.evaluate((element) => (element as Element).remove());
        return boxes.map(({ title, left, top }) => [title, Math.round(left), Math.round(top)].join(' ')).toSorted();
    }

    test('Back from a story puts the titles of the month where they were', { tag: '@basic' }, async ({ page }) => {
        await openMonth(page);
        const before = await places(page);
        await openStory(page);
        expect((await titleBoxes(page)).length).toBeLessThan(before.length);
        await page.goBack();
        await expect(page.locator('a.story').first()).toBeAttached();
        await settled(page);
        expect(await places(page)).toEqual(before);
    });

    test('Back in the middle of a flight does the same', { tag: '@basic' }, async ({ page }) => {
        await openMonth(page);
        const before = await places(page);
        await page.locator('a.story').first().click();
        await expect(page.getByRole('link', { name: 'All stories' })).toBeVisible();
        await expect(page.locator('main')).toHaveAttribute('data-moving', 'true');
        await page.goBack();
        await expect(page.locator('a.story').first()).toBeAttached();
        await settled(page);
        expect(await places(page)).toEqual(before);
    });

    test('another language is chosen from the list, which then closes', { tag: '@basic' }, async ({ page }) => {
        await openMonth(page);
        await page.getByRole('button', { name: 'English' }).click();
        await page.getByRole('link', { name: 'Polski' }).click();
        await expect(page).toHaveURL('/pl/2026-11');
        await expect(page.locator('main ul')).toHaveAttribute('lang', 'pl');
        await settled(page);
        // The language that is already shown.
        await page.getByRole('button', { name: 'Polski' }).click();
        await page.getByRole('link', { name: 'Polski' }).click();
        await expect(page.locator('#languages')).toBeHidden();
    });
});

test('without motion another language takes the place of the first', { tag: '@basic' }, async ({ page }) => {
    await openMonth(page);
    await page.getByRole('button', { name: 'English' }).click();
    await page.getByRole('link', { name: 'Polski' }).click();
    await expect(page.locator('main ul')).toHaveAttribute('lang', 'pl');
    await settled(page);
});

test('the keyboard opens a story and leaves it', { tag: '@basic' }, async ({ page, browserName }) => {
    test.skip(browserName === 'webkit', 'Safari moves over links with Option+Tab');
    await openMonth(page);
    await page.locator('.languages button').focus();
    await page.keyboard.press('Tab');
    await expect(page.locator('a.story').first()).toBeFocused();
    await page.keyboard.press('Enter');
    // The address changes a moment before the page does, and until then Escape has nowhere to lead.
    await expect(page.getByRole('link', { name: 'All stories' })).toBeVisible();
    await settled(page);
    await page.keyboard.press('Escape');
    await expect(page).toHaveURL(MONTH);
});

test('Escape leaves a story also while the next page is slow to come', async ({ page }) => {
    await openMonth(page);
    await openStory(page);
    const article = (await secondTitle(page).getAttribute('href'))!;
    // Never answered, so the bar that shows the progress stays.
    await page.route(`**${article}`, () => {});
    // By keyboard, because a pointer would ask for the page before the click.
    await secondTitle(page).press('Enter');
    await expect(page.locator('html')).toHaveClass(/nprogress-busy/);
    await page.keyboard.press('Escape');
    await expect(page).toHaveURL(MONTH);
    await expect(page.locator('a.story').first()).toBeAttached();
});

test('views of a title show by keyboard and by mouse', { tag: '@basic' }, async ({ page, browserName }) => {
    await openMonth(page);
    await openStory(page);
    const note = page.locator('footer p').first();
    // The pointer still lies where the story was clicked, but nobody has moved it to a title.
    await expect(note).toBeEmpty();
    const title = secondTitle(page);
    const views = (await title.getAttribute('aria-label'))!;
    await title.hover();
    await expect(note).toHaveText(views);
    await page.mouse.move(2, 2);
    await expect(note).toBeEmpty();
    if (browserName !== 'webkit') {
        await title.focus();
        await expect(note).toHaveText(views);
    }
});

test('Back and Forward lead through an article, its story and the month', { tag: '@basic' }, async ({ page }) => {
    await openMonth(page);
    await openStory(page);
    const story = page.url();
    await openArticle(page);
    const article = page.url();
    await page.goBack();
    await expect(page).toHaveURL(story);
    await expect(page.getByRole('link', { name: 'All stories' })).toBeVisible();
    await page.goBack();
    await expect(page).toHaveURL(MONTH);
    await expect(page.locator('a.story').first()).toBeAttached();
    await page.goForward();
    await expect(page).toHaveURL(story);
    await page.goForward();
    await expect(page).toHaveURL(article);
    await expect(page.getByRole('link', { name: 'Back to the story' })).toBeVisible();
});

test('an article shows where its readers came from and went', { tag: '@basic' }, async ({ page }) => {
    await openMonth(page);
    await openStory(page);
    const story = page.url();
    const chosen = (await secondTitle(page).getAttribute('aria-label'))!.split(':')[0];
    await openArticle(page);
    const ways = await page
        .getByRole('list', { name: 'Where readers came from and went' })
        .getByRole('listitem')
        .allTextContents();
    expect(ways.filter((way) => way.includes(` to ${chosen}:`)).length).toBeGreaterThan(3);
    expect(ways.filter((way) => way.startsWith(`From ${chosen} to`)).length).toBeGreaterThan(3);
    // An article of the story opens here, any other on Wikipedia.
    await expect(page.getByRole('link', { name: `${chosen} on Wikipedia` })).toHaveAttribute('target', '_blank');
    const outside = page.getByRole('link', { name: /^(Owl|Pig) out.* on Wikipedia$/ }).first();
    await expect(outside).toHaveAttribute('href', /^https:\/\/en\.wikipedia\.org\/wiki\/(Owl|Pig)_out/);
    await expect(outside).toHaveAttribute('target', '_blank');
    await page.keyboard.press('Escape');
    await expect(page).toHaveURL(story);
});

test(
    'in a month of the most read articles a title alone opens Wikipedia in a new tab',
    { tag: '@basic' },
    async ({ page }) => {
        await page.goto(MOST_READ_MONTH);
        await settled(page);
        const title = page.locator('main a.title[target=_blank]').first();
        const opened = page.waitForEvent('popup');
        await title.click();
        const wikipedia = await opened;
        // The request is refused, as every one to Wikipedia, so the tab itself stays empty.
        await expect(title).toHaveAttribute('href', /^https:\/\/pl\.wikipedia\.org\/wiki\/./);
        await wikipedia.close();
        await expect(page).toHaveURL(MOST_READ_MONTH);
    },
);

test(
    'in a month of the most read articles a story opens its titles, which lead to Wikipedia',
    { tag: '@basic' },
    async ({ page }) => {
        await page.goto(MOST_READ_MONTH);
        await settled(page);
        await openStory(page);
        await expect(page.locator('main a.title[target=_blank]')).toHaveCount(3);
        await page.keyboard.press('Escape');
        await expect(page).toHaveURL(MOST_READ_MONTH);
    },
);

test.describe('on a phone', () => {
    test.use({ viewport: SCREENS.phone, hasTouch: true, isMobile: true });

    test('a tap opens a story and then an article', async ({ page }) => {
        await openMonth(page);
        await page.locator('a.story').first().tap();
        await expect(page.getByRole('link', { name: 'All stories' })).toBeVisible();
        await settled(page);
        await secondTitle(page).tap();
        await expect(page.getByRole('link', { name: 'Back to the story' })).toBeVisible();
    });
});

test('a story opened by its address is drawn and leads to its month', { tag: '@basic' }, async ({ page, request }) => {
    // As a reader who comes from a search engine: the address is the first story the month lists.
    const story = linkIn(await (await request.get(MONTH)).text(), `${MONTH}/`);
    await page.goto(story);
    await settled(page);
    expect(await page.locator('main a.title').count()).toBeGreaterThan(1);
    await page.getByRole('link', { name: 'All stories' }).click();
    await expect(page).toHaveURL(MONTH);
    await expect(page.locator('a.story').first()).toBeAttached();
});

test(
    'an article opened by its address is drawn and leads to its story',
    { tag: '@basic' },
    async ({ page, request }) => {
        const story = linkIn(await (await request.get(MONTH)).text(), `${MONTH}/`);
        const article = linkIn(await (await request.get(story)).text(), `${story}/`);
        await page.goto(article);
        await settled(page);
        await expect(page.locator('main a[target=_blank]').first()).toBeAttached();
        await page.getByRole('link', { name: 'Back to the story' }).click();
        await expect(page).toHaveURL(story);
    },
);

/** The first link of a page, as the server sends it, whose address starts with `start`. */
function linkIn(html: string, start: string) {
    const addresses = [...html.matchAll(/href="([^"]+)"/g)].map(([, address]) => address);
    const address = addresses.find((one) => one.startsWith(start));
    expect(address, `a link to ${start}…`).toBeDefined();
    return address!;
}
