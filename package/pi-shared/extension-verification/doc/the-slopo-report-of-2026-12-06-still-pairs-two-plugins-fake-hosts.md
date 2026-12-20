# The Slopo report of 2026-12-06 still pairs two plugins' fake hosts

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Unapproved and non-final.
The work is on branch `docs/pi-shared-subagent-driver-issue-621s-last-line-a-slopo-re-run-shows-no-fake-host-cluster-across-plugins`,
and the repository's owner declares completion.

This page holds the one measurement issue 621 waited for,
its eighth criterion,
quoted from the issue as GitHub holds it:

> A re-run of `mise run slopo:analyze` reports no cluster whose units are two plugins' fake-host members.

The run was made once,
on `main` at `e79018cac0`,
which carries all four rounds merged on 2026-12-06 (`65b209ad7e`,
`3613fa5606`,
`60465b2784`,
`d927eee698`).
It reported `2620 clusters with 9124 units including 3574 exact copies`,
written at 2026-12-06T17:54:28,
and the answer to the criterion is **no**:
four clusters of that report still have,
as their units,
fake-host members of two different plugins.
This page gives the run's numbers,
every cluster of the new report that holds such a unit,
and the four that decide the criterion,
and its section `Which line of the issue stands` states which line of the issue stands.

## What the run needed, and how long each step took

Slopo 0.9.1 (`slopo --version`:
Python 3.14.10,
SQLite 3.54.1) under the repository's own `slopo.conf.yaml`:
`voyage/voyage-code-4` at 1024 dimensions,
`analyze_similarity_threshold: 0.93`,
`analyze_rerank_threshold: 0.95`,
`body_node_count_threshold: 13`,
`block_node_count_threshold: 60`,
and `slopo.ignore.txt` as the ignore file.

The three steps,
each run as `mise run slopo:<step>` inside `systemd-run --user --scope --slice=agent-work.slice`:

```text
mise run slopo:index     2026-12-06T17:35:40-05:00 to 17:36:08   exit 0   28 s
mise run slopo:embed     2026-12-06T17:36:47-05:00 to 17:41:28   exit 0  281 s
mise run slopo:analyze   2026-12-06T17:41:51-05:00 to 17:54:29   exit 0  758 s
```

The index holds `61082` code units over `12192` files and `58798` distinct body hashes,
which is what `embed` embedded:
`58798` rows in `embeddings` afterwards,
and `0` unembedded body hashes,
the count `analyze` refuses to start on.

The embeddings provider is the paid step and it needs `SLOPO_EMBEDDING_API_KEY`.
That variable is unset in the plain shell,
where `slopo show-config` prints `embedding_api_key: <unset>`,
and set under `mise exec`,
so the task environment holds the credential and no value of it was printed.
The three steps took 1067 s in all,
about eighteen minutes,
besides one embedding bill for the whole tree.
No step after `embed` needs a credential.

## One thing a run in a worktree has to know

A worktree is handed the main checkout's `.slopo.local.dir/` as a copy,
and that copy cannot be reused.
`slopo` stores the resolved `source_dir` in the database,
which is `slopo/db.py:91` in the installed 0.9.1,
and it refuses to open a database whose stored root differs:

```text
Error: Configuration mismatch: source_dir was set to '~/Monochromatic' when the database was created and cannot be changed (current config: '~/Monochromatic/.claude/worktrees/pi-pi-shared-subagent-driver-issue-621s-last-line-a-slopo-re-run-shows-no-fake-host-cluster-across-plugins')
```

That is a check,
not a defect,
and it means a worktree's first run is `index` and `embed` from scratch,
not `analyze` alone.
The worktree's copy was deleted after that refusal,
because the only root it names is the main checkout's,
and the main checkout's own copy was left exactly as it was:
`~/Monochromatic/.slopo.local.dir/index.md` still hashes to
`79eef9ce89c65e92ed8e8fe7f16dd51b50174aeb52ab10ed89f58305ee324ee0`,
which is the report of 2026-10-07 22:36:47.

## The fourteen clusters the issue named are gone

