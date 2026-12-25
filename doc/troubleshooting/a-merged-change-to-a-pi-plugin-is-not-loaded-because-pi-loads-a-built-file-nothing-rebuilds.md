# A merged change to a Pi plugin is not what a run loads, because Pi loads a built file nothing rebuilds

Recorded 2026-11-30T02:57:00-05:00.
Unapproved and non-final;
the session wrote it.
Every claim in section `A merged change to a Pi plugin is not what a run loads, because Pi loads a built file nothing rebuilds` rests on the source line it names,
on a real invocation,
or on a measurement whose command is given.

## Symptom

A change merged into `main` that touches a plugin's `src/` has no effect on any Pi run,
and nothing says so.
The run behaves exactly as it did before the merge.

On 2026-11-30 the fix that makes the virtual writer hand a member's refusal for size to the next member
merged at 02:10:41 (`d4d72a0c5a`,
`package/pi-plugin/rate-limit-fallback`).
Two rounds whose sessions had ended on that refusal were resumed at 02:14 and both ended at their first request
on the same provider error they had ended on at 01:59,
before the merge:

```text
400 "Context limit exceeded"
```

Resumed again at 02:18,
after the plugin was rebuilt by hand at 02:16:39,
the same two rounds went past that request and stood at 33 and 12 turns with no error.
So the merged source was not what decided what the run did;
the built file was.

## How to see it

Two commands,
both read-only,
for any plugin under `package/pi-plugin/`:

```sh
# the file Pi loads against the newest commit that touched the sources it is made from
stat --format=%y package/pi-plugin/rate-limit-fallback/dist/final/node/index.mjs
git log -1 --format=%cI -- package/pi-plugin/rate-limit-fallback/src
```

```sh
# a name the merged change brought, in the built file and in the source
grep --count isSizeRefusal package/pi-plugin/rate-limit-fallback/dist/final/node/index.mjs
grep --count isSizeRefusal package/pi-plugin/rate-limit-fallback/src/*.ts
```

On 2026-11-30 at 02:15 the first pair read `2026-11-27 17:28:33` against `2026-11-30T02:10:41-05:00`,
and the second pair read `0` against `2`.
Neither command is proof on its own:
a commit a minute after a build is usually the same content,
and a name can change while the behaviour does not.
Both are what a person has to look at when a merged change does not appear.

A third command says which files changed content at all,
which is the only sound answer,
and it needs a build to answer:

```sh
mise run //package/pi-plugin/rate-limit-fallback:build
```

## Root cause

### Pi loads the file the manifest names

Pi reads a plugin folder's `package.json`,
takes the `pi.extensions` field,
and keeps the entries that exist:

```text
node_modules/@earendil-works/pi-coding-agent/dist/core/extensions/loader.js:619-635
function resolveExtensionEntries(dir) {
    const packageJsonPath = path.join(dir, "package.json");
    if (fs.existsSync(packageJsonPath)) {
        const manifest = readPiManifest(packageJsonPath);
        if (manifest?.extensions?.length) {
            const entries = [];
            for (const extPath of manifest.extensions) {
                const resolvedExtPath = path.resolve(dir, extPath);
                if (fs.existsSync(resolvedExtPath)) {
                    entries.push(resolvedExtPath);
                }
            }
```

`readPiManifest` (`dist/core/pi-manifest.js:7-19`) takes `extensions` as an array of strings and nothing else.
Every package under `package/pi-plugin/` that Pi loads answers with one entry,
for example `package/pi-plugin/rate-limit-fallback/package.json:20`:

```json
  "pi": {
    "extensions": ["./dist/final/node/index.mjs"]
  },
```

That file is a build product,
and Git ignores it (`.gitignore:111`,
`dist/`).
The account's Pi settings name the plugin folders of the main checkout,
`~/Monochromatic`,
so every Pi run on this machine loads the built files that stand there,
whatever worktree the run works in.
Counted on 2026-11-30 (counts of matching lines only):
16 lines name a `package/pi-plugin/` folder,
1 names `package/search-fetch/pi-plugin`,
and 17 name a path under the checkout.
`auto-mode` declares no `pi.extensions`,
and `current-time-context` declares one and is not in those settings.
The seventeenth folder is the one that matters here:
a plugin Pi loads from this checkout can sit outside `package/pi-plugin`,
so a refresh that reads that one folder does not cover every plugin the account's Pi loads.

Nothing in that path rebuilds anything.
A merge changes `src/`,
and the file Pi reads stays as it was.

### Why the source cannot simply be loaded instead, for every plugin

