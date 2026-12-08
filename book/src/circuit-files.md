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
| `parts` | no | Parts by id. Each has a `type` and any settings it takes. |
| `layout` | no | Where each part sits in the editor, as `[x, y]`. |

Part ids can be anything; ids that aren't plain letters, digits, `_` and `-` are quoted. Port
names and settings for each part type are listed in
[`rules/vanilla.toml`](https://github.com/bennymxckz/wireyard/blob/main/crates/wireyard-core/rules/vanilla.toml).
A setting left out takes its default, e.g. a branch's `amount` is 2.

Parts without a layout position are placed by the editor, so a hand-written file can leave
`[layout]` out entirely.

## What gets refused

Wireyard won't open a file that

- has no `format`, or a newer one than it understands,
- has a key it doesn't know, so a typo doesn't go unnoticed,
- has a wire that isn't written `part.port -> part.port`, joins a part to itself, names a part
  that doesn't exist, or uses a port that already has a wire,
- has a layout position for a part that doesn't exist.

When it saves, Wireyard writes parts and layout in id order and keeps wires in the order they
were made, so saving a file you haven't changed gives the same bytes back.
