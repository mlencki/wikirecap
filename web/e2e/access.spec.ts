import AxeBuilder from '@axe-core/playwright';
import { type Page } from '@playwright/test';
import { expect, openArticle, openMonth, openStory, settled, test } from './page';

async function audit(axe: AxeBuilder, name: string) {
    const { violations } = await axe.analyze();
    const found = violations.map(
        ({ id, impact, nodes }) =>
            `${name}: ${id} (${impact}) at ${nodes.map((node) => node.target.join(' ')).join(', ')}`,
    );
    expect(found).toEqual([]);
}

// Rules a page must keep for people who use screen readers, keyboards or zoom.
const common = (page: Page) => new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa']);
// A finger needs 24 px (WCAG 2.2, 2.5.8).
const fingers = (page: Page) => new AxeBuilder({ page }).withRules(['target-size']);

test('every view keeps the common rules of accessibility', async ({ page }) => {
    await openMonth(page);
    await audit(common(page), 'month');
    await openStory(page);
    await audit(common(page), 'story');
    await openArticle(page);
    await audit(common(page), 'article');
    await page.goto('/en/2026');
    await settled(page);
    await audit(common(page), 'year');
    for (const address of ['/about', '/nowhere']) {
        await page.goto(address);
        // Until the scripts have drawn the page there is nothing to find fault with.
        await expect(page.getByRole('main')).toBeVisible();
        await audit(common(page), address);
    }
});

// The phone of Lighthouse. On a phone the way back stands in one row with the month and its arrows.
test('a phone has room for a finger on every link of a story and an article', async ({ page }) => {
    await page.setViewportSize({ width: 412, height: 823 });
    await openMonth(page);
    await openStory(page);
    await audit(fingers(page), 'story');
    await openArticle(page);
    await audit(fingers(page), 'article');
});
