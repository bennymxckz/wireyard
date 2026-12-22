# Security policy

## Reporting a vulnerability

Please report security issues privately through
[GitHub's private vulnerability reporting](https://github.com/bennymxckz/wireyard/security/advisories/new),
not in public issues or discussions.

Include what you found, how to reproduce it, and the version or commit you tested. You should get
a reply within a week. Once a fix is released, the advisory is published with credit to you unless
you'd rather stay anonymous.

## Supported versions

Wireyard is pre-1.0. Only the latest release gets security fixes.

## MCP server

An AI tool starts `wireyard --mcp` and talks to it over stdio. That program opens no port, and reads
and writes only `.wyc` files inside one folder: `Wireyard` in your documents, or the one given with
`--dir`.

To change the open circuit, it passes requests on to the desktop app, which listens for them in live
mode. Live mode is built on these rules:

- It is off until you turn it on, and off again each time the app starts.
- It listens on `127.0.0.1` only, on a random port, with a new random 256-bit token each time.
  Requests without the token are refused.
- Requests from web pages are refused: any `Origin` header, or a `Host` other than the server's own
  address, gets a 403, and no CORS headers are sent.
- It only reaches the open circuit. It can't read or write files or run programs.
- Request size, circuit size and the length of a run are limited.
- Every change is one step of Undo.

A program already running under your account is trusted: it can read the token, as it can read your
other files. So is the AI tool you connect, within the limits above.

## Network access

Apart from the MCP server, the app makes one request: it asks GitHub for the latest release, at most
once a day. GitHub sees your IP address, as with any request, and nothing about your circuits is
sent. You can turn this off under **Updates** in the settings. Nothing is downloaded or installed for
you.

## Scope

Areas where a report is especially useful:

- The MCP server: live mode, which listens on a local port, and the limits on which files it reaches.
- Parsing of circuit files and share codes, since both can come from untrusted sources.
- Release artifacts and the build pipeline.
