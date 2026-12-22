# AI tools (MCP)

`wireyard-mcp` is an [MCP](https://modelcontextprotocol.io) server. It lets an AI tool such as
Claude Code or Claude Desktop design circuits, check them against the rules Wireyard
simulates, and run them over time. It talks over stdio and never opens a network port.

## Install

From a clone of the repository:

```sh
cargo install --path crates/wireyard-mcp
```

## Connect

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

## Tools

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

## Limits

A circuit can be up to 256 KiB and 2,000 parts. A simulation can run for up to 600 seconds with
up to 1,000 actions, and reports at most 20,000 changes.
