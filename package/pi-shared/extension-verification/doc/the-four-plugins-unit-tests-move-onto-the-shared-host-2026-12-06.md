# The four plugins' unit tests move onto the shared host

Unapproved and non-final.
The work is on branch
`refactor/pi-shared-subagent-driver-issue-621s-line-8-the-plugins-unit-test-fakes-use-the-shared-host`,
and the repository's owner declares completion.

This page answers the question the report of 2026-12-06 left open:
whether the fake host a plugin's unit test reads should also come from this package.
It records what each of the four clusters that report named needed,
what this package gained,
what replaced each cluster's members,
and the one `mise run slopo:analyze` that shows no cluster whose units are two plugins' fake-host members.

## What the round was asked

Issue 621's eighth criterion,
quoted from the issue as GitHub holds it:

> A re-run of `mise run slopo:analyze` reports no cluster whose units are two plugins' fake-host members.

The report of 2026-12-06 answered it **no**:
four clusters had,
as their units,
members of two plugins' hand-written fake Pi APIs,
and all four units sat in the plugins' own unit-test fixtures,
which issue 621's earlier rounds had replaced only in the verifications.
That report names each cluster's members with file and line:
[the report of 2026-12-06 still pairs two plugins' fake hosts](the-slopo-report-of-2026-12-06-still-pairs-two-plugins-fake-hosts.md).

## What each cluster's members needed, and what the host already answered

The four fixtures drove three things of the remote interface that their cases assert:
the registrations the factory made,
the handler registered for an event,
and,
in `spawn`'s case,
the message the extension sent.
Everything else in the hand-written fakes was inert:
`getFlag`,
`getSessionName`,
`setLabel`,
`exec`,
`getActiveTools`,
`setActiveTools`,
`getCommands`,
`setModel`,
`getThinkingLevel`,
`setThinkingLevel`,
`registerProvider` and `unregisterProvider` were members no case called,
which is why the two `exec` copies and the two `registerTool` copies that
`55452bb92cf6` and `374751ad7603` paired could go with the fakes whole.

What `createFakeExtensionHost()` already answered,
read in `src/fake-extension-host.ts` and `src/what-a-plugin-states-about-its-host.ts`:

- the registration names,
  through `registrations()`,
  in the same words the fakes compared (`event:<event>`,
  `tool:<name>`);
- one event's handler,
  through `handlerFor()`,
  and every handler of an event,
  through `handlersFor()`;
- the tool definitions,
  through `tools()`;
- `exec`,
  answering a completed empty result;

What it did not answer is the message `spawn`'s case asserts:
`sentMessages()` kept the custom type alone,
so a case could not read the content it delivered or whether Pi would show it.
`spawn`'s own fake kept `{ message, options }` whole,
and the case at `package/pi-plugin/spawn/src/index.unit.test.ts:250` to `:256` reads all three of `customType`,
`content` and `display`.

## What this package gained, and why it belongs here

`SentMessage['message']` now keeps what Pi was given:
the custom type,
the content,
the display flag and the details,
beside the options the extension queued it with
(`src/recorded-call.ts`).
The member records the message object it was handed rather than rebuilding one
(`src/the-members-that-register-something.ts`).

It belongs here because it is a recording surface of the fake host,
not a plugin's decision:
four verifications and one unit test read `sendMessage` calls of their own extensions,
and a record that drops the content makes every one of them read the call arguments by hand instead.
`sentMessages()` is documented as the messages the extension sent
(`src/what-a-plugin-states-about-its-host.ts`),
and the old record kept only each message's custom type.

Its case is
`keeps the content, the display flag and the details of a sent message, so a plugin test can assert what it delivered`
in `src/fake-extension-host.unit.test.ts`,
and the older case `records a sent message, keeps its options and calls the sendMessage spy the caller passed`
now expects the whole message too.
With the widening taken out of both source files,
`mise run //package/pi-shared/extension-verification:test:unit` exited 1 and failed the new case by its own name,
`AssertionError: expected undefined to equal 'child result'`;
the removal was never committed,
and the log is the round's `keep/shared-new-case-red-by-planted-removal.log`.

## What replaced each cluster

Every fixture now calls `createFakeExtensionHost()` and reads the host's own recordings;
the fixture file keeps only what its own cases need,
the events Pi delivers and the extension context a handler is driven with.

### `e9bc3353c26f`: the two whole fake APIs

- `package/pi-plugin/spawn/src/test-fixtures.ts` lost its `fakePiApi()`.
  The cases call the shared host at `package/pi-plugin/spawn/src/index.unit.test.ts:119`,
  `:145`,
  `:190`,
  `:209` and `:241`,
  read a handler at `:148`,
  `:165`,
  `:193` and `:212`,
  and read the sent message at `:250`.
  The file went from 515 lines to 212.
- `package/pi-plugin/current-time-context/src/test-support.ts` lost its `fakePiApi()`.
  The cases call the shared host at `package/pi-plugin/current-time-context/src/index.unit.test.ts:36` and `:45`,
  and read the handler at `:48`.
  The file went from 252 lines to 85.

### `25408171fbca`: the two narrower fake APIs

- `package/pi-plugin/agent-settled-notification/src/test-fixtures.ts` lost
  `createFakePiHarness()` and `getOnlyHandler()`.
  The registration case now reads `registrations()` at
  `package/pi-plugin/agent-settled-notification/src/settled-notification-registration.unit.test.ts:149`,
  and the settlement cases read the handler at `:127`.
  The file went from 322 lines to 218.
- `package/pi-plugin/statusline/src/test-fixtures.ts` lost its `fakePiApi()` and
  the two getters that took the first handler of any number.
  The cases call the shared host at `package/pi-plugin/statusline/src/index.unit.test.ts:76`,
  `:88`,
  `:110`,
  `:138` and `:160`,
  and read handlers at `:92`,
  `:114`,
  `:142`,
  `:164` and `:174`.
  The file went from 326 lines to 157.

### `55452bb92cf6`: the `exec` member twice

Both copies were inside the two whole fakes,
so both went with them.
No case of either plugin calls `exec`:
`spawn`'s cases drive the session-start,
session-shutdown and agent-end handlers and the completed-child delivery,
and `current-time-context`'s drive the `before_agent_start` handler.
The host answers `exec` anyway,
with the same completed empty result the two fakes returned.

### `374751ad7603`: the `registerTool` member twice

Both copies were inside the same two fakes and went with them.
No case of either plugin registers a tool,
and the host records `tool:<name>` and the definition when one does.

## A reading that became stricter

The three helpers that took the first handler of however many were registered
(`onlyHandler` in `spawn`,
`getBeforeAgentStartHandler` in `current-time-context`,
`getAfterProviderResponseHandler` and `getSessionStartHandler` in `statusline`) are gone,
and the cases read `handlerFor()`,
which refuses an event that carries none or more than one.
So each of those cases now also proves its plugin registers exactly one handler
for the event it drives,
which is the reading the package decides and the one `agent-settled-notification`'s own helper already took.
No case's expected value changed:
the PASS names before and after are the same set,
measured over the `[debug]` per-test lines of each plugin's `test:unit` run.

## The re-run of 2026-12-06

The run was made once on this branch,
on the tree of `dd5ad92709`,
which is the round's work merged with `origin/main` at `1b44f1dc32`.
Its three steps ran in `systemd-run --user --scope --slice=agent-work.slice`:

```text
mise run slopo:index     2026-12-06T19:18:51-05:00 to 19:19:16   exit 0   25 s
mise run slopo:embed     2026-12-06T19:19:20-05:00 to 19:23:56   exit 0  276 s
mise run slopo:analyze   2026-12-06T19:23:59-05:00 to 19:36:48   exit 0  769 s
```

The first `index` of the run exited 1 in four seconds:
the worktree's copy of `.slopo.local.dir/` had been removed before the run,
and `slopo` does not make its own report folder
(`OperationalError: unable to open database file`).
The folder was made and the next `index` exited 0.
Neither of those first two logs is the run's measurement;
the three steps above are.

The run indexed `61072` code units over `12193` files,
embedded `58788` of them (the count that carry a body),
and answered:

```text
Ignored 11 previously reviewed clusters.
2611 clusters with 9111 units including 3574 exact copies.
```

The report of 2026-12-06T17:54:28 it is compared with held `2620` clusters,
`9124` units and the same `3574` exact copies.

### The four hashes are gone

None of `e9bc3353c26f`,
`25408171fbca`,
`55452bb92cf6` and `374751ad7603` appears in the new report's `index.md`
(`rg` over the kept copy of it exits 1).

A cluster's hash is a digest over its units' paths and bodies,
so the absence says those units are gone and says nothing about what replaced them;
that is what the next two sections read.

### No cluster pairs two plugins' fake-host members

The report's `2611` cluster files were read by a script that names,
for each cluster,
the units under `package/pi-plugin/*/src/` and `package/search-fetch/**/src/`:

- `125` clusters hold a unit from a Pi plugin at all;
- `29` of those hold units from two or more plugins,
  and every one of the `29` was read.
  Their plugin units are a temporary folder that removes itself or its named form,
  an `isRecord` guard,
  a JSON-line reader,
  a child-process runner,
  an assistant-message builder,
  a config schema or config file,
  a probe helper,
  a message renderer and extractor,
  `neuralwatt` and `qwen-token-plan-individual` provider code,
  `hostEnvironment`,
  and two `verifyExtension()` call sites.
  None of them is a member of a fake Pi extension interface.
- `10` of the `29` hold a unit from a file this repository uses for verification or fixture tooling,
  or from this package:
  `0016`,
  `0158`,
  `0274`,
  `0392`,
  `0457`,
  `0554`,
  `0556`,
  `0784`,
  `1321` and `1332`.
  Each was read,
  and none pairs fake-host members either:
  the four moved fixtures appear in no cluster beside another plugin's fixture,
  and the closest pair,
  `1321` (`f3dc24ddd0d7`),
  is the two `verifyExtension()` calls that hand this package's runner each plugin's own subject and expectation.
  The run's scripts and their output are the round's `keep/scan-clusters.ts`,
  `keep/scan-two-plugins.ts`,
  `keep/clusters-holding-two-plugins-units.txt` and `keep/slopo-analyze-index.md`.

The fifth hand-written fake the earlier report named,
`bash-poke`'s `test-fixtures.ts`,
still fakes `on` and `sendMessage` by hand,
and it sits in no cluster of either report.
It is outside this round's question,
which named the four clusters.

## The checks this round ran

Every run below is a `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=6G`,
`CPUQuota=180%`,
`TasksMax=512`,
`IOWeight=1` and a `RuntimeMaxSec`,
after the last commit:

- `package/pi-shared/extension-verification`:
  `test:unit` exit 0 (9 suites,
  75 cases),
  `lint:types` exit 0,
  `lint` exit 0;
- `package/pi-plugin/spawn`:
  `test:unit` exit 0 (47 cases),
  `lint:types` exit 0,
  `lint` exit 0,
  `verify:extension` exit 0;
- `package/pi-plugin/current-time-context`:
  `test:unit` exit 0 (6 cases),
  `lint:types` exit 0,
  `lint` exit 0,
  `verify:extension` exit 0;
- `package/pi-plugin/agent-settled-notification`:
  `test:unit` exit 0 (39 cases),
  `lint:types` exit 0,
  `lint` exit 0,
  `verify:extension` exit 0;
- `package/pi-plugin/statusline`:
  `test:unit` exit 0 (68 cases),
  `lint:types` exit 0,
  `lint` exit 0,
  `verify:extension` exit 0.

Each plugin's `test:unit` reports the same PASS names it reported before the move:
47,
6,
39 and 68 cases,
the same per-test names in the same suites,
read from the `[debug]` lines of the two runs.

## What changed in the tree

Three commits:
`5c77d5fe57` (the message record and its case),
`f993e129cb` (the four plugins' fixtures and cases),
`6db2ad7530` (the one lint finding the first pass named).
Their diff is `241` added and `882` removed lines:

- test files (`*.unit.test.ts`):
  `159` added,
  `67` removed;
- the four fixtures:
  `56` added,
  `799` removed;
- production source:
  `26` added,
  `16` removed.

No plugin's manifest changed:
all four already named this package as a dependency,
and neither this package's manifest nor the lockfile moved.

## Which line of issue 621 stands

The eighth criterion holds on this branch by the re-run:
the four clusters are gone,
and no cluster of the new report has two plugins' fake-host members as units.

A closing line needs every other line to hold on `main` too,
and line 3 does not:
the round merged as `ae52ac700f` found lines 6 and 7 holding and line 3 holding
for every plugin but `openai-fast`,
whose `verify:extension` task runs a source unit test rather than this runner
and whose README records no decision on unexpected registrations.
That round took a round of its own,
and no commit of this round writes a closing line for issue 621.

## What this round did not verify

- No Pi session loads any of these four plugins:
  the plugin is exercised through its built factory and the cases' handlers,
  as every unit test of these packages already was.
- The `125` and `29` counts read the report as a script reads `index.md` and the cluster files.
  A fake declared inside a `*.test.ts` file is not indexed at all
  (`slopo.conf.yaml` excludes `*.test.ts`),
  and a unit below `body_node_count_threshold: 13` is not indexed either,
  so a hand-written fake in either place is invisible to both counts.
  Fourteen files under `package/pi-plugin/**` and `package/search-fetch/**`
  whose names end `.test.ts` still cast a partial object `as unknown as ExtensionAPI`,
  and `bash-poke`'s fixture does so outside them.
- The check that holds the verifications,
  `pluginVerificationsThatFakePiByHand`,
  walks `mise.verify-extension.ts` only,
  so nothing refuses a new hand-written fake in a fixture file.
  A check for that would need a decision about the two places above
  that legitimately cast a partial object (a context,
  an event),
  and this round did not make one.
- The two `lint` runs of `current-time-context` were made once each:
  the first exited 1 on one finding,
  `typescript(no-import-type-side-effects)`,
  and the second exited 0 after the fix.
- Line 1,
  2,
  4,
  5,
  6 and 7 of the issue are the records of the rounds that merged before this one;
  this round read their pages and re-measured none of them.
- The analyze ran on the tree of `dd5ad92709`;
  a later Markdown-only commit cannot change it,
  because the index holds no `.md` file at all
  (`select count(*) from files where path like '%.md'` answers `0` against the run's `.slopo.local.dir/index.db`).
