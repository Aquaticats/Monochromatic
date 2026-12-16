```text
NAME: monorepo-task-cli-every-shim-a-command-is-started-from-runs-the-source-or-says-why-not
KIND: fix
ISSUES: 6660
TITLE: Every command whose `node_modules/.bin` shim names a built copy runs its own source instead, or carries a written reason it cannot.
 CPU: 800
MEMORY: 16G
QUOTE: package/mvm/cli/doc/what-the-mvm-command-runs.md :: No build output sits between the command and its code, so there is nothing to compare, nothing to refuse, and no window in which a merge can leave a run on older code.
QUOTE: package/mvm/cli/doc/what-the-mvm-command-runs.md :: Node refuses TypeScript under `node_modules`, so a `bin` naming `src/cli.ts` works only where the package is never installed from a registry, which is what `private: true` states
QUOTE: package/mvm/cli/doc/what-the-mvm-command-runs.md :: the build would record a digest of its inputs and the command would compare it at start.
QUOTE: package/mvm/cli/doc/what-the-mvm-command-runs.md :: pnpm rewrites a shim only on install, so without the launcher every worktree made before that install would keep running its old bundle.
QUOTE: package/mvm/cli/README.md :: `dist/final/node/cli.mjs` is a launcher for that source, never a copy of the program:
QUOTE: package/mvm/cli/src/the-mvm-command-runs-the-source-beside-it.unit.test.ts :: This file holds the control: it fails when the manifest is pointed back at a built copy, and it fails when the built entry a shim an older install wrote names stops leading to the same source file.
REPORT: the list of shims that name a built copy, measured with the command, and for each command what you changed or the reason it cannot take the fix; the launcher decision with its ranking; each guard red and then green; what each command answered when started; the packages you could not exercise and why; the tasks run
```

BODY:

## What this is

People and agent rounds here run their tools as `node_modules/.bin/<name>`:
the shims `pnpm` writes from each package's manifest `bin` field.
Twenty of those shims name a built copy under a package's `dist` folder,
which means a shim can run code older than the source beside it.
That is not hypothetical:
on 2026-11-28 it cost two days of a decision recorded as shipped,
because `node_modules/.bin/mvm` reached a build made before free page reporting landed,
and six guests were made without it (issue 6655).

How the stale copy arrives:
`git worktree add`,
run through this repository's wrapper,
fills a new worktree from the checkout's ignored files,
so a worktree inherits `dist` folders and `.bin` shims as the checkout last built them.
Nothing rebuilds them,
a merge into the worktree changes the source and not the copy,
and the copy's file times are its own,
so comparing times says nothing.

`mvm` was fixed,
and its own record is the model for every other command:
`package/mvm/cli/doc/what-the-mvm-command-runs.md`.
Three things in it matter here.

- **The chosen shape**:
  the manifest's `bin` names `src/cli.ts`,
  and the build writes `dist/final/node/cli.mjs` as a launcher that imports that source,
  so a shim an older install wrote still reaches the source.
  The record's own sentence:
  "No build output sits between the command and its code,
  so there is nothing to compare,
  nothing to refuse,
  and no window in which a merge can leave a run on older code."
- **Its limit**:
  "Node refuses TypeScript under `node_modules`,
  so a `bin` naming `src/cli.ts` works only where the package is never installed from a registry,
  which is what `private: true` states".
  A package that is ever published needs a check of another kind,
  and the record weighs the one it would want:
  "the build would record a digest of its inputs and the command would compare it at start."
- **Its one unclosed state**:
  "pnpm rewrites a shim only on install,
  so without the launcher every worktree made before that install would keep running its old bundle."
  The launcher is what closes it,
  and a `pnpm install` in a worktree is banned for your round,
  as it was for that one.

The control that holds `mvm`'s fix is `package/mvm/cli/src/the-mvm-command-runs-the-source-beside-it.unit.test.ts`:
it fails when the manifest is pointed back at a built copy,
and it fails when the built entry a shim an older install would name stops leading to the same source file.

What the issue asks for,
in its own words:

> Asked for:
> for each command,
> the fix `mvm` got or a reason it cannot have it.

and the two limits it names:

> Two limits the fix round named:
> Node refuses TypeScript under `node_modules`,
> so a package published to a registry must ship a built copy and needs a check of another kind;
> and a worktree made before a command's first launcher build still holds the old shim and the old bundle until that command is built once in the checkout.

This brief covers the shims.
The nine committed plugin bundles that a Claude Code plugin loads are a different shape and a different round's brief,
which sits beside this one.

## Your task

One thing:
every shim that names a built copy runs the source beside it,
or carries a written reason it cannot.

1. **Measure the list yourself**,
   and put the command and its answer in your report:
   `grep -l 'dist/final/node' node_modules/.bin/* | xargs -n1 basename | sort` answers the shims that name a built copy today;
   `grep -l 'src/.*\.ts' node_modules/.bin/* | xargs -n1 basename | sort` answers the ones that already name a source (on `main` at `cb598640aa` that was three:
   `mvm`,
   `mvm-scan-a-branch` and `spawn-claude`).
   A command the issue lists but your measurement does not find,
   or the other way round,
   is a sentence in your report:
   the issue's count was taken on 2026-11-28.
