import { MONTH, expect, openMonth, test } from './page';

test('the about page is reached from a month and leads back', { tag: '@basic' }, async ({ page }) => {
    await openMonth(page);
    await page.getByRole('link', { name: 'About this site' }).click();
    await expect(page).toHaveURL(/\/about$/);
    // Previews are asked for by the browser of the reader, so the page must say so.
    await expect(page.getByRole('main')).toContainText('Previews of articles come from Wikipedia');
    // Older months are counted in other ways, and a reader who compares months has to know it.
    const source = page.getByRole('link', { name: 'Wikipedia pagecounts-raw sorted by article' });
    await expect(source).toBeHidden();
    await page.getByText('More about the data').click();
    await expect(source).toBeVisible();
    await expect(page.getByRole('link', { name: "Donate on Wikimedia's site" })).toHaveAttribute(
        'href',
        'https://donate.wikimedia.org/',
    );
    await page.getByRole('link', { name: 'Back to the stories' }).click();
    await expect(page).toHaveURL(MONTH);
});

// The views of titles are laid out for the screen and never scroll; this page is text to read, so it may.
test('the about page scrolls when it is longer than the screen', { tag: '@basic' }, async ({ page }) => {
    await page.setViewportSize({ width: 360, height: 300 });
    await page.goto('/about');
    // By the wheel: a script can also scroll a page that takes the wheel and does not move.
    await page.mouse.move(180, 150);
    await page.mouse.wheel(0, 5000);
    await expect(page.getByRole('link', { name: 'its own privacy policy' })).toBeInViewport();
});
