# The hooks that wait by design, on 2026-12-04

**Unapproved and non-final.**
This page lists the hook commands this repository's Claude Code plugins register,
and the ones this workstation's Claude Code settings register,
that by design can wait longer than two of the watcher's intervals for something outside their own processes.
It changes none of them.
It is the list the session's determination asks the round that builds the ending to bring before the
ending is switched on
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"A hook run makes no progress when nothing of it moved across two of the watcher's own intervals",
"What it gives up").

Two intervals are 4,000 ms,
the watcher's own 2,000 ms one twice
(`INTERVAL_MS` in `src/constants.ts`).
A hook on this page is ended by the watcher's `end` mode,
after two intervals in which nothing of its process tree moved,
and is named by `report` mode after the same two intervals.

## The hook commands this repository's plugins register

Each plugin's manifest is its `.claude-plugin/plugin.json`,
and every command in all of them is `${CLAUDE_PLUGIN_ROOT}/bundle/node/index.mjs`,
so the manifest names the event and the handler decides what runs.

- `package/claude-code-plugin/bash-output-filter/.claude-plugin/plugin.json`:
  `SessionStart` for `startup`,
  and `PreToolUse` for `Bash`.
  It reads the hook input and answers a rewrite;
  it waits for nothing outside itself.
- `package/claude-code-plugin/claude-spawn/.claude-plugin/plugin.json`:
  `SessionStart`,
  `Stop`,
  `SessionEnd`,
  `PreToolUse`,
  `PostToolUse`,
  `PostToolUseFailure`.
  It reads and writes files of its own session;
  no wait outside its own processes.
- `package/claude-code-plugin/correction-reminder/.claude-plugin/plugin.json`:
  `UserPromptSubmit`.
  It rewrites the prompt text;
  no wait outside its own processes.
