# The shared stop reminder in Codex and Claude Code

## Owner choices, 2026-12-14T05:55:53-05:00

The owner authorized implementation after the design interview.
Codex implemented the change and ran the checks in this record.
This report cites no owner acceptance,
rejection or requested edits for this record.
See the [additional questions](../../package/claude-code-plugin/stop-reminder/doc/additional-stop-questions.md)
for the subsequent policy on actionable work and quoted waits.
Ongoing [Codex maintenance](../../.out-of-scope/codex-harness.md) is outside the request.

- Use one [`ccsr` hook](../../package/claude-code-plugin/stop-reminder/README.md) and one policy.
  The host-specific readers supply facts to the same detectors,
  Gateway Decisions client,
  decision thresholds and fallback.
- Install a synchronous `Stop` command in every local Codex project through the user configuration.
  Keep the asynchronous cost observer and the shell resource hooks.
- A reported background wait can end if the host cannot verify that work is running.
  This avoids interrupting real waits.
  A finished build may go unchecked if nothing resumes the session.
- Read to the start of the turn in bounded chunks.
  Recover earlier reminders and progress across long tool results.
  Release a retry without reliable history.
  Reset progress on new human input.
- With a missing key or failed request,
  require evidence of pending work to force a pass.
  A completed report with no tasks can finish.
  So can “I’ll run the tests next” when the fallback has no evidence.
  The owner chose that tradeoff over an extra phrase detector.
  Independent wording reminders still apply.
- Send a system notification for a missing key once per host session.
  Record successful delivery under a hash of the host and session ID.
  Retry a failed delivery at the next affected stop.
  Keep ordinary warnings for failed requests with a configured key.
- Prefer asynchronous Codex questions.
  Recognize synchronous questions as well and avoid asking again while a question is open or unanswered.

## Evidence behind the design

The original command in `.claude/settings.local.json` ran the workspace's `ccsr`
with `MONOCHROMATIC_STOP_AUTO_CONTINUE=on`.
The existing user-level Codex observer ran asynchronously.
It collected data but could not continue a turn.
Merely pointing a synchronous hook at the old bundle repeated a hedge reminder,
tried to read a null path and directed Codex to Claude's question tool.
The [historical reproduction][history] also covers the prior fallback and lost retry limits.

Codex checked `openai/codex` at `rust-v0.177.4` and exercised the installed host.
In `codex-rs/hooks/src/events/stop.rs`,
`StopCommandInput` includes the turn ID and a continuation flag.
The transcript and final message can be null.
There is no running-task list.
The `hook_permission_mode` function in `codex-rs/core/src/hook_runtime.rs` derives the mode from approvals.
Both a Plan and a default turn supplied `bypassPermissions` in the probe.

A Pi investigation mapped the previous Claude-only assumptions.
Claude Sonnet 5.5 reviewed the design and the amended fallback.
The resulting implementation distinguishes unknown job state from a confirmed empty list,
records the host in verdicts and treats missing keys separately from transport failures.
A DeepSeek implementation review through Pi raised the old tail helper and preservation of queued notifications.
Codex removed the obsolete helper and reproduced and fixed the queue case.
A real tool result or removal still cancels a queued completion.

## Installation checked at 2026-12-14T06:24:55-05:00

Codex first tested the change in a disposable configuration home.
It then appended a single synchronous handler to `~/.codex/hooks.json`.
It defaults automatic continuation to `on` while honoring a nonempty environment override,
and invokes Node.js on the same checked-in bundle as Claude.
The app server returned the declaration hash via `hooks/list`.
A version-checked `config/batchWrite` added the corresponding trust entry to `~/.codex/config.toml`.

A fresh app server reported six enabled and trusted handlers in this repository and an unrelated directory.
That directory check covered the saved settings.
It missed an [already running thread][activation] that ended without a synchronous hook event.
For a loaded conversation check the command with `hooks/list` and its `threadId`.
The original five entries retained their hashes.
After removing the new declaration and trust record from an in-memory comparison,
the parsed JSON and TOML matched the original files.
Both files retained mode `0600`.
The installation is local to this Codex home.
Other machines need [their own registration][setup].
A future build of this checkout changes the shared executable.

## Host checks and limits

Codex used private homes and loopback model fixtures for the host checks.
No live conversation was replayed to a provider.

