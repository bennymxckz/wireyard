import { everyPartCode, expect, test } from './page';

test('shows a shared circuit and its build guide', async ({ page }) => {
    await page.goto(`/#c=${everyPartCode}`);
    await expect(page.getByRole('heading', { name: 'Every part in 0.5' })).toBeVisible();
    await expect(page.locator('.svelte-flow__node')).toHaveCount(115);

    await page.getByRole('button', { name: 'Build guide' }).tap();
    await expect(page.getByText('What to bring')).toBeVisible();
    await page.getByRole('button', { name: 'Start building' }).tap();
    await expect(page.getByText('Place part 1', { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Done, next part' }).tap();
    await expect(page.getByText('Place part 2', { exact: true })).toBeVisible();
    await page.getByRole('button', { name: 'Close' }).tap();
    await expect(page.getByText('Place part 2', { exact: true })).toBeHidden();
});

test('fits the screen without scrolling sideways', async ({ page }) => {
    await page.goto(`/#c=${everyPartCode}`);
    await expect(page.locator('.svelte-flow__node')).toHaveCount(115);
    const { width, height } = page.viewportSize()!;
    for (const size of [
        { width, height },
        { width: height, height: width },
    ]) {
        await page.setViewportSize(size);
        await expect(page.getByRole('button', { name: 'Build guide' })).toBeInViewport();
        const overflow = await page.evaluate(
            () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
        );
        expect(overflow).toBe(0);
    }
});

test('opens an example', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Examples' }).tap();
    await page.getByRole('button', { name: 'Night lights' }).tap();
    await page.getByRole('button', { name: 'Open a copy' }).tap();
    await expect(page.getByRole('heading', { name: 'Night lights' })).toBeVisible();
    await expect(page.locator('.svelte-flow__node')).toHaveCount(7);
});

test.describe('on a first visit', () => {
    test.use({ firstVisit: true });

    test('shows how a circuit works', async ({ page }) => {
        const { width, height } = page.viewportSize()!;
        await page.goto('/');
        await page.getByRole('button', { name: 'Start the walkthrough' }).tap();
        const parts = page.locator('main .svelte-flow__node');
        await expect(parts).toHaveCount(5);
        for (const size of [
            { width: height, height: width },
            { width, height },
        ]) {
            await page.setViewportSize(size);
            await expect(parts.first()).toBeInViewport();
            const covered = () =>
                page.getByRole('region', { name: 'Walkthrough' }).evaluate((tooltip) => {
                    const box = tooltip.getBoundingClientRect();
                    return [...document.querySelectorAll('main .svelte-flow__node')].filter((p) => {
                        const { left, right, top, bottom } = p.getBoundingClientRect();
                        return (
                            left < box.right &&
                            box.left < right &&
                            top < box.bottom &&
                            box.top < bottom
                        );
                    }).length;
                });
            await expect.poll(covered).toBe(0);
        }
        for (const title of ['Follow the power', 'Look around', 'Build it in game']) {
            await expect(page.getByRole('heading', { name: title })).toBeInViewport();
            await page.getByRole('button', { name: 'Next' }).tap();
        }
        await page.getByRole('button', { name: 'Finish' }).tap();
        await expect(page.getByRole('heading', { name: 'Turret and light' })).toBeVisible();
    });
});