2. **For each command,
   decide,
   and say why**:
   the `mvm` fix,
   or a reason it cannot have it.
   - The fix is three things together:
     the manifest's `bin` names the package's TypeScript entry,
     the build writes a launcher at the path the old shim names,
     and a control holds both.
     `package/mvm/cli` is the worked example of all three (`package/mvm/cli/package.json`,
     `rolldown.node.config.ts`,
     and `the-mvm-command-runs-the-source-beside-it.unit.test.ts`),
     and `package/claude-code-plugin/source` is the second shape the pattern is already in.
   - A package whose manifest is not `private: true`,
     or which is packed and published,
     cannot take it:
     say so with the manifest's own line,
     and give it a check of another kind or the reason there is none.
   - A command whose entry is not a program of its own (a task body,
     a filter that reads stdin,
     a script whose only job is to start another package's build) gets its reason in one sentence each.
3. **One decision,
   made once**:
   the launcher `mvm` uses is written in `package/mvm/cli/rolldown.node.config.ts` as `theCommandRunsTheSourceBesideItPlugin`,
   and it is that package's own.
   Twenty packages need the same thing.
   Weigh copying it into each package's build config against lifting it into `@monochromatic-dev/config-rolldown` as one export,
   until each candidate's disqualifying problem shows,
   rank them by what each gives the repository (twenty copies that drift against one export every package can adopt),
   with the reason for every adjacent pair,
   and take the one that needs no decision the project has not made.
   Record what you chose and why beside the code that does it.
4. **The control,
   per package or once**,
   following `mvm`'s:
   it reads the manifest's `bin`,
   and for a shim an older install would have written,
   it reads the built entry and asserts it imports exactly the source file.
   A repo-wide control that walks every package with a `bin` is one shape;
   one per package is the other.
   Either way it must go red when a manifest is pointed back at a built copy and when a launcher is replaced by a real bundle,
   as `mvm`'s does,
   and your report quotes both reds.
5. **`package/mcp/mvm`'s own `bin`** belongs here:
   it names `dist/final/node/index.mjs`,
   its manifest is `private: true`,
   and its build bundles `@monochromatic-dev/mvm-cli` into itself,
   so a built copy of it holds `mvm` as it stood at that build.
   Take the fix or give the reason,
   and say which in your report.
6. **Verify without an install.**
   A `pnpm install` cannot run in your worktree,
   so the shim in `node_modules/.bin` keeps naming whatever the checkout last built.
   What you can verify,
   and must:
   the manifest,
   the built entry your build writes,
   and the command's own start.
   Start each command once in the cheapest way its source shows is read-only (`--help`,
   or a subcommand that prints and returns),
   after reading that source to be sure the start changes nothing:
   no `wg` change,
   no browser,
   no terminal,
   no agent session,
   no timer installed on this machine.
   A command whose cheapest start would act gets no start,
   and your report says so and why.
   Then say,
   per command,
   what its start printed and which file the process ran.

## What the work has to meet

- **Every shim accounted for.**
  A line per command in your report,
  in words rather than pipes (rule `MD5` of `AGENTS.md`):
  the command,
  the entry its shim named before,
  the entry it names after,
  and whether it runs a source,
  a launcher,
  or a built copy with a reason.
- **The reds first.**
  Rule `GFP` of `AGENTS.md`:
  a control proves nothing until it is shown to fail.
  For each control you add,
  show it red against the manifest as it stands,
  and green after the change.
- **The build writes the launcher,
  and a build is idempotent**:
  two builds in a row leave the same bytes at the launcher's path (a digest before and after,
  in your report).
- **Nothing a person types changes shape**:
  the command's own words and options stay what they were;
  only the file the shim reaches changes.
- **What a person sees afterwards**:
  each command still answers,
  and a worktree that merges after that command's build runs the merged source.
  The second half is what your manifest-plus-launcher control shows;
  say plainly that the shim in your own worktree could not be rewritten without an install,
  so the shim's own path was proven by reading it and by running the entry it names.

Run once after your last change,
from your worktree's root,
each in a scope of its own as your rules require,
for every package you touched:

```sh
# run in the worktree root, once per package you changed
mise run //package/<path>:build
mise run //package/<path>:lint
mise run //package/<path>:test:unit
```

`<path>` is the package's path under `package/`,
for example `monorepo-task/cli` or `css/cli`.
Do not run the repository's whole build,
lint or test aggregate,
and do not run a task that starts a container or a guest for this.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written;
read it before your first edit.
Each package's `README.md` and the record beside it are its own account of what its command does;
`package/mvm/cli/doc/what-the-mvm-command-runs.md` is the worked example of a decision like this one and is the shape to follow when you write down what you chose.

## What your report must say

- the two measured lists,
  with the commands,
  and any difference from the issue's twenty;
- per command:
  the entry before and after,
  whether it runs a source,
  a launcher or a built copy,
  and the reason where it cannot take the fix;
- the launcher decision,
  the candidates with what each gives up,
  the ranking and every adjacent pair's reason,
  and what you built;
- each control,
  red and then green,
  with the output of each,
  including a launcher replaced by a real bundle;
- what each command answered when started,
  which file its process ran,
  and every command you did not start and why;
- the two builds' digests of one launcher,
  showing a build is idempotent;
- the tasks you ran and what they answered,
  and what you did not verify,
  and why.
