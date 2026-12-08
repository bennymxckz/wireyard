// Tauri refuses to build when a Rust crate and its npm package are on different
// minor versions. Fails if any pair in the lockfiles has drifted apart.

import { readFileSync } from 'node:fs';

const pairs = {
    tauri: '@tauri-apps/api',
    'tauri-plugin-dialog': '@tauri-apps/plugin-dialog',
};

const cargoLock = readFileSync(new URL('../../Cargo.lock', import.meta.url), 'utf8');
const npmLock = JSON.parse(readFileSync(new URL('../package-lock.json', import.meta.url), 'utf8'));

const minor = (version) => version.split('.').slice(0, 2).join('.');

let failed = false;
for (const [crate, pkg] of Object.entries(pairs)) {
    const match = cargoLock.match(new RegExp(`name = "${crate}"\\nversion = "([^"]+)"`));
    const npm = npmLock.packages[`node_modules/${pkg}`]?.version;
    if (!match || !npm) {
        console.error(`${crate} or ${pkg} is missing from the lockfiles`);
        failed = true;
    } else if (minor(match[1]) !== minor(npm)) {
        console.error(`${crate} ${match[1]} and ${pkg} ${npm} are on different minor versions`);
        failed = true;
    }
}
process.exitCode = failed ? 1 : 0;