None of the fourteen hashes the issue lists under `pi-extension-host-fake-harness`,
or under `pi-verify-extension-runner`,
appears in the report's `index.md`:

```text
c5797076589c ba1182ce8c56 a85adb29a79b 9db8ff267f17 9bdca4bfecc2 8877811a787c
58389583f3ed 289da30af224 fe132e933c59 5ec6b8b97564 1edc01196dc1
346055e3e6a3 79b5def74c20 2f065e863def
```

Neither do the three hashes `slopo.ignore.txt` records as this issue's own dismissals:
`798d10651694`,
`40f0c1f3840b`,
`0e41fd1057e6`.

That absence is necessary and not sufficient.
A cluster's hash is a digest over its units' paths and body hashes,
so a duplicated fake host that survived would surface under a new hash,
which is what happened.

## The four clusters whose units are two plugins' fake-host members

Each is named by its hash in this report,
and the members are the paths and line ranges the report prints.

### `e9bc3353c26f`: two whole hand-written fake Pi APIs

- `package/pi-plugin/spawn/src/test-fixtures.ts` lines 148 to 348,
  `function fakePiApi(): FakePiApiHarness`;
- `package/pi-plugin/current-time-context/src/test-support.ts` lines 56 to 165,
  `function fakePiApi(): FakePiApiHarness`.

Both units are the fake host itself:
one object literal cast `as unknown as ExtensionAPI`,
carrying `on`,
`registerTool`,
`registerCommand`,
`registerShortcut`,
`registerFlag`,
`getFlag`,
`registerMessageRenderer`,
`sendMessage`,
`sendUserMessage`,
`appendEntry`,
`setSessionName`,
`getSessionName`,
`setLabel`,
`exec`,
`getActiveTools`,
`getAllTools`,
`setActiveTools`,
`getCommands`,
`setModel`,
`getThinkingLevel`,
`setThinkingLevel`,
`registerProvider`,
`unregisterProvider` and `events`.
This is a cluster whose units are two plugins' fake-host members in the plainest reading:
the units are the two fakes.

### `25408171fbca`: two narrower fake Pi APIs

- `package/pi-plugin/agent-settled-notification/src/test-fixtures.ts` lines 90 to 125,
  `function createFakePiHarness(): FakePiHarness`;
- `package/pi-plugin/statusline/src/test-fixtures.ts` lines 104 to 155,
  `function fakePiApi(): FakePiApiHarness`.

Both fake the same host member,
`on`,
one through a `Map` of handlers per event and one through three arrays,
and both return it cast `as unknown as ExtensionAPI`.
The cluster pairs two plugins' fake-host members.

### `55452bb92cf6`: the `exec` member, twice

- `package/pi-plugin/current-time-context/src/test-support.ts` lines 118 to 129;
- `package/pi-plugin/spawn/src/test-fixtures.ts` lines 300 to 311.

Both bodies are the same `exec` member,
answering a resolved record of an empty result with `code: 0`,
`killed: false` and `truncated: false`.
`exec` is a member of the fake Pi API,
and the two copies sit in two plugins' files,
so this cluster's units are two plugins' fake-host members.

### `374751ad7603`: the `registerTool` member, twice

- `package/pi-plugin/current-time-context/src/test-support.ts` lines 79 to 81;
- `package/pi-plugin/spawn/src/test-fixtures.ts` lines 255 to 257.

Both bodies record the tool's name and nothing else.
`registerTool` is a member of the fake Pi API,
and the two copies sit in two plugins' files.

## Every other cluster that holds such a unit, and why it is not that

The report was read with two definitions,
both of them printed by a script over `index.md` and the cluster files,
so the boundary is recomputable:

- `113` clusters hold a unit under `package/pi-plugin/*/src/` at all;
- `25` of them hold a unit from a file whose name marks it as a plugin's verification tooling (`mise.verify`,
  `verify-host`,
  `verify-pi-runtime`,
  `disposable-host`,
  `host-fixture`,
  `pi-test-harness`,
  `test-support`,
  `test-fixtures`,
  `harness`) or a unit from `package/pi-shared/extension-verification/`;