- `package/claude-code-plugin/cost-dismissal/.claude-plugin/plugin.json`:
  no hooks at all (its `hooks` table is empty,
  which is why the incident's hook is switched off).
- `package/claude-code-plugin/guardrail/.claude-plugin/plugin.json`:
  `PreToolUse`.
  It reads the transcript and answers a deny or an allow;
  the "poll" it knows about is a call it denies,
  not a wait of its own.
- `package/claude-code-plugin/prompt-time/.claude-plugin/plugin.json`:
  `UserPromptSubmit`.
  It prepends the time;
  no wait outside its own processes.
- `package/claude-code-plugin/research-agent/.claude-plugin/plugin.json`:
  no hooks at all.
- `package/claude-code-plugin/session-start-housekeeping/.claude-plugin/plugin.json`:
  `SessionStart` for `startup|resume`.
  It is the first of the two that wait by design,
  below.
- `package/claude-code-plugin/stop-reminder/.claude-plugin/plugin.json`:
  `Stop`.
  It is the second of the two that wait by design,
  below.
- `package/claude-code-plugin/terminal-title/.claude-plugin/plugin.json`:
  `PreToolUse`,
  `PostToolUse`,
  `SessionStart`,
  `SessionEnd`,
  `Stop`,
  `UserPromptSubmit`,
  `Notification`.
  It writes the terminal title;
  no wait outside its own processes.

## The hook commands this workstation's settings register

`/home/user/.claude/settings.json` holds two command hooks,
both of them the bash output filter's bundle:
`SessionStart` for `startup`,
and `PreToolUse` for `Bash`.
The checkout's `.claude/settings.local.json` holds four command hooks,
each a program under `node_modules/.bin`:
`SessionStart` for `startup|resume` runs `ccssh`,
`UserPromptSubmit` runs `cccr`,
`PreToolUse` runs `ccgr`,
and `Stop` runs `ccsr`.
The checkout's `.claude/settings.json` is an empty file and registers nothing.

Whether one of this repository's plugins is enabled is recorded outside those settings files,
and this page did not read it:
what the plugin manifests register is listed above whatever is installed.

## The hooks that wait by design

### `ccssh`, the session-start housekeeping hook

- Where it is registered on this workstation:
  `/home/user/.claude/settings.json` has no `ccssh` entry,
  and the checkout's `.claude/settings.local.json` registers it for `SessionStart` with the matcher `startup|resume`
  (the same event the plugin registers).
- The wait:
  `NOTICE_TIMEOUT_MS = 40_000` in
  `package/claude-code-plugin/source/src/handler/session-start-daily-update-notice.ts:36`,
  "Longest the status entry may take before the answer is dropped".
- What it waits for:
  the entry it runs,
  `package/monorepo-task/core-exec/src/daily-update-status.ts`,
  runs four other programs through `runBounded`,
  each bounded by `READ_TIMEOUT_MS = 10_000`
  (`package/monorepo-task/core-exec/src/daily-update-state.ts:53`):
  `systemd-analyze timespan`,
  two `systemctl --user` reads,
  and a `git log` over the checkout
  (`package/monorepo-task/core-exec/src/daily-update-state-reads.ts:110`,
  `:166`,
  `:176`,
  `:193`).
  A manager that takes minutes to answer,
  and a `git` waiting on a lock another program holds,
  are both "something outside its own processes":
  the hook's own counters move nothing while they stand.
- Whether `report` mode would have named it:
  yes,
  when one of those reads stands still for two intervals in a row.
  On 2026-11-15 a request to this machine's user manager took three minutes and five seconds while
  the manager was stopped,
  which is the shape that would be named.
  The two intervals are not the wait itself:
  the test needs two readings of the same set with the same counters,
  so a hook whose `systemctl` answers in a second and a half every time,
  or whose tree gains and loses a process between the two readings,
  is left alone.

### `ccsr`, the stop-reminder hook

On 2026-12-14 the shared judge moved to `package/claude-code-plugin/source/src/handler/stop-reminder/situation-judge.ts`.
The request uses `DECISIONS_ENDPOINT`,
`JUDGE_DEADLINE_MS` and `judgeEnabled`.
The five-second deadline and the environment switch stayed the same.
The measurements describe the original Luna calls.

- Where it is registered on this workstation:
  the checkout's `.claude/settings.local.json` registers it for `Stop`,
  as the plugin does.
- The wait:
  `LUNA_DEADLINE_MS = 5_000` in `package/claude-code-plugin/source/src/handler/stop-reminder/luna-situation.ts:94`,
  used as the abort deadline of the request at
  `package/claude-code-plugin/source/src/handler/stop-reminder/luna-situation.ts:636`.
- What it waits for:
  a network answer,
  an HTTP request to `https://api.llmgateway.io/v1/decisions`
  (`package/claude-code-plugin/source/src/handler/stop-reminder/luna-situation.ts:35`),
  made when `MONOCHROMATIC_STOP_LUNA` is not one of the values that turn it off,
  which is what `lunaEnabled` decides
  (`package/claude-code-plugin/source/src/handler/stop-reminder/luna-situation.ts:78`),
  and a key is there.
  Neither settings file this page read sets `MONOCHROMATIC_STOP_LUNA`,
  so the check is on by its own default.
- Whether `report` mode would have named it:
  yes,
  for an answer that keeps the run still across two whole intervals,
  which is four seconds of the five the deadline allows.
  Its own comment records requests of 1.2 to 2.1 seconds and a median of 413 ms,
  so most answers would not be named;
  an answer near the 5,000 ms deadline would,
  and a wait of five seconds is the only one here that can reach the test at all.

## Says what was searched, and what the settings hold

- Plugin manifests:
  `rg --files --hidden package/claude-code-plugin package/pi-plugin --glob 'plugin.json'`,
  ten manifest files,
  every `hooks` table read whole.
  The Pi plugins (`package/pi-plugin/`) register handlers in Pi and no Claude Code hook,
  so they have no place on this page.
- This workstation's Claude Code settings:
  `~/.claude/settings.json` (two command hooks,
  both the bash output filter),
  `~/.claude/settings.local.json` (absent),
  the checkout's `.claude/settings.json` (an empty file,
  0 bytes),
  and the checkout's `.claude/settings.local.json` (four command hooks:
  `ccssh`,
  `cccr`,
  `ccgr`,
  `ccsr`).
  Only their hook entries were read;
  of the `env` blocks only the key names were printed,
  never a value.
- Each handler's own source was read for a wait:
  `rg` over `package/claude-code-plugin/source/src/handler`
  for `fetch(`,
  `execFile`,
  `spawn(`,
  a deadline constant,
  and a lock,
  and what named a wait was followed to the line that takes it.
