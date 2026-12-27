# MCP server

An AI tool such as Claude Code or Claude Desktop can work with Wireyard over
[MCP](https://modelcontextprotocol.io). It can change the circuit open in the app while you watch,
and design circuits and save them as `.wyc` files without the app.

## Set up

Open **MCP** in the app's settings, copy the command for Claude Code or the config for another
client, and add it there. You only do this once. A session that is already open in your AI tool
won't see it until you start a new one.

The command starts the app's own program with `--mcp`, which talks to the AI tool over stdio and
doesn't open a window:

```sh
claude mcp add --scope user wireyard -- "/path/to/wireyard" --mcp
```

## The open circuit

Turn on **MCP server** in the same place. The status bar says **MCP connected** once the tool makes
its first request. Each call it makes to change the circuit is one step of Undo, and new parts go
below the ones you placed. It can also press buttons, flip switches and run time forward to test its work.

Save the circuit yourself when you're happy with it. The server is off every time the app starts.
[SECURITY.md](https://github.com/bennymxckz/wireyard/blob/main/SECURITY.md) explains how it keeps
other programs and web pages out.

| Tool | What it does |
|---|---|
| `get_circuit` | Reads the open circuit. |
| `edit_circuit` | Adds, removes and wires parts, and changes settings and checks. If one change fails, none are made. |
| `get_state` | Reads the power on every port, battery charge, warnings and checks. |
| `press`, `flip` | Uses a button, switch or sensor by hand. |
| `run` | Runs up to 600 seconds of game time and reports every change. |
| `arrange` | Lays out the whole circuit again. If you opened the circuit or placed any of its parts, it keeps your layout and only moves parts that overlap. |

## Text and files

These tools work whether or not the app is open. Files are read and written only inside one folder:
`Wireyard` in your documents, or the one given with `--mcp --dir <folder>`.

| Tool | What it does |
|---|---|
| `check_circuit` | Validates a circuit and reports the power on every port once it settles, with warnings and the result of each [check](circuit-files.md#checks). |
| `simulate` | Runs a circuit over time, pressing buttons and changing settings, and reports every change, with warnings and checks at the end. |
| `list_files` | Lists the `.wyc` files in the folder. |
| `read_file` | Reads a `.wyc` file. |
| `save_file` | Checks a circuit and saves it, laying out any parts without a position so power reads left to right. It won't replace a file unless asked to. |

Circuits go in and out as [circuit file](circuit-files.md) text. A saved circuit opens in the app.

## Parts

| Tool | What it does |
|---|---|
| `list_parts` | Lists the parts a circuit can use, with their ports and power use. |
| `describe_part` | Gives one part in full: params, battery numbers, how sure the rules are, and notes. |

## Limits

A circuit can be up to 256 KiB and 2,000 parts. A simulation can run for up to 600 seconds with
up to 1,000 actions, and reports at most 20,000 changes.
