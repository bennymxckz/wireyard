# AI tools (MCP)

An AI tool such as Claude Code or Claude Desktop can work with Wireyard in two ways, both over
[MCP](https://modelcontextprotocol.io):

- **Live:** it changes the circuit open in the desktop app while you watch.
- **On files:** it designs circuits on its own and saves them as `.wyc` files, without the app.

## Live

Click **Live AI** in the app's toolbar. The first time, copy the command for Claude Code or the
config for another tool, and add it there. You only do this once.

Then turn live mode on. The button says **AI connected** once the tool makes its first request.
Each call it makes to change the circuit is one step of Undo, and new parts go below the ones you
placed. It can also press buttons, flip switches and run time forward to test its work.

It can't open or save files, so save the circuit yourself. Live mode is off every time the app
starts. [SECURITY.md](https://github.com/bennymxckz/wireyard/blob/main/SECURITY.md) explains how
it keeps other programs and web pages out.

| Tool | What it does |
|---|---|
| `get_circuit` | Reads the open circuit. |
| `edit_circuit` | Adds, removes and wires parts, and changes settings and checks. If one change fails, none are made. |
| `get_state` | Reads the power on every port, battery charge, warnings and checks. |
| `press`, `flip` | Uses a button, switch or sensor by hand. |
| `run` | Runs up to 600 seconds of game time and reports every change. |
| `arrange` | Lays out the whole circuit again. |
| `list_parts`, `describe_part` | Look up parts, as below. |

## On files

`wireyard-mcp` is a separate program. It lets an AI tool design circuits, check them against the
rules Wireyard simulates, and run them over time. It talks over stdio and never opens a network
port.

### Install

From a clone of the repository:

```sh
cargo install --path crates/wireyard-mcp
```

### Connect

The server reads and writes `.wyc` files only inside one projects folder, given with `--dir`.
It defaults to the folder the client starts it in.

Claude Code:

```sh
claude mcp add wireyard -- wireyard-mcp --dir ~/Wireyard
```

Claude Desktop, in `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "wireyard": {
      "command": "wireyard-mcp",
      "args": ["--dir", "/home/you/Wireyard"]
    }
  }
}
```

### Tools

| Tool | What it does |
|---|---|
| `list_parts` | Lists the parts a circuit can use, with their ports and power use. |
| `describe_part` | Gives one part in full: params, battery numbers, how sure the rules are, and notes. |
| `check_circuit` | Validates a circuit and reports the power on every port once it settles, with warnings and the result of each [check](circuit-files.md#checks). |
| `simulate` | Runs a circuit over time, pressing buttons and changing settings, and reports every change, with warnings and checks at the end. |
| `list_circuits` | Lists the `.wyc` files in the projects folder. |
| `open_circuit` | Reads a `.wyc` file from the projects folder. |
| `save_circuit` | Checks a circuit and saves it to the projects folder, laying out any parts without a position so power reads left to right. It won't replace a file unless asked to. |

Circuits go in and out as [circuit file](circuit-files.md) text. A saved circuit opens in the
desktop app.

### Limits

A circuit can be up to 256 KiB and 2,000 parts. A simulation can run for up to 600 seconds with
up to 1,000 actions, and reports at most 20,000 changes.
