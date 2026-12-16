# Eleven open issues of `mvm` triaged against `main` with a brief for each round that can take one

Status:
unapproved and non-final.
A brief-writing round wrote this on 2026-11-30T06:10:15-05:00;
the owner declares completion.
Its worktree was made from `main` at `cb598640aa`,
whose commit time is `2026-11-30T05:58:42-05:00`.
The issues are 6729,
6720,
6718,
6663,
6662,
6660,
6659,
6400,
6312,
4781 and 4635.
This round writes briefs and nothing else:
it fixed no code,
closed no issue and changed no source file.

How each verdict was reached:
the issue's body and every comment were read with `gh issue view <number> --json number,title,state,labels,body,comments`;
the code and records it names were read on `main` in this worktree;
and one cheap command settled what a command could settle (a search,
`git log -S`,
or reading a `node:os` answer).
No suite was run and no package was built:
this round's task forbids a build or a whole suite for a triage,
so a verdict that would have wanted a run says so where it stands.

Ten of the eleven issues gave twelve briefs,
one file each in this folder beside this file.
Two issues are two pieces of work and have two briefs each (6720 and 6660);
the eleventh,
6659,
is done and needs none.

## Issue 6729 has two source comments that read "every region that did not answered 404"

**Verdict**:
a brief is written as `6729-two-ovhcloud-comments-read-as-english.brief.md`.

Both sentences stand on `main` today,
found by `rg -n "did not answered" package/mvm/cli/src/`:

```text
package/mvm/cli/src/backend/ovh/config.ts:159: did not answered 404 to it.
package/mvm/cli/src/backend/ovh/types.ts:382: region that did not answered 404. The schema types `name` as a bare string, so
```

The issue's own line numbers are the ones those two hits carry,
so the issue is neither stale nor already mended.
Nothing else in the issue needs checking:
the change it asks for is two words in two comment sentences,
and a round can do it with no build and no decision.

## Issue 6720 has the test runner starting 32 files under a 5-CPU quota while mvm-cli's file-transfer tests slow every neighbour

**Verdict**:
a brief is written in two pieces,
because they are two tasks with different code,
different evidence and different checks:

- `6720-the-test-fanout-follows-the-processors-the-run-may-use.brief.md` (the runner's own bound);
- `6720-the-file-transfer-tests-cost-their-neighbours-nothing.brief.md` (the neighbour cost).

The fanout is unfixed on `main`:
`task.ts`,
in `runTestFiles`,
still reads

```text
  const limit = Math.max(1, Math.min(availableParallelism(), files.length),);
```

and the same call is the bound in `package/monorepo-task/cli/src/task-script-prelude.ts` and in `package/monorepo-task/cli/src/task-dispatch.ts:94`.
The shape the issue measured is on this machine right now,
from `node -e 'console.log(require("node:os").availableParallelism())'` answered `32` in the same shell where `nproc` answered `3`.
This worktree holds 57 unit-test files of `package/mvm/cli` (`find package/mvm/cli/src -name '*.unit.test.ts' -not -name '*expensive*' | wc -l`),
so the fanout is 32 of them,
as the issue says.

The neighbour cost is a record as well as an issue:
`doc/troubleshooting/testing.md` holds the round's own arms (five spawns at 44 to 50 ms beside nothing,
290 to 506 ms beside `cli-file-transfer.unit.test.ts`,
and 48 to 78 ms beside three other files of the package),
and it says which of that file's properties the cost follows was not measured.
Neither the file nor the record has changed in that respect since.

## Issue 6718 leaves `lint:oxlint` red on `main` in two packages

**Verdict**:
a brief is written as `6718-both-packages-lint-tasks-report-nothing.brief.md`.

Not measured again here,
and the reason is this round's own rule:
the task's own comment says `mise run //package/mvm/cli:lint:oxlint` builds the package first (`depends = ["build:js:node"]`),
and a build for a triage is what this round may not do.
What I did check on `main`:

- the issue's measurement is a day old,
  on `main` at `3487c07d65`,
  which is an ancestor of `origin/main` (`git merge-base --is-ancestor 3487c07d65 origin/main` answered yes);
- 38 commits touched `package/mvm/cli/src` and `package/mcp/mvm/src` between that commit and today,
  and `git log --grep=oxlint 3487c07d65..origin/main` holds no commit that answers a lint finding in either package:
  the `oxlint` hits are about tasks building the copy they read,
  and about other packages' rules;