Pi can load TypeScript source:
`docs/extensions.md:211` says "Extensions are loaded via jiti,
so TypeScript works without compilation",
and `docs/extensions.md:298` gives a package whose `pi.extensions` is `["./src/index.ts"]`.
`loader.js:607-609` accepts `*.ts` and `*.js` alike,
and `loader.js:487-516` loads every entry through jiti.

This repository's plugins were tried that way on 2026-11-30,
by pointing all seventeen `pi.extensions` at `./src/index.ts` in a worktree and loading them through Pi's own
`discoverAndLoadExtensions` in a disposable `HOME`.
Ten loaded.
Six did not:

```text
Failed to load extension: Cannot find module
'<store>/@earendil-works/pi-coding-agent/dist/core/extensions/pi-ai-extension-view.js/utils/estimate'
Require stack:
- package/pi-plugin/rate-limit-fallback/src/request-size.ts
```

`advisor`,
`goal`,
`neuralwatt`,
`openai-fast`,
`qwen-token-plan-individual` and `rate-limit-fallback` failed,
each on a different subpath:

```text
advisor                      @earendil-works/pi-ai/utils/transcript
goal                         @earendil-works/pi-ai/api/anthropic-messages.lazy
neuralwatt                   @earendil-works/pi-ai/api/openai-completions.lazy
openai-fast                  @earendil-works/pi-ai/api/openai-codex-responses
qwen-token-plan-individual   @earendil-works/pi-ai/api/openai-completions.lazy
rate-limit-fallback          @earendil-works/pi-ai/utils/estimate
```

The cause is in Pi's loader,
not in the plugin:

```text
loader.js:73
        "@earendil-works/pi-ai": piAiCompatEntry,
```

`piAiCompatEntry` is one file (`loader.js:61`,
`pi-ai-extension-view.js`),
and jiti applies that alias to any specifier that starts with the key,
so `@earendil-works/pi-ai/utils/estimate` is rewritten to `pi-ai-extension-view.js/utils/estimate`.
`@earendil-works/pi-ai`'s own manifest exports `./api/*` and `./utils/*`,
so those specifiers are real exports of the installed package that Pi's alias shadows.
The bundle hid this:
rolldown resolved them at build time and inlined the files,
so the built file never asks Pi's resolver for them.

### Why the built file can be stale even when a plugin's own sources are not

`package/pi-plugin/rate-limit-fallback/README.md:77-79` already recorded the manual step:

```text
  Pi loads the built `dist/`,
  so each later
  change in `main` needs `mise run //package/pi-plugin/rate-limit-fallback:build` again.
