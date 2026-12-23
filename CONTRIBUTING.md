# Contributing to Wireyard

Thanks for helping out. Wireyard is early, so things move quickly. If you're planning anything
bigger than a small fix, open an issue first so we can agree on the approach.

## Reporting problems

- **Bugs and feature ideas:** use the [issue forms](https://github.com/bennymxckz/wireyard/issues/new/choose).
- **The game behaves differently from Wireyard:** use the *Rule mismatch* form. Include the game
  version and what you saw in game. These reports are the most valuable thing you can send,
  because the simulator is only as good as its rules.
- **Questions and general discussion:** use [Discussions](https://github.com/bennymxckz/wireyard/discussions).
- **Security issues:** don't open a public issue. See [SECURITY.md](SECURITY.md).

## Development setup

You need [rustup](https://rustup.rs). The toolchain version is pinned in `rust-toolchain.toml` and
is installed automatically the first time you run `cargo`.

```sh
git clone https://github.com/bennymxckz/wireyard
cd wireyard
cargo test --workspace
```

The desktop app also needs [Node.js](https://nodejs.org) 24 and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform. To run it:

```sh
cd app
npm install
npm run tauri dev
```

The same editor runs in a browser, with the engine compiled to WebAssembly. That needs the
[wasm-bindgen](https://github.com/wasm-bindgen/wasm-bindgen) tool, in the version that
`crates/wireyard-web/Cargo.toml` asks for:

```sh
cd app
npm run engine
npm run dev -- --mode web
```

To test it in Chrome, Firefox and Safari's engine, with the engine built as above:

```sh
npx playwright install chromium firefox webkit
npm run build:web
npm test
```

Run the same checks as CI before opening a pull request:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cd app && npm run lint && npm run check
```

The user guide in `book/` is built with [mdBook](https://rust-lang.github.io/mdBook/)
(`mdbook serve book`). Every circuit in it is loaded and simulated by `cargo test`, so examples
can't go stale. The parts page is generated from the rules; after changing
`rules/vanilla.toml`, run `UPDATE_BOOK=1 cargo test --test book` to update it.

Circuits people have saved or shared must keep opening. `crates/wireyard-core/tests/released` has
circuits written by past releases, and a new part, port or setting has to be added to one there. If
a part loses a port, list it under `removed` in the rules.

Benchmarks run the engine on generated circuits of about 10,000 parts:

```sh
cargo bench -p wireyard-core --bench sim
```

CI also counts instructions with [Gungraun](https://github.com/gungraun/gungraun) (`--bench
instructions`, Linux only) and fails a pull request that makes a benchmark more than 10% slower.

The fuzz targets need a nightly toolchain and
[cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz). CI runs them every night, but you can run
one yourself on Linux or macOS:

```sh
cargo +nightly fuzz run circuit_file
```

## Project layout

```
app/               desktop editor: Svelte frontend
  src-tauri/       Tauri backend that runs the engine
crates/
  wireyard-core/   simulation engine: circuit model, rules, tick loop
  wireyard-editor/ what the editor sends and shows, for desktop and web
  wireyard-mcp/    MCP server for AI tools, run by the app with `--mcp`
  wireyard-web/    runs the engine in a web page
book/              user guide (mdBook)
fuzz/              fuzz targets for the file and rules parsers, the engine and live mode
```

## Code style

- Formatting is whatever `cargo fmt` and `npm run format` produce.
- Keep changes focused. A pull request should do one thing.
- Library crates return typed errors. No `unwrap()` outside tests.
- Comments explain why something is done, not what the code does.
- Game behaviour belongs in the rules data, not hard-coded in the engine. If you change a rule,
  add a test that pins down the behaviour and link the source (patch notes, wiki, or your own
  in-game test).

## Commits and pull requests

All changes go through pull requests, including the maintainer's. Pull requests are squash-merged,
and the PR title becomes the commit message on `main`, so the title has to follow
[Conventional Commits](https://www.conventionalcommits.org):

```
type(scope): short lowercase summary
```

| Type | Use for | Release |
|---|---|---|
| `feat` | New functionality | minor |
| `fix` | Bug fixes | patch |
| `perf` | Performance improvements | patch |
| `refactor`, `docs`, `test`, `build`, `ci`, `chore` | Everything else | none |

The scope is optional: `core`, `rules`, `solver`, `mcp`, `app`, `web`, `cli` or `format`. Add `!`
after the type for breaking changes, e.g. `feat(format)!: rename part types`.

Commits inside your branch can be anything; only the PR title ends up in the history.

## License

By contributing, you agree that your contributions are dual licensed under the MIT and Apache-2.0
licenses, as described in the [README](README.md#license).
