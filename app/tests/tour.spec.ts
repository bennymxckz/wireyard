import type { Page } from '@playwright/test';
import { everyPartCode, expect, test } from './page';

test.use({ firstVisit: true });

function part(page: Page, name: string) {
    return page.locator('main .svelte-flow__node').filter({ hasText: name });
}

function step(page: Page, title: string) {
    return expect(page.getByRole('heading', { name: title })).toBeVisible();
}

function next(page: Page) {
    return page.getByRole('button', { name: 'Next', exact: true }).click();
}

/** Checks how many things are pointed out. */
async function marked(page: Page, count: number) {
    await expect(page.locator('.mark')).toHaveCount(count);
}

async function set(page: Page, name: string, setting: string, value: string) {
    await part(page, name).locator('.name').click();
    const field = page.locator('.field').filter({ hasText: setting }).getByRole('spinbutton');
    await field.fill(value);
    await field.press('Enter');
}

test('teaches a first circuit', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Start the walkthrough' }).click();

    await step(page, 'Add a solar panel');
    await marked(page, 1);
    await page.locator('aside .item').filter({ hasText: 'Large Solar Panel' }).click();
    await next(page);

    await step(page, 'Add a light');
    await marked(page, 1);
    await page.locator('aside .item').filter({ hasText: 'Ceiling Light' }).click();
    await next(page);

    await step(page, 'Connect them');
    await marked(page, 2);
    await part(page, 'Large Solar Panel')
        .locator('.source')
        .dragTo(part(page, 'Ceiling Light').locator('.target'));
    await expect(part(page, 'Ceiling Light').getByTitle('On')).toBeVisible();
    await next(page);

    await step(page, 'Turn off the sun');
    await set(page, 'Large Solar Panel', 'output', '0');
    await expect(part(page, 'Ceiling Light').getByTitle('Off')).toBeVisible();
    await next(page);

    await step(page, 'Store power in a battery');
    await expect(page.locator('main .svelte-flow__node')).toHaveCount(5);
    await expect(part(page, 'Auto Turret').getByTitle('On')).toBeVisible();
    await set(page, 'Large Solar Panel', 'output', '0');
    await next(page);
    await expect(part(page, 'Ceiling Light').getByTitle('On')).toBeVisible();

    await step(page, 'Share it out with a branch');
    await next(page);

    await step(page, 'Break it');
    await set(page, 'Electrical Branch', 'amount', '10');
    await expect(part(page, 'Auto Turret').getByTitle('Off')).toBeVisible();
    await expect(page.getByText('Gets 5 rW but needs 10 rW')).toBeVisible();
    await marked(page, 2);
    await next(page);

    await step(page, 'Undo it');
    await marked(page, 1);
    await page.getByTitle(/^Undo/).click();
    await expect(part(page, 'Auto Turret').getByTitle('On')).toBeVisible();
    await next(page);

    for (const title of ['Control time', 'Build it in game']) {
        await step(page, title);
        await marked(page, 1);
        await next(page);
    }
    await step(page, 'Keep going');
    await page.getByRole('button', { name: 'Finish' }).click();
    await expect(page.getByRole('region', { name: 'Walkthrough' })).toBeHidden();
    await expect(page.locator('main .svelte-flow__node')).toHaveCount(5);
});

test('does each step when asked to', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Start the walkthrough' }).click();
    const help = page.getByRole('button', { name: 'Do it for me' });
    const forward = page.getByRole('button', { name: 'Next', exact: true });
    for (let i = 1; i < 11; i++) {
        await expect(page.getByText(`${i}/11`, { exact: true })).toBeVisible();
        await expect(help.or(forward)).toBeVisible();
        if (await help.isVisible()) await help.click();
        await forward.click();
    }
    await step(page, 'Keep going');
});

test('is offered once', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Skip' }).click();
    await expect(page.getByRole('dialog')).toBeHidden();
    await page.reload();
    await expect(page.getByText('Test Generator')).toBeVisible();
    await expect(page.getByRole('dialog')).toBeHidden();

    await page.getByTitle('Walkthrough').click();
    await step(page, 'Add a solar panel');
});

test('leaves someone with a link to their circuit', async ({ page }) => {
    await page.goto(`/#c=${everyPartCode}`);
    await expect(page.locator('main .svelte-flow__node')).toHaveCount(115);
    await expect(page.getByRole('dialog')).toBeHidden();
});

test('stops when another circuit is opened', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Start the walkthrough' }).click();
    await step(page, 'Add a solar panel');
    await page.getByRole('button', { name: 'Examples' }).click();
    await page.getByRole('button', { name: 'Airlock' }).click();
    await page.getByRole('button', { name: 'Open a copy' }).click();
    await expect(page.getByRole('region', { name: 'Walkthrough' })).toBeHidden();
    await expect(page).toHaveTitle('Airlock - Wireyard');
});
