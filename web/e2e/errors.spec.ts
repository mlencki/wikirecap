import { MONTH, expect, test } from './page';

test('a missing page explains itself and leads to the newest month', { tag: '@basic' }, async ({ page }) => {
    await page.goto('/en/1999-01');
    await expect(page.getByRole('heading', { name: 'This page is not here' })).toBeVisible();
    await page.screenshot({ path: 'storage/browser/errors/missing.png' });
    await page.getByRole('link', { name: 'Go to the newest month' }).click();
    await expect(page).toHaveURL(MONTH);
});