- Codex 0.177.4 completed a clean report,
  blocked “This probably works.”
  It accepted the same hedge on retry.
  The original bundle had blocked both copies.
  Default,
  Plan,
  legacy and ephemeral app-server sessions exercised this sequence.
  Both saved and ephemeral `codex exec` sessions sent one continuation when the two installed
  `Stop` declarations ran together in an isolated profile.
- The app server emitted the assistant message before `hook/completed`.
  A block resumes the same turn and cannot retract that message.
  The `task_started` row carries `collaboration_mode_kind`.
  Paginated histories contain both a structured `HookPrompt` and its XML user-role copy.
  Legacy history retained the XML form.
  Neither copy is human input.
- With the local model catalog Codex delivered `request_user_input_async` as an asynchronous assistant message.
  The hook did not request the same question again.
  The test client answered or dismissed a synchronous question both directly and through Code Mode.
  A successful direct `update_plan` recorded its arguments and a matching `Plan updated` result.
- Claude Code 2.1.346 against a local Messages fixture accepted the same hedge after one reminder.
  Its SDK prompt had matching `promptId` and `turnPromptId` with `rowSource` of `local`.
  Feedback carried `rowSource` of `hook`.
  A completed answer without a key or task list used one model request.
- The real `notify-send 0.8.9` ran against the repository's private notification recorder.
  After a positive control it recorded two notices for three missing-key stops across two sessions.
  The test checked that the reply was absent from the desktop payload.
  A failing recorder fixture verified retry after failed delivery.

### Live Luna probes

These observations describe the original deployment.
On 2026-12-14T07:14:43-05:00 the shared hook switched to `typesafe/jev`.
The [paired comparison](../../package/claude-code-plugin/stop-reminder/doc/jev-comparison.md)
records the new prompt and checks in both hosts.

Only synthetic text was submitted.
The configured judge released a closed report and a background wait.
With the installed command in an isolated Codex app server,
a reply listing an unfixed test and other actionable work scored `leaves_open_work` at 0.88.
The hook blocked it and the host sent the next request with the continuation.

The judge also allowed two announcements.
The short reply was “I will run the unit tests next.”
Its highest label was `waits_on_user` at 0.37.
For a longer message announcing tests and repairs the highest label was `announces_own_next_step` at 0.58.
Neither met the existing 0.60 cutoff or 0.90 combined rule.
The sample demonstrates that delivery works and classification can miss unfinished work.
It does not measure a false-negative rate.
Thresholds were left intact.

Without an available judgment there is no wait label.
A recorded pending task can therefore prompt a pass even when the reply describes a wait.
A Codex checklist must be visible in the current turn.
The hook cannot infer one from arbitrary JavaScript or recover an unprinted answer map.
An ephemeral first stop gets local wording checks only because no transcript establishes its mode.
Per-read size is bounded.
Long turns can still require many reads and an individual record may span multiple chunks.

## Regression checks, 2026-12-14T06:42:41-05:00

Codex ran both package type checks,
the full source unit task and the hook's `buildAndTest` task.
The built command also passed a separate probe with a 12 MB tool result in Claude history,
Codex structured history with the XML copy and Codex legacy history.
A limit of one released the retry in all three formats.
A limit of two allowed another block after tool use.
A repeated hedge released while a different question still blocked.

Source Oxlint passed.
Hook package lint caught [a TypeScript analyzer crash][ts-panic] twice at `dirty/syncmap.go:128`.
A separate run with `GOMAXPROCS=1 OXLINT_THREADS=1` checked all seven files and had no findings.
The semantic bridge reported `project-not-found` only for the unchanged `task.ts`.
The serial run does not establish a fix for the analyzer.

Codex rendered all changed documents with Pandoc and checked local links and headings.
It exercised both rendered setup commands and the installed Codex command with disposable homes.
The installed command honored `MONOCHROMATIC_STOP_AUTO_CONTINUE=off` and kept wording reminders.
The Markdown task continued past an unrelated [Rust lint driver build failure][dylint].

[dylint]: ../troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md
[ts-panic]: ../troubleshooting/typescript-7-config-registry-nil-panic.md

[history]: ../troubleshooting/stop-reminder-decisions-with-incomplete-turn-history.md
[setup]: ../../package/claude-code-plugin/stop-reminder/README.md#setup
[activation]: ../troubleshooting/codex-stop-hook-in-an-already-running-thread.md
