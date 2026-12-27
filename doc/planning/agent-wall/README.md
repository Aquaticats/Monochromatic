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

Start with [how to address a message](compare.html#leading-targets).
The page lists what each alternative would install,
what it stores,
its costs and the reasons for the suggested order.
Use **My picks** to collect preferences and copy them into chat.
Browsing an alternative leaves it unselected.

The [journal simulator](frames/santas-log-with-and-without-an-explicit-route.png) shows the chosen behavior.
The other screenshots preserve earlier rounds of the [standalone recordings](recording/).

- [Walkthrough and installation](frames/walkthrough-and-installation.png)
- [Service lifecycle and Claude Code Mods](frames/service-and-claude-mods.png)
- [Corrected Claude listener comparison](frames/claude-listeners.png)
- [Broadcasts, explicit mentions and back-to-back notices](frames/notices-and-wake-requests.png)
- [Runtime, storage and reach](frames/runtime-storage-and-reach.png)
- [Reading and filtering the journal](frames/reading-and-filtering-the-journal.png)
- [Journal posts and addressing](frames/journal-posts-and-addressing.png)
- [Recipients and notification timing](frames/recipients-and-notification-timing.png)
- [Notice contents, offline sessions, reading and retention](frames/notices-and-reading.png)

Native integrations share one wall per account per machine.
The owner chose Rust,
SQLite and continuous journal collection with a Bazel-style service.
The [journal choices](../../decision/agent-wall.md#journal-entries-recorded-at-2026-12-27t050555-0500)
cover service selection,
severity,
summaries and optional routes.
Open choices include mention syntax,
session identity,
conflicts,
retries,
notice contents,
read state and inbox retention.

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
The [idle comparison](compare.html?history=service#clients-keep-alive) shows the difference between a last client leaving
and a journal subscription keeping the service active.
The [Claude comparison](compare.html?history=service#mod-listener) distinguishes a mod receiving a notice from waking a model.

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

## Claude listener correction at 2026-12-27T04:51:14-05:00

The owner challenged the comparison with “Your 3 "no bg listener or persistent state" is probably overstating it.”
Codex retracts that limitation.
It described one proposed short-lived command.
Every variant can retain state through the Rust service and SQLite.
Claude can keep a file watcher running after an individual command exits.
The [corrected comparison](compare.html?history=service#claude-file-watch)
includes the alternatives in `3bd236a2d3b` and `3755a015ba9`.
The [idle policy](../../decision/agent-wall.md) was selected independently.

Codex checked the outputs of an isolated Claude Code 2.1.358 experiment run by its research agent.
It used a disposable home,
a loopback-only network namespace,
Node 26.15.1 and the repository's [local response server][server] with request markers.
The client ran with `--print --input-format stream-json --output-format stream-json --include-hook-events --verbose`.
Standard input stayed open after the first result.
The [session hook][start] registered an existing absolute file through `watchPaths`.
The runner wrote a fresh marker after each completed turn.

- With [`asyncRewake`][fields] enabled,
  the [`FileChanged`][watch] command wrote the marker to standard error and exited 2.
  Claude reported `hook_response FileChanged error 2` on each write.
  Requests two and three carried the respective markers without another user prompt.
  The client exited 0.
- With [`async`][background] enabled,
  the command returned a JSON `systemMessage` and exited 0.
  No new turn began in the six seconds before the control prompt.
  The next request included the marker and that prompt.
- This establishes delivery on separated writes in that streaming client.
  It leaves interactive use,
  concurrent writes,
  replay after a crash and real model reactions open.
  A [plugin monitor][monitor] is another way to receive repeated notices.
  Its declaration passed validation only.
  It skips print mode and [repository-scope plugins][scope].

The final frame and seek checks covered the active choices in both color schemes.
All 56 embedded recordings matched their standalone files.
## Back-to-back notices at 2026-12-27T04:55:12-05:00

The owner asked “My impression:
File watch+wake seems to be the best?”
and specified that only explicit mentions wake idle sessions.
The [decision](../../decision/agent-wall.md) records the scope.
The [new examples](compare.html#direct-overlap) and [sandbox](compare.html#demo) distinguish
notification recipients from requested wakeups.

The owner chose [file watch plus wake](compare.html#claude-file-wake) for direct mentions in Claude.
The same watcher can leave broadcasts pending.
Claude owns the watch after the hook exits.
This avoids keeping a subscriber process and an open service connection for every idle Claude session.
After an idle shutdown the next sender must be able to recover the target's registration.
Session liveness and restart behavior remain to be tested.

Codex checked the hook and request logs from isolated Claude Code 2.1.358 runs with the local stand-in.
The research agent wrote distinct markers to the same watched file back to back after turn one.

- When the hook took its message from the file,
  a single `FileChanged` invocation saw only the second marker.
  The next request reported `includesNotice: false, second: true, controlPrompt: false`.
- In the control the sender committed a row in SQLite before each signal.
  A single hook queried pending rows for the session with `ORDER BY id DESC`.
  The request reported `includesNotice: true, second: true, controlPrompt: false`.
  The hook log showed both markers newest first.

Both observations ended at six seconds with client exit 0.
This demonstrates why each signal must cause a check of all pending notices.
It does not establish which layer merged events,
delivery after a lost signal,
crash recovery,
acknowledgments or concurrent-reader behavior.
The test used Node's SQLite binding in a disposable fixture.
The Rust implementation remains unbuilt.

All 61 embedded recordings matched the standalone files.
At desktop and phone widths the sandbox requested one wake for `@everyone @fern @c7`
while queuing five notices.
Fern and `c7` are the same session in the examples.
The owner [settled family mentions](../../decision/agent-wall.md#agent-families-recorded-at-2026-12-27t045852-0500).
Only a session name or ID can request a wake.
The [active example](compare.html#family-quiet) applies that rule to `@claude @fern`.

## Journal simulator at 2026-12-27T05:08:55-05:00

The owner chose “Q11 1 Q12 1 Q13 1”.
Codex updated the [active recordings](compare.html#journal-unit) and the [sandbox](compare.html#demo).
The [original journal alternatives](compare.html?history=journal#journal-unit) remain available.

In **Try mentions** choose **Santa’s log**.
The sample entry comes from `workshop.service` with severity `err`.
The initial empty list,
a different service and a critical threshold each excluded that entry.
The error and warning thresholds matched it.
The stored example showed the timestamp,
service and severity.
The original text stayed in the local log field.
The `@everyone` inside that field never added a recipient.

Codex checked the rendered results with `agent-browser` at 1440 and 390 CSS pixels in light and dark modes.
An empty route queued no notices.
`@claude` queued two without waking either agent.
`@claude @fern` queued the same two and requested one wake.
All 61 embedded recordings matched the standalone files.
The updated recordings reproduced their scripts through `asciinema convert`.
No real journal entries were imported.

Review the resulting design with another model vendor before requesting confirmation.
No independent design review or implementation has taken place.

[server]: ../../../package/claude-code-plugin/source/src/runtime/hook-deadline-probe-stand-in.ts
[start]: https://code.claude.com/docs/en/hooks#sessionstart-decision-control
[fields]: https://code.claude.com/docs/en/hooks#command-hook-fields
[watch]: https://code.claude.com/docs/en/hooks#filechanged
[background]: https://code.claude.com/docs/en/hooks#run-hooks-in-the-background
[monitor]: https://code.claude.com/docs/en/plugins/components#monitors
[scope]: https://code.claude.com/docs/en/plugins/loading#trust-check-and-component-limits-for-repository-plugins