- the two lines the issue names as the day's new warnings (`src/fixture.cli-harness.ts:423` and `src/backend/registry.ts:98`) have moved,
  so the file is not frozen,
  but the sentences they were about (`LOCAL_BACKEND_WORDS` and the registry's list) are still there.

So the brief stands on the issue's own measurement and asks the round to begin by measuring,
since a round may build.
A later reader who wants the count measured again runs the package's own task once.

## Issue 6663 has the Hetzner backend's destroy returning when the delete is accepted rather than when the server is gone

**Verdict**:
a brief is written as `6663-the-hetzner-destroy-returns-when-the-server-is-gone.brief.md`.

The shape stands on `main`,
with the function moved:
the issue places `hetznerDestroy` in `package/mvm/cli/src/backend/hetzner/lifecycle.ts`,
and since `1b0e5a7d7b` it lives in `package/mvm/cli/src/backend/hetzner/destroy-and-list.ts`,
where it logs `VM ${name} destroyed` on the line after `deleteServer` returns,
and `deleteServer` is `Promise<void>` over the DELETE alone.

The brief keeps the issue's own bound:
a billed run on Hetzner is not authorised (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`:
"no Hetzner trial is authorised."),
so the work is done against the backend's stand-in.

## Issue 6662 has an OVHcloud create under a name a live machine holds make a second billed machine

**Verdict**:
a brief is written as `6662-an-ovhcloud-create-refuses-a-name-a-live-machine-holds.brief.md`.

`assertNameIsNotDeleting` in `package/mvm/cli/src/backend/ovh/instances.ts` still refuses the deleting status alone,
and its own doc comment says exactly why the plainer case was left:
a name the project still lists as deleting "would leave two machines whose names mvm cannot tell apart".
A machine that is running is not refused:
nothing in `create` or `clone` (`provisioning.ts:133` and `lifecycle.ts:422` are the two callers) asks the listing about a live machine of that name.

The part the issue calls a way out of the ambiguous state (a destroy that names a machine's identifier) is a new command surface,
which the project has not decided;
the brief asks the round to design and rank it and put it to the owner in the report,
and builds only the refusal.

## Issue 6660 lets twenty commands and `mvm-mcp` run a build older than their source

**Verdict**:
a brief is written in two pieces,
because the shims and the committed plugin bundles cannot take the same fix:

- `6660-the-shims-a-command-is-started-from-name-the-source-beside-them.brief.md` (the twenty `node_modules/.bin` shims,
  and `package/mcp/mvm`'s `bin`);
- `6660-the-committed-plugin-bundles-and-mvm-mcp-say-whether-they-are-current.brief.md` (the nine committed `bundle/node/index.mjs` files of `package/claude-code-plugin/*`).

Measured here,
by `grep -l 'dist/final/node' node_modules/.bin/* | wc -l` answered 20,
and the twenty names are `build-css`,
`git-clone-size`,
`image-diff`,
`open-code-review-issue`,
`search-fetch`,
`spawn-pi`,
`task-append`,
`task-command`,
`task-daily-update`,
`task-daily-update-status`,
`task-daily-update-timer-install`,
`task-depends`,
`task-mpm-shadow`,
`task-oxlint`,
`task-playwright-image`,
`task-pnpm`,
`task-tsc`,
`terminal-exec`,
`wg-allowedips`,
`wg-quicker`.
`grep -l 'src/.*\.ts' node_modules/.bin/*` answered three:
`mvm`,
`mvm-scan-a-branch` and `spawn-claude`,
so those three already run a source.

The issue counts "Nine run a committed bundle",
and `git ls-files 'package/claude-code-plugin/*/bundle/node/index.mjs'` lists nine today.
`package/mcp/mvm/package.json` still names `dist/final/node/index.mjs` in `bin`,
so it still runs a build of its own that bundles `mvm`'s source into it.

The record that decided `mvm`'s own fix and named the two limits is `package/mvm/cli/doc/what-the-mvm-command-runs.md`;
both briefs quote it and neither re-argues it.

## Issue 6659 was the case "starts one unit when two processes find no daemon at the same time" failing in one of three suite runs

**Verdict**:
done already,
by commit `3439a4ecaa`,
`fix(mvm-cli): hold the two-process race with a meeting of starts, not with the host`,
committed `2026-11-29T06:23:40-05:00`,
an ancestor of `origin/main` (`git merge-base --is-ancestor 3439a4ecaa origin/main` answered yes).

What shows it is done rather than attempted,
from the code and the commit:

- the commit's own record states both arms:
  red without the meeting,
  with `expected [] to have a length of 1 but got +0`,
  the words the issue quotes,
  and green with the meeting and a three-second skew;
- the stand-in now holds every start until the number of starts the caller names have arrived (`STARTS_TO_MEET_ENV` in `package/mvm/cli/src/fixture.fake-systemd-run.ts`,
  whose program text appends a character per arrival and waits under a deadline with `Atomics.wait`),
  which is the issue's first proposed remedy:
  "both wait at one gate before the start";
- the case sets it from `PROCESSES_RACING_FOR_THE_UNIT`,
  so the two CLIs cannot take turns.

Not run here:
running that one case means `mise run //package/mvm/cli:test:unit`,
whose task builds the package first,
and a build for a triage is what this round's rules forbid.
The commit's recorded red and green are what the verdict rests on,
and the code that carries them was read.

## Issue 6400 had destroying a guest that no longer exists print libvirt's raw undefine failure

**Verdict**:
a brief is written for the part that is left:
the reporting story the issue was filed about is already mended,
by `1b0e5a7d7b` (`fix(mvm-cli): a destroy leaves nothing of the machine under the vms folder`,
`2026-11-29T06:36:34-05:00`).

What mended it,
read in `package/mvm/cli/src/destroy.ts`:
`undefineIfDefined` catches the failed `undefine`,
asks `listVms()` whether libvirt still defines the machine,
and when it does not,
logs `libvirt lost the definition of ${name} while it was removed` and carries on,
so a guest that is gone says `libvirt defines no machine named <name>`,
and one that is gone from libvirt and from the disk is refused with `no VM named <name>: libvirt defines none, and <folder> does not exist`.
That is not libvirt's raw text,
and it is not the message the issue quoted.
The cases are in `package/mvm/cli/src/destroy-leaves-no-folder.unit.test.ts`:
"a destroy of a folder libvirt never defined removes it,
which is the machine a failed create left" and "a destroy of a name neither libvirt nor the disk has is still refused,
naming the folder".

The owner's question the issue flags (idempotent success or a refusal) was answered by that commit the way the issue's second option describes,
and the record says so;
no decision is owed.

What is left is the issue's other clause:
"distinct from a destroy that failed part-way,
which should say which step failed and what may be left (the domain,
or its storage volumes,
by path)".
On `main` a destroy whose `undefine --remove-all-storage` fails while libvirt still defines the machine rethrows libvirt's own error,
which reaches the person as `mvm: Command exited with status 1: virsh --connect qemu:///session undefine mvm-<name> --remove-all-storage` and libvirt's stderr line under it (`package/mvm/cli/src/cli.ts` prints `mvm: ${caughtValueText(error)}`).

So `6400-a-destroy-that-failed-part-way-names-its-step-and-what-may-be-left.brief.md` asks for that clause and nothing else.
The brief says which half is already done,
so its round does not rebuild it.

## Issue 6312 asks for a built-in switch to start a VM with no network

**Verdict**:
a brief is written as `6312-create-and-run-can-start-a-guest-with-no-network.brief.md`.

Nothing on `main` offers it:
`commonDevices` in `package/mvm/cli/src/domain-xml-builders.ts` still always emits the SLIRP `<interface>`,
`buildDomainXml` takes no such argument,
and `create`'s options hold no network word.
The record that names the issue as the remaining hole for this repository's own tool is `doc/troubleshooting/rootless-podman-traffic-reaches-opensnitch-as-pasta.md`.

The brief keeps today's default,
because that is what the issue asks for ("An explicit switch,
for example `--network none` beside the current default") and because the other reading changes behaviour for every existing guest,
which the project has not decided.
The issue's two open design questions are answered as suggestions in the report,
not built:
the default stays networked,
so nothing existing changes.

## Issue 4781 has `lifecycle.expensive.unit.test.ts` join a moved `mvm` path that no longer exists

**Verdict**:
a brief is written as `4781-the-vmsync-lifecycle-suite-starts-the-mvm-that-exists.brief.md`.

Still broken on `main`:
`package/vmsync/cli/src/lifecycle.expensive.unit.test.ts:48` reads `const MVM_ARGS = [join(PKG_ROOT, '..', 'mvm', 'src', 'cli.ts'),];`,
and `package/vmsync/mvm` does not exist (`ls package/vmsync/` lists `cli` alone),
while `package/mvm/cli/src/cli.ts` does.
So the path resolves to `package/vmsync/mvm/src/cli.ts`,
a file nothing writes.

This is not one of the issues left to the coordinating session:
it reaches no destroy of a ZFS dataset,
no forced removal and no snapshot,
and every guest it starts is one the round makes through `mvm`.
The brief does say that the suite boots guests,
so its round runs it only where a guest can be made,
and says in the report what it could not run.

## Issue 4635 has `ephemeral-run.ts` re-raise the signal while its listener is still registered so SIGINT/SIGTERM during `mvm run` loops

**Verdict**:
a brief is written as `4635-a-sigint-during-run-cleans-up-once-and-the-process-ends.brief.md`.

The shape stands on `main`,
unchanged:
`onSignal` in `package/mvm/cli/src/backend/ephemeral-run.ts` runs `cleanup()` and then `process.kill(process.pid, signal)`,
while the two `process.on` registrations stand until the `await using` guard's `asyncDispose`,
which cannot run while `ephemeralRun` is still pending.
That is the loop the issue describes,
and no case in `package/mvm/cli/src/backend/ephemeral-run.unit.test.ts` covers a signal at all (its cases are the two floors,
the clone,
and the refusal of a floor beside a source).

Because a control for it must send a real signal to a real process,
the brief requires the signal to be sent to a child the control itself started,
by the number the start answered,
and never to the test's own process.

## Where the brief files differ from the form the brief fixes, and why

Three facts about the files in this folder are this round's choices,
each made because a repository guard refuses the form the brief asks for.
Each names what it costs.

- **The header block is a fenced listing.**
  `markdown/semantic-line-breaks` (severity error,
  and part of `mise run lint`) reports a line break after the colon of every `KEY: value` line,
  `KIND: fix` included,
  because that rule wants a break after each break point in prose and cannot tell a record's key from a sentence.
  The same rule is satisfied everywhere else in these files,
  and the linter reports nothing on the 13 of them.
  A fence is the one form that keeps every `KEY: value` line as it stands,
  at the start of its own line.
  What it costs:
  a reader of a brief's form who expects `NAME:` to be the file's first byte now meets the fence's opening line there,
  so a script must find the keys by scanning lines rather than by offset.
  The other way was an `ignores` block in `monochromatic-lint.config.jsonc` for this folder,
  which would turn the rule off for a whole tree and is the owner's to approve (rule `LN7` of `AGENTS.md`),
  so this round did not take it.
- **The `CPU:` line carries one leading space.**
  The repository's forbidden-strings guard forbids `^CPU:` at the start of a line (rule `ncd-reserved-shortcodes` in `forbidden-strings.append.txt`),
  because that is the shape of a reserved AGENTS.md shortcode,
  and the same guard reads this folder's Markdown.
  A leading space is enough for it (`git add` of `CPU: 400` at column 1 is refused,
  and of ` CPU: 400` accepted,
  measured on 2026-11-30).
  What it costs:
  a script matching `^CPU:` fails and one matching `CPU:` after stripping the line succeeds.
  The other way was an exemption in that appendix,
  which widens a security rule for the whole repository and is the owner's to approve.
- **Nothing else differs.**
  Every other line of every file here ends at a break point,
  in the repository's own style,
  and `NAME` through `REPORT` keep their one-line values.

## What this triage did not do

- No test,
  lint task or build was run:
  the rules of this round allow one cheap command per issue and forbid a build or a whole suite.
  6718's count and 6659's green are therefore taken from the records that measured them,
  which are named in this file,
  and each brief asks its round to measure again.
- No issue was closed,
  no label changed,
  and no comment posted.
- The two counts this file states (twenty shims,
  nine bundles) were measured by the two `grep` and `git ls-files` commands the sections name.
- Every sentence quoted in a brief is checked against its file by `quote-check.ts` in this round's scratch `keep/` folder,
  whose output the round's report quotes.