```

A plugin inlines other workspace packages' source,
so another package's merge changes its bundle bytes.
On 2026-11-30 every outdated plugin was rebuilt in the main checkout
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Every outdated Pi plugin is rebuilt in the main checkout"),
seventeen packages,
of which thirteen built files changed.
Five of those thirteen had no file of their own newer than the built file:

```text
cost-dismissal, model-retirement, neuralwatt, qwen-token-plan-individual, thinking-default
```

So a freshness test that compares a plugin's own `src/` against its built file misses those five,
and the sound test is a rebuild,
or a record of every module the bundle was made from.

## Verification

The tool under test is `@earendil-works/pi-coding-agent` 1.7.0,
installed at `package/advisor/core/node_modules/@earendil-works/pi-coding-agent`
(the version in its `package.json`).

The harness is a stand-in plugin in a disposable checkout and a disposable `HOME`,
so nothing here reads or changes the account's Pi settings and no request reaches a provider:

- a throwaway Git repository at `~/temp/agent/<run>/work/control/checkout` holding `package/pi-plugin/stand-in-plugin`,
  whose `pi.extensions` names `./dist/final/node/index.mjs`
  and whose `src/index.ts` writes `stand-in-version: <word>` to the standard error when Pi loads it;
- a `HOME` whose `~/.pi/agent/settings.json` names that one folder;
- `pi --help`,
  which loads every extension the settings name and exits without calling a model,
  which is the same invocation the driver's own start uses as its preflight
  (`package/pi-shared/subagent-driver/src/pi-start-check.ts:45`,
  the word `--help`).

Patterns that work cleanly,
and the one that fails:

- the built file current with the commit:
  `pi --help` printed `stand-in-version: first`;
- a commit that changed `src/index.ts` to `second` with the built file left as it was:
  `pi --help` printed `stand-in-version: first`,
  which is the defect,
  shown red;
- the same state after `bringTheBuiltFilesOfThePiPluginsUpToDate` from the launcher's own module,
  called as the launcher calls it:
  `pi --help` printed `stand-in-version: second`,
  which is the fix,
  shown green.

The refresh answered,
in the green arm:

```text
rebuilt: ["stand-in-plugin"]
line: pi plugins: 1 of 1 built files in <checkout> were older than main at <commit> and were rebuilt,
so this start loads them: stand-in-plugin
```

Two starts meeting after one merge,
started a few milliseconds apart against the same stale state,
both exited 0,
one rebuilt and printed that line,
the other waited for it and printed nothing,
and no claim file was left behind:

```text
both exits: 0 0, wall 277 ms
```

## Verified workarounds

### Rebuild the plugin by hand, in the main checkout

```sh
mise run //package/pi-plugin/rate-limit-fallback:build
```

What it gives:
the next Pi to start loads the merged code,
because the file it reads was replaced.

What it costs:
somebody has to know,
and to do it in the main checkout and not in a worktree.
It also does not tell you which plugins are stale:
on 2026-11-30 the sound answer was to rebuild all seventeen and compare,
because five of the thirteen that changed had no newer file of their own.

### The start rebuilds what `main` holds, which is what this repository now does

`package/pi-shared/subagent-driver` keeps a record of the last refresh under the main checkout's
`.cache/pi-plugin-built-files.json`.
Before a start asks Pi whether it loads what the session's settings name,
it reads the commit the main checkout stands at.
When that is not the commit the record names,
and `git diff --name-only <recorded> <head> -- package pnpm-lock.yaml pnpm-workspace.yaml` names anything,
it builds every plugin package that declares a built file,
with the same rolldown command each package's `build:js:node` task runs,
and prints one line naming the files it brought up to date.

What it gives:
no person and no session has to remember a step for a run that starts through the driver,
and every later Pi on the machine,
including a person's own session,
loads `main` as soon as one run has started after the merge.

What it costs:
the first start after a move of `main` that touches `package/` or either root lock file pays the builds,
eighteen packages at once,
measured at 3.03 s on 2026-11-30 under this machine's load,
and that trigger is a move,
not a merge:
`main` moved 234 times in the 24 hours to 2026-11-30T11:29 and 104 of those moves touch `package/`,
`pnpm-lock.yaml` or `pnpm-workspace.yaml`
(`git rev-list --first-parent --count --since='24 hours ago' HEAD`
for the first,
and `git log --first-parent --since='24 hours ago' --name-only -- package pnpm-lock.yaml pnpm-workspace.yaml`
counting its `@@` lines for the second).
Its own check,
when every file is current,
costs one walk of `package/` for the manifests (39.8 to 57.9 ms),
one `git rev-parse` (40.4 to 43.7 ms) and one hash of each built file (1.4 to 9.6 ms),
measured interleaved in one capped scope on that machine;
the working-tree and install questions (97.7 to 230.8 ms for the first) are asked only when a build is due.
A person's own Pi session that starts after a merge and before any run does loads the previous file:
the refresh runs where a run starts,
and `mise run //package/pi-shared/subagent-driver:refresh-pi-plugins` is the same work asked for by hand.

Every emitted file is renamed into place by the package's own rolldown config
(`package/config/rolldown/src/atomic-output-dir.ts`),
so a Pi that loads a plugin while a build runs reads one whole file and never half of one.

That held only for builds through `nodeConfig` until 2026-11-30T15:59:07-05:00,
commit `f6e8f27e9f`.
Five plugins built through `perEntryNodeConfig` instead,
and that config handed the bundler the output directory itself:
`ask-user-question`,
`model-retirement`,
`neuralwatt`,
`qwen-token-plan-individual` and `rate-limit-fallback`.
A real build of `rate-limit-fallback` opened the path a Pi imports with
`openat(AT_FDCWD, ".../dist/final/node/index.mjs", O_WRONLY|O_CREAT|O_TRUNC|O_CLOEXEC, 0666)`,
and wrote the whole bundle into it.
A reader that opened that path while the build was held at its write read 0 bytes,
where the bundle is 72,393 bytes.
Every per-entry config now stages into a folder of its own,
inside the output directory's sibling staging directory (`dist/final/.node.building/<chunk name>`),
and renames each emitted file into place.
(Since 2026-12-25 each build's folder sits beside the output directory,
as `dist/final/.node.building-<process>-<random>`.)
`package/config/rolldown/src/per-entry-atomic-output.unit.test.ts` guards it.

The record is a cache of one question and not a lock on the answer:
a refresh another start holds is waited for,
and the wait is bounded
(`CLAIM_WAIT_SECONDS` in `src/the-record-and-the-claim-of-a-pi-plugins-refresh.ts`).

## What a start says when it cannot bring a file up to date

