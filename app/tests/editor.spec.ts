import { readFileSync } from 'node:fs';
import type { Page } from '@playwright/test';
import { everyPart, everyPartCode, expect, test } from './page';

const lamp = 'tests/lamp.wyc';
const bank = '../crates/wireyard-editor/circuits/battery-bank.wyc';

function part(page: Page, name: string) {
    return page.locator('.svelte-flow__node').filter({ hasText: name });
}

async function open(page: Page, file: string) {
    const chooser = page.waitForEvent('filechooser');
    await page.getByTitle('Open (Ctrl+O)').click();
    await (await chooser).setFiles(file);
}

/** Drags with the mouse, in steps, as the canvas follows the pointer. */
async function drag(page: Page, from: { x: number; y: number }, to: { x: number; y: number }) {
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move(to.x, to.y, { steps: 8 });
    await page.mouse.up();
}

async function middle(locator: ReturnType<Page['locator']>) {
    const box = (await locator.boundingBox())!;
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
}

async function choose(page: Page, design: string) {
    await page.getByTitle('Settings (Ctrl+,)').click();
    await page.locator('.designs label').filter({ hasText: design }).click();
    await page.keyboard.press('Escape');
}

/** Where each part is on the canvas. */
function layout(page: Page) {
    return page.locator('main .svelte-flow__node').evaluateAll((parts) =>
        parts.map((p) => {
            const { e, f } = new DOMMatrix((p as HTMLElement).style.transform);
            return [e, f];
        }),
    );
}

function overlaps(page: Page) {
    return page.locator('main .svelte-flow__node').evaluateAll((parts) => {
        const boxes = parts.map((p) => p.getBoundingClientRect());
        return boxes.flatMap((a, i) =>
            boxes
                .slice(0, i)
                .filter(
                    (b) =>
                        a.left < b.right &&
                        b.left < a.right &&
                        a.top < b.bottom &&
                        b.top < a.bottom,
                ),
        ).length;
    });
}

function levelWires(page: Page) {
    return page
        .locator('main path.svelte-flow__edge-path')
        .evaluateAll(
            (wires) => wires.filter((w) => (w as SVGPathElement).getBBox().height < 1).length,
        );
}

/** The readings that cover a wire other than their own. */
function covering(page: Page) {
    return page.locator('main .reading').evaluateAll((readings) => {
        const wires = [
            ...document.querySelectorAll<SVGPathElement>('main path.svelte-flow__edge-path'),
        ].map((wire) => {
            const screen = wire.getScreenCTM()!;
            return Array.from({ length: Math.ceil(wire.getTotalLength()) }, (_, i) =>
                wire.getPointAtLength(i).matrixTransform(screen),
            );
        });
        return readings.filter((reading) => {
            const box = reading.getBoundingClientRect();
            const under = wires.filter((points) =>
                points.some(
                    ({ x, y }) => x > box.left && x < box.right && y > box.top && y < box.bottom,
                ),
            );
            return under.length > 1;
        }).length;
    });
}

test.beforeEach(async ({ page }) => {
    await page.goto('/');
    await expect(page.getByText('Test Generator')).toBeVisible();
});

test('builds a circuit with the mouse', async ({ page }) => {
    const canvas = (await page.locator('.svelte-flow').boundingBox())!;
    const place = async (name: string, x: number) => {
        const from = await middle(page.locator('aside .item').filter({ hasText: name }));
        await drag(page, from, { x: canvas.x + x, y: canvas.y + 200 });
    };
    await page.getByPlaceholder('Search parts').fill('test gen');
    await place('Test Generator', 150);
    await page.getByPlaceholder('Search parts').fill('simple');
    await place('Simple Light', 450);

    await drag(
        page,
        await middle(part(page, 'Test Generator').locator('.source').first()),
        await middle(part(page, 'Simple Light').locator('.target')),
    );
    await expect(page.getByText('2 parts · 1 wires')).toBeVisible();
    await expect(part(page, 'Simple Light').getByTitle('On')).toBeVisible();

    await page.keyboard.press('Control+z');
    await expect(page.getByText('2 parts · 0 wires')).toBeVisible();
});

test('puts clicked parts next to each other', async ({ page }) => {
    for (const name of ['Test Generator', 'Large Solar Panel', 'Water Wheel']) {
        await page.locator('aside .item').filter({ hasText: name }).click();
        await expect(part(page, name)).toBeInViewport({ ratio: 0.99 });
    }
    expect(await overlaps(page)).toBe(0);
});

