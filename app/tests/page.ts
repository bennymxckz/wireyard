import { readFileSync } from 'node:fs';
import { test as base, expect } from '@playwright/test';

/**
 * Fails a test if the page logs an error, whatever else it checks. The
 * walkthrough is only offered with `firstVisit`.
 */
export const test = base.extend<{ firstVisit: boolean }>({
    firstVisit: [false, { option: true }],
    page: async ({ page, firstVisit }, use) => {
        if (!firstVisit) {
            await page.addInitScript(() => {
                // A blank page has no storage.
                if (origin === 'null') return;
                const key = 'wireyard.settings';
                if (!localStorage.getItem(key)) localStorage.setItem(key, '{"tourOffered":true}');
            });
        }
        const errors: string[] = [];
        page.on('pageerror', (error) => errors.push(error.message));
        page.on('console', (message) => {
            if (message.type() === 'error') errors.push(message.text());
        });
        await use(page);
        expect(errors).toEqual([]);
    },
});

export { expect };

const released = '../crates/wireyard-core/tests/released';

/** A file with every part in it. */
export const everyPart = `${released}/0.5.wyc`;
export const everyPartCode = readFileSync(`${released}/0.5.txt`, 'utf8').trim();
