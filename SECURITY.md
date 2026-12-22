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

## Live mode

In live mode the desktop app runs an MCP server that lets AI tools change the open circuit. It is
built on these rules:

- It is off until you turn it on, and off again each time the app starts.
- It listens on `127.0.0.1` only, on a random port, with a new random 256-bit token each time.
  Requests without the token are refused.
- Requests from web pages are refused: any `Origin` header, or a `Host` other than the server's own
  address, gets a 403, and no CORS headers are sent.
- Its tools only reach the open circuit. They can't read or write files or run programs.
- Request size, circuit size and the length of a run are limited.
- Every change is one step of Undo.

A program already running under your account is trusted: it can read the token, as it can read your
other files. So is the AI tool you connect, within the limits above.

## Scope

Areas where a report is especially useful:

- The MCP server, particularly the live mode in the desktop app, which listens on a local port.
- Parsing of circuit files and share codes, since both can come from untrusted sources.
- Release artifacts and the build pipeline.