test('uses a setting while it is typed', async ({ page }) => {
    await page.goto('/');
    await page.getByText('Large Solar Panel').click();
    const panel = part(page, 'Large Solar Panel');
    const field = page.getByRole('spinbutton', { name: 'output' });

    await field.selectText();
    await field.press('Backspace');
    await field.pressSequentially('1');
    await expect(panel).toContainText('output 1');
    await field.pressSequentially('5');
    await expect(panel).toContainText('output 15');
    await field.pressSequentially('0');
    await expect(field).toHaveValue('20');
    await field.selectText();
    await field.pressSequentially('7');
    await expect(panel).toContainText('output 7');

    await field.selectText();
    await field.press('Backspace');
    await field.press('Enter');
    await expect(field).toHaveValue('7');

    // Typing it was one step.
    await page.getByTitle(/^Undo/).click();
    await expect(panel).toContainText('output 20');
    await page.getByTitle(/^Undo/).click();
    await expect(panel).toBeHidden();
});

test('opens a file and runs it', async ({ page }) => {
    await open(page, lamp);
    await expect(page).toHaveTitle('lamp - Wireyard');
    await expect(part(page, 'Ceiling Light').getByTitle('Off')).toBeVisible();

    await part(page, 'Switch').getByRole('button', { name: 'Turn on' }).click();
    await expect(part(page, 'Ceiling Light').getByTitle('On')).toBeVisible();
});

test('starts a circuit over when it is opened again', async ({ page }) => {
    await open(page, lamp);
    await part(page, 'Switch').getByRole('button', { name: 'Turn on' }).click();
    await expect(part(page, 'Ceiling Light').getByTitle('On')).toBeVisible();
    await open(page, lamp);
    await expect(part(page, 'Ceiling Light').getByTitle('Off')).toBeVisible();
});

test('saves the file it opened', async ({ page }) => {
    await open(page, lamp);
    await expect(page.getByText('3 parts · 2 wires')).toBeVisible();
    const download = page.waitForEvent('download');
    await page.getByTitle('Save (Ctrl+S)').click();
    const saved = await download;
    expect(saved.suggestedFilename()).toBe('lamp.wyc');
    expect(readFileSync(await saved.path(), 'utf8')).toBe(
        readFileSync(lamp, 'utf8').replaceAll('\r\n', '\n'),
    );
});

test('copies a link that opens the circuit', async ({ page }) => {
    await page.evaluate(() => {
        const { clipboard } = navigator;
        const write = clipboard.writeText.bind(clipboard);
        clipboard.writeText = (text) => {
            document.body.dataset.copied = text;
            return write(text);
        };
    });
    await open(page, lamp);
    await expect(page.getByText('3 parts · 2 wires')).toBeVisible();
    await page.getByRole('button', { name: 'Share' }).click();
    await expect(page.getByText('Link copied')).toBeVisible();

    const link = await page.evaluate(() => document.body.dataset.copied!);
    await page.goto('about:blank');
    await page.goto(`/${new URL(link).hash}`);
    await expect(page).toHaveTitle('lamp - Wireyard');
    await expect(page.getByText('3 parts · 2 wires')).toBeVisible();
});

test('shows every part', async ({ page }) => {
    await open(page, everyPart);
    await expect(page.getByText('115 parts · 147 wires')).toBeVisible();
    await expect(page.locator('.svelte-flow__node')).toHaveCount(115);
    await expect(page.locator('.svelte-flow__edge')).toHaveCount(147);
    const missing = await page.evaluate(() =>
        [...document.images].filter((i) => i.complete && !i.naturalWidth).map((i) => i.src),
    );
    expect(missing).toEqual([]);
});

test('shows port names in part notes', async ({ page }) => {
    await open(page, lamp);
    await part(page, 'Switch').getByText('Switch', { exact: true }).click();
    const notes = page.locator('.notes');
    await expect(notes).toContainText('Toggled by hand in game; on is the position it starts in.');
    await expect(notes.locator('code')).toHaveText('on');
});

for (const design of ['Badge', 'Card', 'Tile', 'Backdrop']) {
    test(`arranges ${design} parts with their wires level`, async ({ page }) => {
        await open(page, lamp);
        await choose(page, design);
        await page.keyboard.press('Control+l');
        await expect.poll(() => levelWires(page)).toBe(2);
    });
}

test('makes room for parts in a taller design', async ({ page }) => {
    await open(page, bank);
    await expect(page.getByText('10 parts')).toBeVisible();
    const before = await layout(page);
    const level = await levelWires(page);
    const notice = page.getByText('Moved parts to make room');

    await choose(page, 'Card');
    await expect(notice).toBeVisible();
    expect(await overlaps(page)).toBe(0);
    expect(await levelWires(page)).toBe(level);

    await choose(page, 'Tile');
    await choose(page, 'Badge');
    await expect.poll(() => layout(page)).toEqual(before);
    await expect(notice).toBeHidden();

    await choose(page, 'Card');
    await notice.getByRole('button', { name: 'Undo' }).click();
    await expect.poll(() => layout(page)).toEqual(before);
    await expect(notice).toBeHidden();
});