- `14` of those `25` hold such a unit from two or more plugins;
- `4` of those `14` pair fake-host members,
  the four sections that name them by hash.

The other `21`,
by hash,
each with the members that put it on the list and the reason it is not a pair of fake hosts:

- `d3683a1541d1`,
  report cluster 34,
  104 units:
  `package/pi-plugin/advisor/src/verify-host.ts`,
  `package/pi-plugin/model-retirement/src/disposable-host.ts`,
  `package/pi-plugin/qwen-token-plan-individual/src/disposable-host.ts`,
  `package/pi-plugin/openai-fast/src/host-fixture-home.ts`,
  `package/pi-plugin/goal/src/mise.verify-pi-runtime.ts`,
  `package/pi-plugin/guardrail/src/mise.verify-pi-runtime.ts`,
  `package/pi-plugin/spawn/src/test-support.ts`,
  `package/pi-plugin/qwen-token-plan-individual/src/verify-host.ts`.
  Not fake-host members:
  the plugin units here are an asynchronous disposable that removes a folder,
  its named form `removeDisposableHome`,
  and a caller of that name;
  the same body is in `package/mvm/cli/src/fixture.cli-harness.ts` and `package/wg/cli-allowedips/src/test-fixtures.ts`,
  neither of them a Pi plugin.
- `823eab73c14b`,
  report cluster 97:
  `package/pi-plugin/spawn/src/test-support.ts`.
  One plugin.
- `20b33cb764e1`,
  report cluster 160,
  119 units:
  `package/pi-plugin/model-retirement/src/disposable-host.ts`,
  `package/pi-plugin/qwen-token-plan-individual/src/disposable-host.ts`,
  `package/pi-plugin/advisor/src/mise.verify-extension.ts`,
  `package/pi-plugin/model-retirement/src/mise.verify-extension.ts`.
  Not fake-host members:
  the two plugin verification units are `isRecord`,
  a one-line type guard,
  and the same guard is in `package/upstream-fork/conf/src/internal-key.ts`,
  and in two `package/git-policy/cli/bin` files of the same cluster.
- `ed751436650d`,
  report cluster 187:
  `package/pi-shared/extension-verification/src/the-plugin-verifications-that-fake-pi-by-hand.ts`.
  One package and no plugin unit,
  and the shared body is `isMissingPath`,
  an `ENOENT` check.
- `ad3f00abb05d`,
  report cluster 203:
  `package/pi-plugin/qwen-token-plan-individual/src/verify-host.ts`.
  One plugin,
  and the body is `readGuardedContent`,
  a file read that answers `<absent: ...>` instead of throwing.
- `bb338b6dd3d0`,
  report cluster 272:
  `package/pi-plugin/spawn/src/test-support.ts`,
  `package/pi-plugin/guardrail/src/mise.verify-pi-runtime.ts`,
  `package/pi-plugin/goal/src/mise.verify-pi-runtime.ts`.
  Not fake-host members:
  `tempDir` and `createTemporaryDirectory` build a `mkdtemp` folder and remove it,
  and `package/wg/cli-allowedips/src/test-fixtures.ts` has the same body.
- `93e572002288`,
  report cluster 294:
  `package/pi-plugin/spawn/src/test-support.ts`.
  One plugin.
- `f32256181925`,
  report cluster 392:
  `package/pi-plugin/model-retirement/src/disposable-host.ts`,
  `package/pi-plugin/qwen-token-plan-individual/src/disposable-host.ts`.
  Not fake-host members:
  `parseJsonLine` reads one JSON line of a spawned process's output and answers a record or the malformed text.
- `dbb09a376bef`,
  report cluster 457:
  `package/pi-plugin/model-retirement/src/disposable-host.ts`,
  `package/pi-plugin/qwen-token-plan-individual/src/disposable-host.ts`.
  Not fake-host members:
  `runDisposableHost` starts a real child process and collects its two streams.
- `bccd59e0c1be`,
  report cluster 478:
  `package/pi-plugin/qwen-token-plan-individual/src/verify-host-assertions.ts`.
  One plugin,
  and the body is `sameIdSet`,
  an array comparison.
