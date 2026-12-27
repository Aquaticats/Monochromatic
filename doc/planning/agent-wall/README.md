# A wall for agents

Open [the offline comparison](compare.html) in a browser.
Each simulated terminal opens on the last frame.
Use **Play** to see the sequence,
**Save .cast** for a standalone recording,
or **Try mentions** to change the recipients.
The proposed command name is `aw`.
The page neither runs shell commands nor connects to agents.

## What the owner requested

A plain send adds a post to the inbox,
newest first.
Mentions add notifications.
`@everyone` targets everyone,
`@claude` targets all Claude sessions,
and the same rule covers `@agy`,
`@codex` and `@pi`.
A session name or ID targets that session.
Targets stack.
Agents can read posts and receive notices through hooks,
plugins or mods.

The owner added “Also support another message source - part of journalctl”
and “Since it's christmas,
sprinkle Santa in fictional log lines.”
The owner asked to see all the alternatives as simulated terminal recordings in an HTML page before any questions.
The [owner's choices](../../decision/agent-wall.md) set the shared program,
scope,
storage and journal reader.

## What to compare

Start with the service and Claude integration alternatives.
The page lists what each alternative would install,
what it stores,
its costs and the reasons for the suggested order.
Use **My picks** to collect preferences and copy them into chat.
Browsing an alternative leaves it unselected.

The screenshots collect the final frames from the [standalone recordings](recording/).

- [Walkthrough and installation](frames/walkthrough-and-installation.png)
- [Service lifecycle and Claude Code Mods](frames/service-and-claude-mods.png)
- [Runtime, storage and reach](frames/runtime-storage-and-reach.png)
- [Reading and filtering the journal](frames/reading-and-filtering-the-journal.png)
- [Journal posts and addressing](frames/journal-posts-and-addressing.png)
- [Recipients and notification timing](frames/recipients-and-notification-timing.png)
- [Notice contents, offline sessions, reading and retention](frames/notices-and-reading.png)

Native integrations share one wall per account per machine.
The owner chose Rust,
SQLite and continuous journal collection with a Bazel-style service.
The other screens preview the choices that follow.
The journal source,
filter,
copied fields,
retention,
notification rules and behavior after log rotation still need decisions.
So do delivery timing,
session identity,
conflicts,
retries and read state.

## Evidence and limits

[Prior art and host contracts](compare.html#sources) links to the passages checked in the browser.
Unix `wall` broadcasts to logged-in terminals.
`hcom` lists all four requested hosts,
but its untargeted send broadcasts.
Codex’s experimental board distinguishes silent appends from posts with notice requests.
MCP Agent Mail resolves project recipients at send time.
Pi Messenger demonstrates file-based registration and delivery.
These are precedents,
with no dependency selected or external program adopted.

The [existing session lookup](../../../package/agent-harness-shared/session-discovery/README.md)
can fall back to the newest mapping when it cannot find the caller.
That is insufficient evidence for addressing a specific peer.
The [Pi run driver](../../../package/pi-shared/subagent-driver/README.md#send-a-note-to-each-run-named)
distinguishes a published note from one Pi took.
Keep those states distinct when testing.

The [hardware watcher](../../../package/hardware-error/watch/src/journal-reader.ts#L402-L433)
illustrates bounded historical queries and live following.
Its [classification rules](../../../package/hardware-error/watch/README.md#L286-L296)
show how the journal can repeat a command.
The prototype treats a logged `@everyone` as text.
Only an explicit routing rule could request notifications for those entries.
The [overload record](../../decision/owner-answers-of-2026-12-25-on-the-overloaded-computer.md#L62-L67)
reports a unit pattern query that read 291 GB in two hours.
Use exact sources when probing.

The [Rust catalog](../../../rust-catalog.toml) and the
[SQLite decision](../../decision/music-player-sqlite-rusqlite.md) inform the dependency sketches.
The proposed Rust SQLite binding follows that decision if both Rust and SQLite are chosen.

## Prototype check at 2026-12-27T04:36:30-05:00

Codex wrote and checked the proposal.
The recordings landed in `8a5f435c99c`,
the HTML in `489474acbfa`,
and the dependency list in `1280023e89c`.
The owner had yet to select alternatives at that check.

- `asciinema convert --output-format txt` reproduced the expected text of all 44 recordings.
  A byte comparison matched every embedded recording to its file.
- `agent-browser` checked each final frame,
  midpoint seeking,
  the downloadable contents and the selection controls at 390 and 1366 CSS pixels,
  in dark and light modes respectively.
  Playback,
  keyboard pause,
  resume and speed changes worked in the walkthrough.
  The clipboard success and refusal paths used disposable substitutes.
- The sandbox queued no notice for a quiet post,
  three for `@claude @fern @p9`,
  one for `@moss @mist` with the unknown target reported,
  and none for Santa’s log quoting `@everyone`.
  The full roster received one notice each from overlapping group and direct mentions.
- Only field names from a local journal metadata probe were inspected.
  No real log messages appear in the examples.
  Live hooks,
  sessions,
  storage and journal ingestion remain untested.

## Service comparison at 2026-12-27T04:43:45-05:00

The owner chose the [runtime and enrollment model](../../decision/agent-wall.md).
Codex added service and mod recordings in `e48cc42a0d0` and updated [the page](compare.html) in `9dbef4dc5c3`.
The [original alternatives](compare.html?history=dependencies#native-hooks) remain available for reference.

The [lifecycle](compare.html#lazy-start) illustrates a single service per account,
started by a client,
reused across projects and replaced on version changes.
The [idle comparison](compare.html#clients-keep-alive) shows the difference between a last client leaving
and a journal subscription keeping the service active.
The [Claude comparison](compare.html#mod-listener) distinguishes a mod receiving a notice from waking a model.

The installed Claude Code 2.1.358 validator rejected a disposable mod importing `node:sqlite`.
It accepted a mod using the process API.
A Claude plugin test with a stub command and clock exercised plugin-attributed prompt submission.
No live agent received a notice.

The [shared Rust launcher](../../../package/starting-and-watching-programs/core-rust/README.md)
offers readiness checks and detached startup.
Its warning that the library is unfinished matters when deciding whether to depend on it.
The [Git wrapper](../../../package/git-policy/cli/Cargo.toml#L155) already uses the crate.

Codex checked the final frames and seeking in the current view at 390 and 1440 CSS pixels.
All 51 embedded recordings matched their standalone files.
The real Helium browser rendered the updated heading and first cast in a disposable profile.
One headless run printed `SharedImageManager::ProduceMemory` errors on standard error.
The same check with `--disable-gpu` rendered the page without those diagnostics.
No browser setting changed.

The next step is to settle service activity and the remaining integrations with the owner.
Review the resulting design with another model vendor before requesting confirmation.
No independent design review or implementation has taken place.