test('makes room when a circuit opens with parts overlapping', async ({ page }) => {
    await choose(page, 'Card');
    await open(page, bank);
    await expect(page.getByText('Moved parts to make room')).toBeVisible();
    expect(await overlaps(page)).toBe(0);
    await expect(page).toHaveTitle('battery-bank - Wireyard');
});

for (const design of ['Badge', 'Card', 'Tile', 'Backdrop']) {
    test(`keeps readings off other wires in ${design}`, async ({ page }) => {
        await open(page, bank);
        await expect(page.getByText('10 parts')).toBeVisible();
        await choose(page, design);
        await expect(page.locator('main .reading')).toHaveCount(10);
        await expect.poll(() => covering(page)).toBe(0);
    });
}

test('shows a reading without room when its wire is hovered', async ({ page }) => {
    await choose(page, 'Tile');
    await open(page, bank);
    await expect(page.getByText('10 parts')).toBeVisible();
    const readings = page.locator('main .reading');
    await expect(readings).toHaveCount(7);

    const wire = page.locator('main .svelte-flow__edge[data-id^="root_combiner.out"] path').first();
    const { x, y } = await middle(wire);
    await page.mouse.move(x, y);
    await expect(readings).toHaveCount(8);
    await page.mouse.move(5, 5);
    await expect(readings).toHaveCount(7);
});

test('keeps the settings after a reload', async ({ page }) => {
    await page.getByTitle('Settings (Ctrl+,)').click();
    await page.getByText('Light', { exact: true }).click();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
    await page.reload();
    await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
});

test('says why a link does not open', async ({ page }) => {
    const dialog = page.waitForEvent('dialog');
    const goto = page.goto(`/#c=${everyPartCode.slice(0, -5)}`);
    const alert = await dialog;
    expect(alert.message()).toContain('damaged or incomplete');
    await alert.accept();
    await goto;
});

test('opens an example', async ({ page }) => {
    await page.getByRole('button', { name: 'Examples' }).click();
    await expect(page.getByRole('dialog').locator('.card')).toHaveCount(6);
    await page.getByRole('button', { name: 'Airlock' }).click();
    await expect(page.getByText('One switch for two doors')).toBeVisible();

    await page.getByRole('button', { name: 'Open a copy' }).click();
    await expect(page.getByText('8 parts · 8 wires')).toBeVisible();
    await expect(page).toHaveTitle('Airlock - Wireyard');
    await expect(part(page, 'Door Controller 2').getByTitle('Off')).toBeVisible();
    await part(page, 'Switch').getByRole('button', { name: 'Turn off' }).click();
    await expect(part(page, 'Door Controller 2').getByTitle('On')).toBeVisible();
});

test('runs an example without changing the open circuit', async ({ page }) => {
    await open(page, lamp);
    await expect(page.getByText('3 parts · 2 wires')).toBeVisible();
    await page.getByRole('button', { name: 'Examples' }).click();
    await page.getByRole('button', { name: 'Turret backup' }).click();

    const example = page.getByRole('dialog');
    const siren = example.locator('.svelte-flow__node').filter({ hasText: 'Siren Light' });
    await expect(siren.getByTitle('Off')).toBeVisible();
    await example.getByRole('button', { name: 'Spot target' }).first().click();
    await expect(siren.getByTitle('On')).toBeVisible();

    await example.getByRole('button', { name: 'Examples' }).click();
    await example.getByRole('button', { name: 'Turret backup' }).click();
    await expect(siren.getByTitle('Off')).toBeVisible();

    await example.getByRole('button', { name: 'Close' }).click();
    await expect(page.getByText('3 parts · 2 wires')).toBeVisible();
    await expect(page).toHaveTitle('lamp - Wireyard');
    await expect(part(page, 'Ceiling Light').getByTitle('Off')).toBeVisible();
});

test('starts the build guide for an example', async ({ page }) => {
    await page.getByRole('button', { name: 'Examples' }).click();
    await page.getByRole('button', { name: 'Raid alarm' }).click();
    await page.getByRole('button', { name: 'Build guide' }).last().click();
    await expect(page.getByRole('heading', { name: 'Build Raid alarm' })).toBeVisible();
    await expect(page.locator('.bring').getByText('Seismic Sensor')).toBeVisible();
});
