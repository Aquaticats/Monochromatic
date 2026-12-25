# Slint apps are tested in our nested Wayland session

**Written by Claude**,
session "CI setup coverage and rule enforcement",
from the owner's answer of 2026-12-24.

## What was decided

The owner was asked whether `.mcp.json` should come back with the addresses of two Slint test servers,
which had left the repository on 2026-07-02 in a commit about something else.
The recommendation was to restore it,
because the guide for testing Slint apps relied on it.
The owner answered:

> Leave it out,
> and say the answer isn't .mcp.json and the guide for testing Slint apps should prefer our nested wayland session.

## What follows

- [The guide](../handover/slint-app-testing.md) leads with the nested session
  (`package/nested-wayland-session/cli`),
  and keeps Slint's own MCP server as a second way for what the session cannot give:
  element ids,
  values and actions.
- No `.mcp.json` configures those servers.
  Such a file only points a client at a server that somebody has already started.
- Until 2026-12-24 the `session-start-housekeeping` plugin deleted every `.mcp.json`.
  It now deletes only one that Git does not track:
  the owner chose "Delete only if untracked" the same day.