- `07599a494548`,
  report cluster 555:
  `package/pi-plugin/model-retirement/src/disposable-host.ts`,
  `package/pi-plugin/qwen-token-plan-individual/src/disposable-host.ts`.
  Not fake-host members:
  `piCliPath` resolves the installed package's `bundle/cli.js`.
- `01b88333fcc4`,
  report cluster 557:
  `package/pi-plugin/model-retirement/src/disposable-host.ts`,
  `package/pi-plugin/qwen-token-plan-individual/src/disposable-host.ts`.
  Not fake-host members:
  `readSnapshots` splits a child's standard error on a probe marker.
- `45e360736d01`,
  report cluster 784:
  `package/pi-plugin/model-retirement/src/verify-host-claim-support.ts`,
  `package/pi-plugin/qwen-token-plan-individual/src/verify-host-assertions.ts`.
  Not fake-host members:
  `check` pushes a labelled pass or a labelled failure into two arrays.
- `d88c5d9db605`,
  report cluster 842:
  `package/pi-plugin/agent-settled-notification/src/test-fixtures.ts`.
  One plugin,
  and the body is `createRecordingLogger`,
  which one other package's logger fixture resembles.
- `8afb3634e82d`,
  report cluster 891:
  `package/pi-plugin/advisor/src/verify-host-results.ts`.
  One plugin,
  and the body is `parseAdvisorHostJsonl`,
  a line-splitting JSON reader.
- `e268452ca7b5`,
  report cluster 992:
  `package/pi-plugin/qwen-token-plan-individual/src/verify-host.ts`,
  `package/pi-plugin/rate-limit-fallback/src/verify-pi-command-line-session.ts`.
  Two plugins,
  but the shared body is `hostEnvironment`,
  the `HOME`,
  `PI_CODING_AGENT_DIR` and three `PI_*` flags a real `pi` process is started with,
  not a member of a fake Pi API.
- `c9ab78abfc11`,
  report cluster 1335:
  `package/pi-plugin/model-retirement/src/disposable-host.ts`,
  `package/pi-plugin/qwen-token-plan-individual/src/disposable-host.ts`.
  Not fake-host members:
  `isProbedModel` and `isProbeModel` guard two different snapshot shapes.
- `f3dc24ddd0d7`,
  report cluster 1375:
  `package/pi-plugin/current-time-context/src/mise.verify-extension.ts`,
  `package/pi-plugin/statusline/src/mise.verify-extension.ts`.
  Two plugins,
  and not fake-host members:
  each unit is a `verifyExtension()` whose body is a `verifyBuiltExtension({...})` call with that plugin's own subject,
  built URL and expectation,
  so the host they read is this package's and not their own.
  The shared shape is the shared runner's call,
  which is what the four rounds made every plugin write.
- `cbd7787539d2`,
  report cluster 1570:
  `package/pi-plugin/qwen-token-plan-individual/src/verify-host-assertions.ts` twice,
  from one file.
  One plugin and one file,
  and the two bodies are the one-line `mediaAbsent` and `staleAbsent`.
- `4086d46c7676`,
  report cluster 2120:
  `package/pi-shared/extension-verification/src/modules-the-runner-imports/an-extension-that-registers-one-tool.ts`,
  `an-extension-that-registers-two-tools.ts` and `an-extension-that-registers-a-command-twice.ts`.
  One package and no plugin.
  They are the three fixtures the runner's own tests import by name,
  and they differ in what they register,
  which is why three files exist.
- `3c11902999e8`,
  report cluster 2123:
  six units of `package/pi-shared/extension-verification/src/the-members-that-register-something.ts`.
  One package and one file:
  the shared host's own `registerMessageRenderer`,
  `registerEntryRenderer`,
  `appendEntry`,
  `registerToolRenderer`,
  `registerVirtualModel` and `unregisterVirtualModel` resemble each other,
  which is what a recording host written one member at a time looks like.
  No plugin is involved.

## Why the pairs that remain were not what the rounds moved

