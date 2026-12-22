# Circuit files

Wireyard saves circuits as `.wyc` files. They're [TOML](https://toml.io), so they read well in a
diff and are easy to write by hand:

```toml
format = 1
rules = "vanilla-2026-12"
name = "Auto furnace"
wires = [
    "sun.out -> br.in",
    "br.branch -> furnace.in",
]
checks = [
    "furnace on",
    "br.out >= 10",
]

[parts]
br = { type = "branch", amount = 3 }
furnace = { type = "electric_furnace" }
sun = { type = "solar_panel" }

[layout]
br = [200, 40]
sun = [40, 40]
```

## Keys

| Key | Required | Meaning |
|---|---|---|
| `format` | yes | The file format version. This is `1`. |
| `rules` | yes | The ruleset the circuit was built under. |
| `name` | no | A name for the circuit. |
| `wires` | no | Wires, each written `part.output -> part.input`. |
| `checks` | no | What should be true of the circuit. See [Checks](#checks). |
| `parts` | no | Parts by id. Each has a `type` and any settings it takes. |
| `layout` | no | Where each part sits in the editor, as `[x, y]`. |

Part ids can be anything; ids that aren't plain letters, digits, `_` and `-` are quoted. Port
names and settings for each part type are listed in
[`rules/vanilla.toml`](https://github.com/bennymxckz/wireyard/blob/main/crates/wireyard-core/rules/vanilla.toml).
A setting left out takes its default, e.g. a branch's `amount` is 2.

Parts without a layout position are placed by the editor, so a hand-written file can leave
`[layout]` out entirely.

## Checks

A check says what should be true of the circuit. The editor shows whether each one passes as the
simulation runs. There are two kinds:

- A part's state: `lamp on`, `lamp off` or `bat charging`. A battery is charging while it stores
  more (80% of what comes in) than it gives out, so breaking even fails; a full one is judged as if
  it had room.
- The power at a port: `br.out >= 10`, using `=`, `<`, `<=`, `>` or `>=` and a whole number of rW.

To add one in the editor, select a part and click the plus next to a live reading. You can then
edit it in the list of checks.

## What gets refused

Wireyard won't open a file that

- has no `format`, or a newer one than it understands,
- has a key it doesn't know, so a typo doesn't go unnoticed,
- has a wire that isn't written `part.port -> part.port`, joins a part to itself, names a part
  that doesn't exist, or uses a port that already has a wire,
- has a check that isn't written like the ones above, or a check or layout position for a part
  that doesn't exist.

When it saves, Wireyard writes parts and layout in id order and keeps wires in the order they
were made, so saving a file you haven't changed gives the same bytes back.
