// Compiles the engine for the web version. Needs the wasm-bindgen tool.
import { execFileSync } from 'node:child_process';

const target = 'wasm32-unknown-unknown';
const run = (command, args) =>
    execFileSync(command, args, { cwd: new URL('../..', import.meta.url), stdio: 'inherit' });

run('cargo', ['build', '--release', '-p', 'wireyard-web', '--target', target]);
run('wasm-bindgen', [
    `target/${target}/release/wireyard_web.wasm`,
    '--target=web',
    '--out-dir=app/src/platform/engine',
]);
