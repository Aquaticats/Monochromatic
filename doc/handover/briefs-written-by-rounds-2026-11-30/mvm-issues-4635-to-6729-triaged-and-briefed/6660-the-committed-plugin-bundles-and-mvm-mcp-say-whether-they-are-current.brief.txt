```text
NAME: claude-code-plugin-the-nine-committed-bundles-and-the-mcp-server-say-whether-they-are-current
KIND: fix
ISSUES: 6660
TITLE: The nine committed Claude Code plugin bundles and `package/mcp/mvm`'s own built entry state whether they hold the source beside them, and a stale one is refused rather than shipped.
 CPU: 800
MEMORY: 16G
QUOTE: package/claude-code-plugin/cost-dismissal/rolldown.node.config.ts :: Overrides the shared output directory because committed plugin bundles live
QUOTE: doc/decision/dist-in-git.md :: Claude Code copies the plugin source into a per-user cache
QUOTE: doc/decision/dist-in-git.md :: Claude Code does not automatically run `npm install`, `pnpm install`, a `prepare` script, or any other package manager step on the cached copy.
QUOTE: package/claude-code-plugin/README.md :: Committed bundled entry; what marketplace install runs
QUOTE: package/mcp/mvm/package.json :: "mvm-mcp": "dist/final/node/index.mjs"
REPORT: whether the issue held for each of the ten entries and what showed it, the candidates for refusing a stale artifact with the ranking, the control red and then green with the byte-level evidence, what each plugin and the MCP server answered when run, the tasks run, and what you did not verify
```

BODY:

## What this is

Two kinds of artifact in this repository are committed or shipped as a built file,
so a merge that changes the source and not the artifact leaves the artifact holding code older than the source beside it.
This brief is about those two kinds;
the twenty `node_modules/.bin` shims are a different shape and a different round's brief,
which sits beside this one.

**The nine Claude Code plugin bundles.**
`package/claude-code-plugin/*/bundle/node/index.mjs` is committed,
and the plugin's `.claude-plugin/plugin.json` runs it through `${CLAUDE_PLUGIN_ROOT}`.
Why it must be committed is decided and recorded:
`doc/decision/dist-in-git.md` says Claude Code "copies the plugin source into a per-user cache" and "resolves `${CLAUDE_PLUGIN_ROOT}` to that cache path",
so there is no install step on the cached copy that could build anything.
Each plugin's build writes into `bundle/node` for that reason,
which its own `rolldown.node.config.ts` says.
The nine commands are `ccbof`,
`cccd`,
`cccr`,
`cccs`,
`ccgr`,
`ccpt`,
`ccsr`,
`ccssh` and `cctt`.

**`package/mcp/mvm`.**
Its manifest's `bin` names `dist/final/node/index.mjs`,
and its build bundles `@monochromatic-dev/mvm-cli` into itself,
so the built server holds `mvm` as it stood at that build.
A merge that changes `mvm` leaves the server's copy behind,
and nothing says so.

What the issue records,
in its own words:

> Nine run a committed bundle (`package/claude-code-plugin/*/bundle/node/index.mjs`):
> `ccbof`,
> `cccd`,
> `cccr`,
> `cccs`,
> `ccgr`,
> `ccpt`,
> `ccsr`,
> `ccssh`,
> `cctt`.
> A checkout carries those,
> so a worktree gets the one its branch names,
> and a commit that skips the rebuild still ships an old one.

> `mvm-mcp` bundles `mvm`'s source into its own build,
> so it holds `mvm` as it stood at its own last build.

and the limit that decides the shape of any answer:

> Node refuses TypeScript under `node_modules`,
> so a package published to a registry must ship a built copy and needs a check of another kind

For the plugins,
the artifact is not under `node_modules` and the reason it cannot run source is different and stronger:
the cache Claude Code keeps has no `node_modules` and no build step,
and the plugin runs the one file `plugin.json` names.
So this brief does not ask for the `mvm` fix;
it asks for the check the issue names as the answer for an artifact that must be built.

## Your task

One thing:
a stale committed artifact is refused rather than shipped,
for these ten entries.

1. **Measure the state today.**
   For each of the nine bundles,
   and for `package/mcp/mvm`'s built entry,
   say what the committed file holds and whether it matches the source beside it.
   A bundle is minified,
   so "matches" needs a rule you state:
   a digest of the build's inputs recorded at build time,
   or a rebuild into a scratch folder compared byte for byte with the committed file,
   or both.
   Rebuild one plugin and one MCP package into a scratch folder and say whether the committed file came out the same.
   This is the red,
   and the answer tells you whether any of the ten is stale on `main` today.
