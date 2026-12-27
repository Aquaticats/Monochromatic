# A wall for agents

Open [the offline comparison](compare.html) in a browser.
Each simulated terminal opens on the last frame.
Use **Play** to see the sequence,
**Save .cast** for a standalone recording,
or **Try mentions** to change the recipients.
The [implemented command](../../../package/agent-wall/cli/README.md) is `aw`.
The page neither runs shell commands nor connects to agents.

## What the owner requested

A plain send adds a post to the inbox,
newest first.
Mentions add notifications.
`@everyone` targets the other participating sessions,
`@claude` targets the other Claude sessions,
and the same rule covers `@agy`,
`@codex` and `@pi`.
A session name or ID targets that session.
Targets stack.
Only direct mentions by name or ID request a wake.
The sender never gets a notice or a wake,
even when named directly.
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

Start with [the sender examples](compare.html#sender-and-groups).
In [Try mentions](compare.html#demo) choose **Skip the sender**.
Change the sending session without changing the recipients to check that only that session is excluded.
Use **Review notes** to mark examples and copy comments into chat.
The archived [messaging choices](compare.html?history=messages#self-excluded)
and [recovery choices](compare.html?history=recovery#unverified-store) keep the alternatives available.

The [journal simulator](frames/santas-log-with-and-without-an-explicit-route.png) shows the chosen behavior.
The current sender and recovery examples are available as screenshots.

- [Sending as Fern](frames/sending-session-example.png)
- [Sender in groups and direct mentions](frames/when-the-sender-is-among-the-targets.png)
- [Recovery choices](frames/recovery-after-interruption-or-idle-exit.png)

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
The [messaging decisions](../../decision/agent-wall.md#sending-and-reading-recorded-at-2026-12-27t051517-0500)
cover leading targets,
partial delivery,
sender exclusion,
fixed notices,
live recipients,
on-demand reading and manual clearing.
The [recovery decisions](../../decision/agent-wall.md#recovery-recorded-at-2026-12-27t052113-0500)
keep unverifiable sends quiet,
retry interrupted direct wakes once and suppress journal catch-up notices.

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
At that stage the Rust implementation had not been built.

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

## Independent review and sender checks at 2026-12-27T05:21:13-05:00

Codex recorded the owner's answer about Discord semantics in `9400478ee9a`.
The [Discord mention controls][discord] describe notification targets.
They did not settle the explicit self-mention case.
The project follows the owner's “don't notify yourself” for every match.
[hcom][hcom] also excludes the sender for both broadcasts and mentions.

Claude Sonnet 5.6 reviewed the design in a separate session without tools.
It reasoned from a design brief and did not test the software.
Codex weighed its findings and incorporated the following into the implementation proposal.

- **Verify the sender**.
  An agent launched by another agent can inherit its parent's environment.
  Treat that environment as a hint.
  Verify the nearest registered process and its lifetime against the local connection.
  Use an integration-supplied session identifier when several sessions share a process.
  If an agent sender remains uncertain,
  save the post,
  withhold notices and report the problem.
  Distinguish an ordinary shell from an agent whose identity cannot be verified.
- **Separate registration from a connection**.
  Preserve registrations across service restarts,
  then verify the same running session before dispatch.
  A process ID alone can be reused.
  Bind a pending delivery to the specific run.
  A resumed session can read history but must not inherit a stale wake request.
  An open terminal or a signal file alone is insufficient.
  The service checks whether the registered agent process is still alive between hook calls.
- **Claim notices atomically**.
  Create one notice per post and live recipient,
  preserving the strongest direct match.
  Commit before signaling and check the queue after installing a watch.
  A tool hook racing the file hook must not also issue the same wake.
  Apply the agreed single retry only after interrupted delivery with an uncertain outcome.
- **Check startup from actual clients**.
  Close inherited pipes.
  Have one server own the account socket.
  Exercise concurrent launches,
  startup without a service manager,
  sandbox restrictions and exit of the first caller.
  A transient scope may isolate the server where available.
- **Make partial delivery unmistakable**.
  Print the existing post ID and the command for retrying just missed notices.
  Distinguish failure before storage from delivery warnings after storage.
  Keep the original sender excluded on retry.
- **Verify the journal bookmark**.
  Check whether the saved entry is still present before claiming continuous coverage.
  Commit each summary and the new cursor together.
  Report a gap and keep recovered entries quiet.

The [new sender examples](compare.html#sender-and-peer) landed in `110b80e487b`.
Codex exercised the simulator in light and dark modes with 12 combinations of senders and recipients.
With Fern sending to `@claude @fern @c7 @moss @p9`,
Ash received a notice,
Moss received one wake request and Fern received neither.
With Fern sending to `@fern @c7`,
the post remained in the inbox and nobody received a notice.
This verifies the simulation.
The real host integrations still need to prove how they identify the sender.

## Native wake evidence at 2026-12-27T05:21:42-05:00

The Codex research runs used local stand-ins and disposable state.
They did not change live agent settings.

- **Codex 0.180.0**.
  A second client of a disposable local app server found an idle loaded thread through its Unix socket.
  A `turn/start` with empty `input` and a `toolOutput` of kind `toolResult`
  delivered the fixed notice as `agent_wall.notice` to the loopback model.
  The owning client saw `turn/started` and `turn/completed`.
  No global wake feature was required.
  This depends on reaching the server that owns the thread.
  A private server or intervening turn can change the result.
- **Antigravity CLI 1.6.1**.
  `agy agentapi send-message --help` describes agent messages.
  A disposable shell without agent context reported `ANTIGRAVITY_LS_ADDRESS is not set`.
  In isolated headless probes the session,
  before-model and stop hooks received conversation IDs without that address.
  A [background tool][agy-background] is worth testing separately.
  An ordinary idle CLI wake remains unverified.
- **Claude Code**.
  The [file wake tests](#back-to-back-notices-at-2026-12-27t045512-0500) exercised a streaming client.
  Check interactive sessions,
  registration changes and interrupted claims in the real adapter.
- **Pi**.
  The [extension API][pi-message] supports an explicit turn request on direct mentions.
  Verify a real extension in busy and idle sessions.

The proposed fallback for an unavailable wake is to retain the notice for the next supported event
and tell the sender that the recipient has not been woken.
Do not submit a message as a human or imply that queueing proves delivery.
That was the state before implementation.
The [Rust CLI and host adapters](../../../package/agent-wall/cli/README.md)
now implement the [confirmed choices](../../decision/agent-wall.md).
No live installation was performed.

## Isolated verification at 2026-12-27T06:05:42-05:00

The owner confirmed the design and required fresh clients,
local mock providers and isolation for all testing.
Codex implemented the [Rust service and adapters](../../../package/agent-wall/cli/README.md) in `892ef49e657`
and checked the packaged build through `901f1e07961`.
The [container build](../../../package/agent-wall/cli/Containerfile) fetched public dependencies.
The test runs used disposable homes inside Podman with only loopback,
no host mounts and synthetic provider settings.
No real agent sessions,
credentials or host journal data were used.

The [type check](../../../package/agent-wall/cli/BUILD) passed through
`pants --no-pantsd export-codegen //package/agent-wall/cli:lint.types`.
The isolated release build passed Rust formatting,
Clippy with warnings denied and `cargo nextest run --offline --locked` with 23 passed and none skipped.
The [CLI tests](../../../package/agent-wall/cli/tests/cli.rs) include sender exclusion,
inherited session hints,
ambiguous names,
overlapping targets,
concurrent startup and racing delivery claims.
The sender checks use disposable process trees.
The host checks use an independent sender.

Codex unpacked the Linux archive in a separate container,
put its `bin` directory first on `PATH` and ran the client fixtures against the extracted files.
No `AW_CODEX_WAKE` override was present.
All host checks passed against their own loopback model servers.

- [Claude Code 2.1.358](../../../package/agent-wall/cli/hosts/claude/test.ts) kept a family notice until a prompt.
  A direct mention started an idle turn through the file watcher.
  Local plugin validation passed.
  The separate directory check warned `ICON_MISSING`.
- [Pi 1.12.0](../../../package/agent-wall/cli/hosts/pi/test.ts) received a quiet group notice,
  woke on a direct mention,
  accepted a notice during work and unregistered.
- [Codex 0.180.0](../../../package/agent-wall/cli/hosts/codex/test.ts) received a group reference on a prompt.
  The owning app server accepted a direct wake as a tool result over its Unix socket.
- [Antigravity CLI 1.6.4](../../../package/agent-wall/cli/hosts/agy/test.ts) received both references on the next call.
  This exercised the `--no-server` streaming client.
  Immediate idle wake remains unavailable in this adapter.

These checks observe model requests through the clients' streaming,
RPC or app server interfaces.
They do not verify interactive terminal rendering,
real provider behavior or a plugin directory submission.

The [idle timer test](../../../package/agent-wall/cli/src/service.rs) failed when only requests reset the timer.
It now advances a supplied clock through a silent session and a missed shutdown hook.
The service stays up while the registered process is live,
then gives the account the full three hours after the last departure.

The [journal tests](../../../package/agent-wall/cli/src/journal/tests.rs) cover a missing bookmark,
rollback,
filtering and duplicate cursors.
Codex also used `systemd-journal-remote` to create a disposable journal for systemd 263 inside Podman.
The fixture used fictional boot IDs and `sleigh.service`.
The original follower omitted entries from another boot.
Adding `--boot=all` in `e3f55017e7d` let the follower recover the old entry without a notice.
The next live entry queued one wake request for the configured `@kite` route.
`aw journal show 2` returned “Santa @everyone filed the new incident”.
The inbox contained only summary fields.
The literal `@everyone` never broadened the route.
Another restart retained the same post IDs without duplicates.

## README recordings and release preparation at 2026-12-27T07:40:38-05:00

The owner asked “And release and asciinema recordings in the README?”
The local archive and a link to one file left out a release page,
its workflow and playable examples.
Codex added the [release workflow](../../../.github/workflows/agent-wall-release.yml) in `ede223c1bd5`
and the [README recordings](../../../package/agent-wall/cli/README.md) in `ec17e39df10`.
The workflow publishes the complete Linux x86_64 bundle,
including the host adapters and the module used for Codex wakes.
This does not publish a package to crates.io.
Publication uses a separate job after the offline tests have passed on the packaged executable and adapters.

Codex recorded the alpha executable with the repository's recorder and asciinema 3.2.1 in the isolated client lab.
The lab used the recorder image's tools and staged the scenario files in its own filesystem.
The cast header identifies the image supplying the recording tools.
The journal fixture waits for its fictional service's first summary before showing the prompt.
An initial attempt read the inbox before the follower had seen the entry.
Each recording passed the privacy scan and matched a second run under the recorder's comparison masks.
`asg` 2.1.0 rendered the animated and still previews using the repository themes.
Codex checked the browser's image selections for both color schemes and motion preferences,
then loaded the GitHub README and played each recording in the public player using a disposable browser.
The [simulation gallery](compare.html) remains a separate record of the design alternatives.

## Release check recovery at 2026-12-27T08:03:00-05:00

Codex stopped [the first run](https://github.com/Aquaticats/Monochromatic/actions/runs/52109394012)
while the archive tests were still active.
No publication ran.
The log showed 23 Rust passes including ten cases taking about the full 60 second lifetime of a fixture process.
The Codex test reported failure after 416 ms and the process remained open without printing the assertion.
A separate local run reported `spawnSync node ETIMEDOUT` at the Codex test.
The evidence does not establish a shared cause.

Codex changed the Rust fixtures to exit when the parent closes its pipe.
The Node runner starts each host test directly in its own process,
reports results as TAP and registers Codex cleanup as soon as each resource exists.
The release job uses Docker with an init process on the GitHub runner.
The type check and archive export are separate steps.
The test step has an outer deadline in case child cleanup itself stalls.
Codex committed these changes in `8b522fb6111`.
The local Podman check reported 23 Rust passes in 0.399 seconds and every host test passed on the extracted archive.

## Published alpha checked at 2026-12-27T08:10:33-05:00

Codex dispatched [the release run](https://github.com/Aquaticats/Monochromatic/actions/runs/52112525079).
GitHub Actions published [the first alpha][alpha] at commit `dcfba3ff24a`.
It ran 23 Rust tests with 23 passes and no skips,
then verified the extracted adapters against separate local providers.
The client versions were Claude Code 2.1.358,
Pi 1.12.0,
Codex 0.180.0 and Antigravity CLI 1.6.4.
The workflow attested the archive before publishing it together with `SHA256SUMS`.

Codex downloaded the public assets anonymously and checked them again inside a container with only loopback.
The archive measured 2069296 bytes.
Its SHA-256 matched the published file and GitHub's release metadata.
The extracted executable reported `aw 0.1.0-alpha.1`.
Its highest glibc symbol version was `GLIBC_2.39`.
The empty test account stored “The sleigh is ready” with zero notices.
`aw read` returned that message and `aw journal status` reported no configured sources.
The archive contained the adapters,
the Codex helper's `ws` module and all three recordings.
The owner has not reviewed this alpha.

[alpha]: https://github.com/Aquaticats/Monochromatic/releases/tag/agent-wall-v0.1.0-alpha.1

[server]: ../../../package/claude-code-plugin/source/src/runtime/hook-deadline-probe-stand-in.ts
[start]: https://code.claude.com/docs/en/hooks#sessionstart-decision-control
[fields]: https://code.claude.com/docs/en/hooks#command-hook-fields
[watch]: https://code.claude.com/docs/en/hooks#filechanged
[background]: https://code.claude.com/docs/en/hooks#run-hooks-in-the-background
[monitor]: https://code.claude.com/docs/en/plugins/components#monitors
[scope]: https://code.claude.com/docs/en/plugins/loading#trust-check-and-component-limits-for-repository-plugins
[discord]: https://github.com/discord/discord-api-docs/blob/main/developers/resources/message.mdx?plain=1#L751-L767
[hcom]: https://github.com/aannoo/hcom/blob/main/src/messages.rs#L460-L486
[agy-background]: https://antigravity.google/docs/mcp/#mcp-configuration-structure
[pi-message]: https://github.com/earendil-works/pi/blob/v1.12.0/packages/coding-agent/docs/extensions.md?plain=1#L1627-L1649