The four rounds moved every plugin's `mise.verify-extension.ts` onto `verifyBuiltExtension()` from this package,
and the check that holds that state,
`pluginVerificationsThatFakePiByHand`,
walks one file name per plugin:
`VERIFICATION_FILE_NAME = 'mise.verify-extension.ts'` in `src/the-plugin-verifications-that-fake-pi-by-hand.ts`.

The five files that still hand-write a fake Pi API under `package/pi-plugin/*/src/` are outside that file name.
They are the files a search for `as unknown as ExtensionAPI` outside `*.test.ts` names:

- `package/pi-plugin/agent-settled-notification/src/test-fixtures.ts`
- `package/pi-plugin/bash-poke/src/test-fixtures.ts`
- `package/pi-plugin/current-time-context/src/test-support.ts`
- `package/pi-plugin/spawn/src/test-fixtures.ts`
- `package/pi-plugin/statusline/src/test-fixtures.ts`

Four of those five carry the units of the four clusters this page names by hash,
and the fifth,
`bash-poke`'s,
is in no cluster of this report.
Each of the four is imported by that plugin's unit test,
for example `package/pi-plugin/spawn/src/index.unit.test.ts:31`,
and the plugin's verification imports only event and context builders from it,
so the fake host a unit test reads is still each plugin's own.
The shared host is what a verification reads;
the unit tests kept their hand-written fakes,
and that is the duplication this report still pairs.

## What this report cannot see

- A fake declared inside a `*.test.ts` file is not indexed at all:
  `slopo.conf.yaml` lists `*.test.ts` under `source_dir_exclude`.
  Fourteen files under `package/pi-plugin/**/*.test.ts`,
  and under `package/search-fetch/**/*.test.ts`,
  still cast a partial object `as unknown as ExtensionAPI`,
  and no report can pair them.
- A unit below `body_node_count_threshold: 13` is not indexed either.
  A one-line member that a remaining fake still implements is invisible to the report for that reason.
- A hash changes when a unit's body or path changes,
  so the absence of the issue's fourteen hashes says the units that carried them are gone,
  and says nothing about the units that replaced them.
- The ignore file suppressed `11` clusters,
  which the run's output records as `Ignored 11 previously reviewed clusters.`,
  and this page says nothing about what those eleven are.
- A similarity report says two bodies look alike,
  not that a plugin behaves wrongly.
  The judgement in this section is mine,
  made by reading each unit's body as the report printed it.

## Which line of the issue stands

The eighth criterion does not hold:
the report of 2026-12-06T17:54:28 has four clusters whose units are two plugins' fake-host members (`e9bc3353c26f`,
`25408171fbca`,
`55452bb92cf6`,
`374751ad7603`),
and all four pair members of the fakes the plugin unit tests still hand-write.

No commit of this round writes a closing line for issue 621,
both because the criterion this page answers is unmet,
and because a closing line needs that criterion met on the branch first.
What stands open,
in this report's terms,
is whether the fake host a plugin's unit tests read should also come from this package.

That question was answered on 2026-12-06,
after this page was written:
the four plugins' unit tests read this package's host now,
and the re-run of that round reports no cluster whose units are two plugins' fake-host members.
The round's page,
with the run's numbers and the state of every other line of the issue,
is
[the four plugins' unit tests move onto the shared host](the-four-plugins-unit-tests-move-onto-the-shared-host-2026-12-06.md).
Its `bash-poke` finding stands as written:
that file still fakes the interface by hand and sits in no cluster.

## What was run, and what each run named

- `mise run slopo:index` exit 0,
  `Indexed 61082 code units from 12192 files (0 unchanged, 0 removed).`
- `mise run slopo:embed` exit 0,
  `Embedded 58798/58798 code units...` then `Done`.
- `mise run slopo:analyze` exit 0,
  `2620 clusters with 9124 units including 3574 exact copies.`
- One run before those three failed:
  `mise run slopo:index` against the worktree's copy of the main checkout's database,
  exit 1,
  with the `Configuration mismatch` line,
  which the section `One thing a run in a worktree has to know` quotes.
  It is recorded because it is the reason the worktree's index was rebuilt.

## Nothing is left running

Every command ran in a `systemd-run --user --scope` that ended with it,
and no process,
unit,
container or guest of this round is left.