2. **Design the check,
   and rank the candidates** by what each catches for the workload this repository has (many agent rounds,
   a worktree each,
   merges that change a plugin's source or `mvm`'s source and do not rebuild).
   Design each until its disqualifying problem shows:
   - a rebuild in the check and a byte comparison with the committed file (catches everything,
     costs a build per plugin per run,
     and a build is not byte-reproducible unless it is proven to be);
   - a receipt the build writes beside the bundle,
     holding a digest of the inputs,
     which the check reads (catches a stale bundle without a build;
     needs the receipt committed too,
     and a receipt is only as good as the input list);
   - a digest of the committed bundle written into the plugin's `plugin.json` version,
     or into a file beside it,
     checked by a case (no build,
     catches only what the digest covers,
     which is the bundle and not the source it was built from);
   - a case that builds into a scratch folder and compares,
     run only in the gate and not by a person.
     Rank them by what each delivers,
     with the reason for every adjacent pair,
     and build the best that needs no decision the project has not made.
     Rule `QNB` of `AGENTS.md` applies if you measure a build twice:
     a difference smaller than the run-to-run spread is noise,
     and a non-reproducible build makes the byte-comparison candidate unable to pass at all,
     which is a disqualifying problem you must show rather than assume.
3. **The check has to have teeth,
   and the red comes first.**
   Rule `GFP` of `AGENTS.md`:
   a control proves nothing until it is shown to fail.
   The red is a bundle whose source you changed by one character and did not rebuild:
   the check must refuse it.
   State what it prints,
   and show it green on the tree as it stands after you rebuild whatever needs rebuilding.
4. **Nothing reaches the published history that should not.**
   A rebuilt bundle is a committed file and a push makes it public at once.
   The plugin bundles hold what the plugin's source holds;
   before you commit one,
   read the diff and say in your report what it holds.
   Do not commit a bundle built from a source tree you changed for the test:
   build the test's bundle into your scratch folder,
   never over the committed file.
5. **Say what each entry does now.**
   For each plugin,
   start its bundle once in a way its source shows is read-only:
   these are hook handlers that read stdin,
   and most of them do something with it (record a line,
   answer on stdout).
   Read the handler before you run it,
   and run it with an input whose effect is a line under your own scratch `HOME` and nothing else;
   a handler whose effect cannot be confined gets no run,
   and your report says so.
   For `package/mcp/mvm`,
   its own README and `src/index.ts` say how it answers a tool list;
   a start that prints the tool list and exits is the shape to look for.

## What the work has to meet

- **A red that is a real stale artifact**,
  not a planted file:
  a source line changed by one character,
  the bundle not rebuilt,
  the check refusing it.
  Then the same tree with the bundle rebuilt,
  the check green.
- **The comparison is defined**:
  if you compare bytes,
  say how the build was made reproducible or that it is;
  if you compare a receipt's digest,
  say what the receipt covers and what it cannot catch.
- **Every one of the ten entries is covered by the check or has a written reason it is not**,
  with the file and line that reason rests on.
  The MCP server's build bundles another package,
  which is the case most likely to be missed:
  say what the check does when `mvm`'s source changes and the server is not rebuilt.
- **What a person sees afterwards**:
  the check's output on a clean tree (nothing),
  and on a stale one (the entry,
  the path,
  and what to run).
  A person who meets it must know what to type.

Run once after your last change,
from your worktree's root,
each in a scope of its own as your rules require,
for each plugin you changed and for the MCP package:

```sh
# run in the worktree root, once per package you changed
mise run //package/claude-code-plugin/<name>:build
mise run //package/claude-code-plugin/<name>:lint
mise run //package/mcp/mvm:build
mise run //package/mcp/mvm:lint
mise run //package/mcp/mvm:test:unit
```

and the check you built,
by whatever task or case now holds it,
once.
If your check is a repository-wide case or task,
add it to an existing task that the gate already runs rather than making a new aggregate,
and say which task reaches it.
Do not run the repository's whole test aggregate,
and do not publish anything or dispatch a workflow.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written;
read it before your first edit.
The plugin cluster's own account is `package/claude-code-plugin/README.md`,
whose sections on the bundle and on the per-plugin layout say what each file is for,
and `doc/decision/dist-in-git.md` is the decision that the bundles stay committed;
neither is yours to re-open,
and a check that would make the bundles unnecessary is not on the table.

## What your report must say

- for each of the ten entries:
  what the committed file holds,
  whether it matched its source today,
  and what showed that;
- the candidates for the check,
  each with how it works,
  what it catches and what it gives up,
  the ranking with every adjacent pair's reason,
  and what you built;
- the control,
  red and then green,
  with the output of each and the one-character change that made it red;
- what the check does when `mvm`'s source changes and `package/mcp/mvm` is not rebuilt;
- what each bundle and the MCP server answered when run,
  and every entry you did not run and why;
- the diff of each committed bundle you rebuilt,
  in words,
  and confirmation that no bundle built from a test tree was committed;
- the tasks you ran and what they answered,
  and what you did not verify,
  and why.