Every state in which a file Pi loads could stay older than its sources ends in one line naming the plugin,
the reason and what the run will load,
printed on the start's standard error and kept in `pi-plugins-refresh.txt` of the run folder,
where a batch entry that succeeded still carries it.
A start is never refused for any of them.

- A commit no reader could read:
  `could not read the commit <checkout> stands at (<what git said>), so no built file was checked or rebuilt, and this start loads the files that are there`.
  Before this change that state printed nothing and a test asserted the silence.
- A working tree holding changes no commit covers:
  nothing is built,
  because a build reads the tree and would put another writer's unfinished work into the files every
  Pi on the machine loads,
  and the line says how many paths there are and what the files were built for.
- An install that was not made from the checkout's lock file
  (`node_modules/.pnpm/lock.yaml` differing from `pnpm-lock.yaml`):
  nothing is built,
  and the line says so.
- A manifest no reader could read;
  a build that failed,
  naming `mise run //<the plugin's own folder>:build`;
  a build that exited 0 and left no file,
  which is a failure because Pi drops a plugin whose entry is missing;
  a claim that could not be made;
  another start still rebuilding at the bound;
  and anything else this work did not expect.

A built file whose bytes are not the record's is rebuilt even when the commit has not moved,
which is the state a hand rebuild,
a deletion or another tool's write leaves.

A merge that lands between the first check and the unit's start is covered by asking the same question again just before
the unit starts;
both answers print,
and the run folder keeps both.

## The closure gate that was proposed and not built

A gate that rebuilt a plugin only when a move of `main` touched a folder in its workspace dependency closure,
plus the two lock files,
and rebuilt everything when a manifest could not be read,
was measured and left unbuilt.

Measured on 2026-11-30:
first-parent moves of `main` in 24 hours,
18 plugins,
and each plugin's closure read from every `package.json` under `package/` whose `workspace:*` entries name another
package,
once over `dependencies` and once with `devDependencies` and `peerDependencies` added:

- it would have rebuilt after 6 moves (dependencies only) or 9 moves (dev and peer added) of 234 in a day,
  against 104 today;
- the one undeclared workspace import found in 5 963 scanned source files is in a package no plugin inlines,
  so the manifest edges are complete for the plugins as they stand.

It was not built because it cannot be shown never to leave a bundle older than its sources:

- the build reads root files that no manifest closure names.
  `.browserslistrc` decides `transform.target` for every bundle
  (`package/config/rolldown/src/browserslist-targets.ts`,
  and `transform: { target: [...target] }` in `package/config/rolldown/src/index.node.ts`),
  and it is neither under `package/` nor a lock file,
  so a move that changes it changes every bundle while the gate rebuilds none.
- the build reads the installed `node_modules`,
  whose state a commit does not name,
  which is why this round asks that question of every start instead.
- a per-plugin gate needs a per-plugin record of the commit each file was built at;
  one commit for all of them leaves a plugin whose build failed looking current at the next commit.

What would make it safe:
those root files in the gate's own path list,
the install state as this round reads it,
a per-plugin record,
and a measured arm showing a bundle changed with nothing in its closure having moved.
Until then,
rebuilding everything after a move is the shape that cannot silently skip a plugin.

## What does not work

### Pointing `pi.extensions` at `./src/index.ts` for every plugin

Measured in section `Pointing pi.extensions at ./src/index.ts for every plugin`:
six of seventeen fail to load,
because Pi's `@earendil-works/pi-ai` alias swallows every subpath the workspace's shared packages import.
The ten that load would load the merged source directly and cost nothing to keep current,
so this is the shape to return to once Pi's alias maps subpaths,
or once those imports stop naming them.
Doing it for ten plugins and not the other six would leave the plugin this defect was found on among the six.

### Deciding staleness from a plugin's own `src/`

The five plugins above changed bytes with no file of their own newer than the built file,
because each inlines sibling packages' source.
A test on the plugin's own folder alone reports them current when they are not.

### Trusting the times alone

A commit a minute after a build usually leaves the same bytes:
on 2026-11-30 `bash-poke` and `qwen-token-plan-individual` were a minute or less from their built file's time,
and rebuilding showed `bash-poke` unchanged and `qwen-token-plan-individual` changed.
Times say where to look;
only a build or a recorded module graph says what is stale.

### Keeping the built files in Git

`doc/decision/dist-in-git.md` decides that committed bundles exist for the Claude Code plugins' marketplace only,
and "The general `no dist in git` default for the rest of the workspace stays in force".
Committing these files would make a merge carry the bundle,
which is exactly the property wanted,
and the decision in section `Keeping the built files in Git` forbids it.

## Upstream filing decision

