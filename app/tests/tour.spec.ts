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

async function set(page: Page, name: string, setting: string, value: string) {
    await part(page, name).locator('.name').click();
    const field = page.locator('.field').filter({ hasText: setting }).getByRole('spinbutton');
    await field.fill(value);
    await field.press('Enter');
}

test('teaches a first circuit, moving on as each step is done', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Start the walkthrough' }).click();

    await step(page, 'Add a solar panel');
    const canvas = (await page.locator('main').boundingBox())!;
    const item = (await page
        .locator('aside .item')
        .filter({ hasText: 'Large Solar Panel' })
        .boundingBox())!;
    // Dropped where the tooltip is, which mustn't get in the way.
    const tooltip = (await page.getByRole('region', { name: 'Walkthrough' }).boundingBox())!;
    await page.mouse.move(item.x + 40, item.y + 10);
    await page.mouse.down();
    await page.mouse.move(canvas.x + 100, tooltip.y + 20, { steps: 8 });
    await page.mouse.up();
    await expect(part(page, 'Large Solar Panel')).toBeVisible();

    await step(page, 'Add a light');
    await page.locator('aside .item').filter({ hasText: 'Ceiling Light' }).click();

    await step(page, 'Connect them');
    await part(page, 'Large Solar Panel')
        .locator('.source')
        .dragTo(part(page, 'Ceiling Light').locator('.target'));
    await expect(part(page, 'Ceiling Light').getByTitle('On')).toBeVisible();

    await step(page, 'Now make it night');
    await set(page, 'Large Solar Panel', 'output', '0');
    await step(page, 'The light went out');
    await next(page);

    await step(page, 'Make it night again');
    await expect(page.locator('main .svelte-flow__node')).toHaveCount(5);
    await expect(part(page, 'Auto Turret').getByTitle('On')).toBeVisible();
    await set(page, 'Large Solar Panel', 'output', '0');
    await step(page, 'Everything stays on');
    await expect(part(page, 'Ceiling Light').getByTitle('On')).toBeVisible();
    await next(page);

    await step(page, 'Now break it');
    await set(page, 'Electrical Branch', 'amount', '10');
    await step(page, 'The turret turned off');
    await expect(part(page, 'Auto Turret').getByTitle('Off')).toBeVisible();
    await expect(page.getByText('Gets 5 rW but needs 10 rW')).toBeVisible();
    await page.getByTitle(/^Undo/).click();

    await step(page, 'Speed up time');
    await expect(part(page, 'Auto Turret').getByTitle('On')).toBeVisible();
    await page.getByTitle('Simulation speed').click();

    await step(page, 'Build it in game');
    await next(page);
    await step(page, 'That’s it');
    await page.getByRole('button', { name: 'Finish' }).click();
    await expect(page.getByRole('region', { name: 'Walkthrough' })).toBeHidden();
    await expect(page.locator('main .svelte-flow__node')).toHaveCount(5);
});

test('does each step when asked to', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Start the walkthrough' }).click();
    const button = page.getByRole('button', { name: /^(Do it for me|Next)$/ });
    for (let i = 1; i < 12; i++) {
        await expect(page.getByText(`${i}/12`, { exact: true })).toBeVisible();
        await expect(page.getByRole('region', { name: 'Walkthrough' })).toBeInViewport({
            ratio: 0.99,
        });
        await button.click();
    }
    await step(page, 'That’s it');
});

test('skips what has already been done', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Start the walkthrough' }).click();
    await step(page, 'Add a solar panel');
    for (const name of ['Ceiling Light', 'Large Solar Panel']) {
        await page.locator('aside .item').filter({ hasText: name }).click();
    }
    await step(page, 'Connect them');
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
