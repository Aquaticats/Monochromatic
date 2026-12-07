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

The re-run was made on this branch after its last merge of `origin/main`,
which is the tree of `99e81f8daa`:
this round's work,
main at `1b44f1dc32`,
the round that made `openai-fast` state `refused` (main at `6683d6adf2`),
and the `git-policy-cli` round merged as main at `3c0d391087`.
Its three steps ran in `systemd-run --user --scope --slice=agent-work.slice`:

```text
mise run slopo:index     2026-12-06T20:42:40-05:00 to 20:42:47   exit 0    7 s
mise run slopo:embed     2026-12-06T20:42:50-05:00 to 20:42:57   exit 0    7 s
mise run slopo:analyze   2026-12-06T20:43:02-05:00 to 20:55:17   exit 0  735 s
```

Those two short steps are what the index costs once it exists:
the first run of the day built it from cold and embedded all of it
(`2026-12-06T19:18:51-05:00` to `19:36:48`:
`index` 25 s,
`embed` 276 s,
`analyze` 769 s,
`Indexed 61072 code units from 12193 files`),
and each later run took only what the merges added
(`Indexed 7 code units from 1 files` for the `openai-fast` round,
`Indexed 89 code units from 15 files` for the `git-policy-cli` one,
`Embedded 7/7` and `Embedded 25/25` code units,
the rest already embedded).

The index it reports over holds `61082` code units from `12195` files
and `58799` embeddings,
which is `select count(*)` against the run's `.slopo.local.dir/index.db`,
and the report holds:

```text
Ignored 11 previously reviewed clusters.
2611 clusters with 9113 units including 3572 exact copies.
```

The report of 2026-12-06T17:54:28 it is compared with held `2620` clusters,
`9124` units and `3574` exact copies.

The `git-policy-cli` round's 89 units moved the unit count and the exact-copy
count and moved none of the plugin clusters:
the `29` clusters that hold units from two plugins are the same set,
by hash and by unit list,
in this run and in the one before it
(the two files `keep/clusters-holding-two-plugins-units-after-merge-3c0d391087.txt`
and `keep/clusters-holding-two-plugins-units-after-merge.txt` are identical once their cluster numbers are dropped).

The report's `index.md`,
and the two scripts that read it,
are the round's `keep/slopo-report-index-after-merge-3c0d391087.md`,
`keep/scan-clusters.ts` and `keep/scan-two-plugins.ts`;
the analyse's own log is `keep/slopo-analyze-after-merge-3c0d391087.log`.

The commits that carry this page are Markdown alone,
and the index holds no Markdown file at all
(`select count(*) from files where path like '%.md'` answers `0` against the run's `.slopo.local.dir/index.db`),
so they cannot change the report.
The round ran the three steps again after each of its last commits anyway,
and every one of those runs is kept:
`keep/slopo-analyze-after-the-last-commit.log` and `keep/slopo-analyze-final.log`,
whose `index` steps reported `Indexed 0 code units from 0 files`
and whose `embed` steps reported `No new code units to embed.`,
and whose `analyze` steps answered the same three numbers as the run above.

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
  65 cases,
  the new message-record case among them),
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

## Every line of issue 621, and what holds it

Each criterion is quoted from the issue as GitHub holds it,
and each is answered by a read or a run on this tree,
after the merge of main at `6683d6adf2`.

1. "The chosen option is recorded here,
   including the home package if option 1 is chosen."
   The issue's own comment of 2026-12-01 records option 1,
   "One shared host",
   with its home `package/pi-shared`,
   and the decision document of that day quotes the chosen options' whole text.
   Holds.
2. "`pi-plugin/search-fetch`'s verification task installs its throwaway `HOME` through a disposable and restores it."
   `package/search-fetch/pi-plugin/src/mise.verify-extension.ts:57` states `processState: 'home-restored'`,
   and the runner's `installProcessState` makes the folder and puts back the `HOME` it found through `[Symbol.dispose]`
   (`src/the-process-state-a-verification-changes.ts`).
   Its `verify:extension` exits 0.
   Holds.