The question the brief asked:
is any of this Pi's own defect,
or only this repository's layout.

Two claims,
and they differ.

1. **A plugin loaded from a built file that nothing rebuilds is this repository's layout.**
   Pi does what its manifest contract says:
   it loads the path `pi.extensions` names,
   it needs no build,
   and it documents TypeScript source as a supported entry (`docs/extensions.md:211`,
   `:298`).
   Whoever writes the manifest decides whether Pi reads a build product.
   Nothing to file.
2. **The `@earendil-works/pi-ai` alias that swallows real subpath exports is Pi's defect.**
   `loader.js:73` maps `@earendil-works/pi-ai` to one file,
   jiti applies that key to every specifier that begins with it,
   and `@earendil-works/pi-ai`'s manifest exports `./api/*` and `./utils/*`.
   An extension that imports one of those documented-by-exports subpaths from TypeScript source cannot load.
   That is a defect in Pi and not in the extension.

The six constraints,
walked:

1. Is it really upstream's fault?
   Yes,
   for the second claim:
   the alias is Pi's,
   the shadowing is visible in Pi's own loader,
   and the specifier is a real export of the installed package.
   No,
   for the first.
2. Can upstream fix it?
   Yes:
   an alias entry for a package root leaves its subpaths alone,
   or the map gains a prefix entry for a package directory.
   It is a small change in `getAliases`,
   not an architectural limit.
3. Are they supporting this use case?
   Pi documents TypeScript extensions and a package whose entry is `./src/index.ts`,
   so an extension importing its host's own package from source is the documented shape.
   Whether they support importing pi-ai subpaths from an extension is not stated either way in
   `docs/extensions.md`'s "Available Imports" list,
   which names five specifiers and not the wildcard exports.
4. Would the repo welcome our contribution?
   Not checked.
   No `CONTRIBUTING.md`,
   issue template or maintainer response of `@earendil-works/pi-coding-agent` was read for this record,
   and a search would be needed before any filing.
5. Is a duplicate already there?
   Not searched.
   The installed tree holds no issue list.
6. Can we tell the maintainers something they do not know?
   Yes,
   with the six-line reproducer in section `Upstream filing decision` and the seven-word fix,
   if 4 and 5 pass.

Decision:
a draft,
not filed.
Constraints 4 and 5 are unchecked,
filing is an external action this round has no authorization for,
and the defect costs this repository nothing once its plugins load from a built file,
which they do.

## What landed in this repository

The driver's start brings the built files up to the commit `main` stands at:
`package/pi-shared/subagent-driver/src/bringing-the-built-files-of-the-pi-plugins-up-to-date.ts`,
`src/building-every-pi-plugin-that-owes-a-build.ts`,
`src/built-files-of-the-pi-plugins.ts`,
`src/reading-the-plugin-packages-of-a-checkout.ts`,
`src/the-record-and-the-claim-of-a-pi-plugins-refresh.ts`,
wired in `src/start-pi-run-in-a-worktree.ts` before the question about Pi and again before its unit starts,
and reachable by hand as `mise run //package/pi-shared/subagent-driver:refresh-pi-plugins`.

The set of plugins is read from the checkout (every `package.json` below `package/` whose `pi.extensions` names a
built entry),
so the plugin at `package/search-fetch/pi-plugin` is covered;
a commit no reader could read,
a working tree holding uncommitted changes under `package/`,
an install not made from the checkout's lock file,
a built file whose bytes are not the record's,
and a build that left no file each end in one line named in section `What landed in this repository`.
Its limits are stated where they are built:

- a person's own Pi session is covered only once a run has started after the merge,
  or once that task is run;
- the builds are rolldown's own,
  so a package whose `build` task adds a gate does not get that gate here
  (`agent-settled-notification` adds one);
  the start's question about Pi still loads every plugin and reports one that cannot load;
- a plugin a Pi loads from outside the checkout is not built and nothing is said about it,
  because the refresh reads the checkout's manifests and never the account's settings,
  so it never learns that such a plugin exists;
- a session started before a merge keeps the code it loaded.

What the refresh reads,
and what it says in every state it cannot mend,
is `package/pi-shared/subagent-driver/README.md`,
"The built files Pi loads".

The gate read of the questions this work answered is kept beside this record:
`a-merged-change-to-a-pi-plugin-is-not-loaded-because-pi-loads-a-built-file-nothing-rebuilds-evidence/gate-read-of-2026-11-30-a-second-pass-read.md`,
unchanged but for the line breaks the repository's Markdown linter asks for;
it was searched first for a host name,
an address,
an account name and any path under `~/.pi` (see the round's report).
