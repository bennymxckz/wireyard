# Wireyard

An electricity simulator for the game [Rust](https://rust.facepunch.com/). Build a circuit, see
where every rW goes, and check it works before you spend a single scrap in game.

Wireyard is in early development. The plan is a fast simulation engine that follows the game's
current rules, a node editor for desktop and the browser, and an
[MCP](https://modelcontextprotocol.io) server so AI tools can design and test circuits with you.

## What works so far

- **Engine:** sources, batteries, splitters, branches, root combiners, switches, logic gates,
  memory cells and about 40 consumers, simulated in 0.1 s ticks with the game's timing. It
  handles 10,000 parts with plenty of room to spare.
- **Desktop editor:** drag parts in, wire them up and watch the power live. Circuits save as
  plain-text `.wyc` files, with undo and redo.
- **MCP server:** AI tools can look up parts, check circuits, simulate them over time and save
  them for the editor, or change the circuit you have open while you watch. See
  [the guide](book/src/mcp.md) to set it up.

There are no releases yet. To try it, build it from source as described in
[CONTRIBUTING.md](CONTRIBUTING.md).

## Roadmap

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/roadmap-dark.svg">
  <img alt="Wireyard roadmap" src=".github/roadmap-light.svg">
</picture>

What each release covers and how far along it is: [ROADMAP.md](ROADMAP.md).

## Documentation

The user guide lives in [book/src](book/src/introduction.md): how power works, the circuit file
format, a reference for every part with where each number comes from, and MCP setup.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
Wireyard by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without
any additional terms or conditions.

The item icons in [app/public/parts](app/public/parts) are © Facepunch Studios and are not
covered by this license; see the [notice](app/public/parts/NOTICE.md) there.

Wireyard is a fan project and is not affiliated with or endorsed by Facepunch Studios.