3. "Every plugin's verification rejects unexpected registrations,
   or the decision to allow them is recorded per plugin with a reason."
   Eighteen verifications call the runner:
   seventeen state `unexpectedRegistrations: 'refused'`,
   and `advisor` states `'accepted'` with the reason beside the value,
   naming the case in its own `extension.unit.test.ts` that refuses one.
   The two plugin folders with no `verify:extension` task,
   `auto-mode` and `refresh-before-load`,
   each record in their own README why they have none.
   Holds.
4. "The handler lookup requires exactly one handler per expected event in every plugin."
   A plugin reads a handler through `handlerFor()`,
   which refuses an event carrying none or more than one;
   the two verifications that read a count instead
   (`ask-user-question` and `goal`) compare `handlersFor().length` against
   exactly one and against their own expected counts.
   Holds.
5. "`registerProvider` recording is one behaviour:
   a provider object contributes its `id`,
   not the literal `'complete-provider'` and not `String(provider)`."
   The host records `providerIdentity(providerOrName)`,
   a name as itself and an object under its own `id`
   (`src/the-members-that-register-something.ts`,
   `src/policy.ts`),
   and no plugin states a rendering:
   `complete-provider`,
   `COMPLETE_PROVIDER_MARKER` and `String(provider)` appear in no plugin's verification.
   Holds.
6. "`getThinkingLevel` has one documented default across the harnesses,
   or the difference is a parameter with a stated reason."
   `policy.ts` documents `'off'` as the default and `thinkingLevel` as the one field a caller states;
   all eighteen verifications state `'off'`,
   each with a sentence beside it on what its extension does with the level.
   Holds.
7. "If option 1 is chosen:
   the shared harness has a README,
   tests covering each opt-in surface,
   zero lint errors,
   and all twelve verification tasks pass through `mise run //package/pi-plugin/<name>:verify` (or each package's equivalent task)."
   The README is `package/pi-shared/extension-verification/README.md`,
   the nine test suites name a case for every opt-in surface,
   `lint` reports `Found 0 warnings and 0 errors.`,
   and every one of the eighteen `verify:extension` tasks in
   `package/pi-plugin` and `package/search-fetch/pi-plugin` exits 0
   (they are the twenty plugin folders less `auto-mode` and `refresh-before-load`,
   which declare none and are the two line 3 names),
   every one of the eighteen through this runner.
   Holds.
8. "A re-run of `mise run slopo:analyze` reports no cluster whose units are two plugins' fake-host members."
   The re-run above holds:
   the four hashes of 2026-12-06 are gone,
   and none of the report's `2611` clusters pairs two plugins' fake-host members.
   Holds.

Every line holds on this tree,
so this round's last commit writes a closing line for issue 621.

## One install state this round had to make

`openai-fast`'s `package.json` gained this package as a dependency in the round main at `6683d6adf2` merged,
and this worktree's `node_modules` was made before that,
so its `verify:extension` first failed with
`ERR_MODULE_NOT_FOUND: Cannot find package '@monochromatic-dev/pi-shared-extension-verification'`
(the log is `keep/line7-verify-openai-fast.log`).
A `pnpm install` is not a run's to make in a worktree,
so the round made the one workspace link pnpm would have made
(`package/pi-plugin/openai-fast/node_modules/@monochromatic-dev/pi-shared-extension-verification`),
the way the round that merged that change made its own,
and the task then exited 0
(`keep/line7-verify-openai-fast-second-run-link-made.log`).
Nothing tracked changed,
and the lockfile already held the entry
(`pnpm-lock.yaml`,
`3` added lines in that merge).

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
- The full `lint` of `current-time-context` ran twice:
  the first exited 1 on one finding,
  `typescript(no-import-type-side-effects)`,
  and the second exited 0 after the fix.
  Every other lint run of the round was made once.
- Lines 1 to 7 were answered here by a read of the file each rests on and by running the task it names,
  not by re-running the earlier rounds' own controls:
  no planted removal was made in another plugin's tree,
  and the earlier rounds' logs were not re-read for their red cases.
- The analyze whose numbers the section above prints ran on the tree of `99e81f8daa`,
  and the round ran it once more after its last commit;
  both read the same index and answered the same three numbers.
  A Markdown commit cannot move them,
  because the index holds no `.md` file at all
  (`select count(*) from files where path like '%.md'` answers `0` against the run's `.slopo.local.dir/index.db`).
