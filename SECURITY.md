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

## Scope

Areas where a report is especially useful:

- The MCP server, particularly the live mode in the desktop app, which listens on a local port.
- Parsing of circuit files and share codes, since both can come from untrusted sources.
- Release artifacts and the build pipeline.
