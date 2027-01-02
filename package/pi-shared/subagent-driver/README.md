# pi-shared-subagent-driver

Runs one Pi agent unattended over RPC.
It sends the prompt,
declines dialogs that would otherwise wait forever,
enforces the run's limits,
records a feed and a summary,
and delivers steering messages from an inbox folder.

## What it does

The recordings type `start-pi-run-in-a-worktree`,
`watch-overdue-pi-runs` and `check-in-on-pi-runs`,
the commands the package's `bin` entries provide once the package is built and linked.
From this repository each runs through its own Pants target under `//package/pi-shared/subagent-driver`.
The recordings use an invented project at `~/Projects/agent-demo`,
an invented runs folder at `~/temp/agent/pi-runs`,
and labelled stand-ins for `pi`,
`systemd-run`,
`systemctl`,
`ps`
and the Git policy wrapper,
whose preflight answer is the wrapper's and whose other `git` calls go to real Git.
Before the first prompt of each recording its `.bashrc` sample puts those stand-ins first on `PATH`,
and the start recording also initializes the project repository and creates the empty runs folder.
Their answers are sample data;
no model is called and no key is used.

Start a run in a capped unit and watch it end:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/start-a-run-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/start-a-run-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/start-a-run-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/start-a-run-in-zsh-still-light.svg">
<img src="asset/readme/start-a-run-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: start-pi-run-in-a-worktree shows prompt.md and README.md, starts a run with a stand-in systemd-run and Pi, removes the scratch folder, and shows summary.json fields.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/start-a-run-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/start-a-run-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/start-a-run-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/start-a-run-in-bash-still-light.svg">
<img src="asset/readme/start-a-run-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: start-pi-run-in-a-worktree shows prompt.md and README.md, starts a run with a stand-in systemd-run and Pi, removes the scratch folder, and shows summary.json fields.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/start-a-run-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/start-a-run-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/start-a-run-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/start-a-run-in-fish-still-light.svg">
<img src="asset/readme/start-a-run-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: start-pi-run-in-a-worktree shows prompt.md and README.md, starts a run with a stand-in systemd-run and Pi, removes the scratch folder, and shows summary.json fields.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/start-a-run-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/start-a-run-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/start-a-run-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/start-a-run-in-pwsh-still-light.svg">
<img src="asset/readme/start-a-run-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: start-pi-run-in-a-worktree shows prompt.md and README.md, starts a run with a stand-in systemd-run and Pi, removes the scratch folder, and shows summary.json fields.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The launcher starts the driver in a capped systemd unit,
and the recording passes `--branch=none`,
so the run works in the checkout itself;
the run's feed and summary are in the run folder it names.
The `rg` command reads `endReason`,
`turns` and `lastAssistantText` from the run's `summary.json`:
`idle` means that Pi finished by itself with an answer,
and the last field is that answer.

See which running runs are past a limit their finished runs set:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/report-an-overdue-run-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-an-overdue-run-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-an-overdue-run-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-an-overdue-run-in-zsh-still-light.svg">
<img src="asset/readme/report-an-overdue-run-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: watch-overdue-pi-runs shows a running feed, two finished run summaries and their feeds, then reports the open call and the run past their limits.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/report-an-overdue-run-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-an-overdue-run-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-an-overdue-run-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-an-overdue-run-in-bash-still-light.svg">
<img src="asset/readme/report-an-overdue-run-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: watch-overdue-pi-runs shows a running feed, two finished run summaries and their feeds, then reports the open call and the run past their limits.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/report-an-overdue-run-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-an-overdue-run-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-an-overdue-run-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-an-overdue-run-in-fish-still-light.svg">
<img src="asset/readme/report-an-overdue-run-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: watch-overdue-pi-runs shows a running feed, two finished run summaries and their feeds, then reports the open call and the run past their limits.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/report-an-overdue-run-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/report-an-overdue-run-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/report-an-overdue-run-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/report-an-overdue-run-in-pwsh-still-light.svg">
<img src="asset/readme/report-an-overdue-run-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: watch-overdue-pi-runs shows a running feed, two finished run summaries and their feeds, then reports the open call and the run past their limits.">
</picture>
</a>

</details>

The limits come from the finished runs' `summary.json` files and the finished calls in their `feed.jsonl` files;
`--once` looks once and prints the findings.

Inspect one running run:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/check-in-on-a-run-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-in-on-a-run-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-in-on-a-run-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-in-on-a-run-in-zsh-still-light.svg">
<img src="asset/readme/check-in-on-a-run-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: check-in-on-pi-runs shows a running feed, then describes the unit, its open bash call, and the three processes under the agent.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/check-in-on-a-run-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-in-on-a-run-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-in-on-a-run-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-in-on-a-run-in-bash-still-light.svg">
<img src="asset/readme/check-in-on-a-run-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: check-in-on-pi-runs shows a running feed, then describes the unit, its open bash call, and the three processes under the agent.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/check-in-on-a-run-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-in-on-a-run-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-in-on-a-run-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-in-on-a-run-in-fish-still-light.svg">
<img src="asset/readme/check-in-on-a-run-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: check-in-on-pi-runs shows a running feed, then describes the unit, its open bash call, and the three processes under the agent.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pi-shared/subagent-driver/asset/readme/check-in-on-a-run-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-in-on-a-run-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-in-on-a-run-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-in-on-a-run-in-pwsh-still-light.svg">
<img src="asset/readme/check-in-on-a-run-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: check-in-on-pi-runs shows a running feed, then describes the unit, its open bash call, and the three processes under the agent.">
</picture>
</a>

</details>

Four more commands start those runs:
`start-pi-run-when-a-pool-has-room` counts the provider pools,
chooses one and starts the run through the worktree launcher's own start sequence,
`start-pi-run-in-a-worktree` is the one start path,
makes the worktree,
the run folder and the unit,
`retry-pi-run-start-until-a-pool-has-room` waits for a slot,
and `start-pi-runs-from-a-batch-list` starts a whole list of runs.

Nine more commands start,
hold and wait for rounds the way the coordinating session's own scripts did until 2026-12-02:
`start-held-batches-at-the-writers-pace` runs one pass over a queue of held batches,
`start-batches-in-turn-and-say-which-rounds-did-not-start` starts one batch and says which of its rounds did not start,
`say-whether-a-held-batch-may-start-this-pass` is the test a pass puts to the pools,
`how-many-cut-rounds-to-resume-this-pass` says how many cut rounds a pass may start again,
`name-held-batches-the-pool-refuses-past-one-pass` finds a held batch the pool refuses,
`hold-a-batch-until-every-named-round-has-merged` releases a batch once its rounds have merged,
`wait-for-the-rounds-a-session-acts-on` waits for a round to merge or end,
and tells a round that finished from one a cut only ended,
`resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes` is the loop that resumes the rounds a provider cut and names the running rounds that fell silent,
`resume-one-ended-round-with-a-note-from-the-session` resumes an ended round with a note,
and `write-a-prompt-and-its-batch-entry-from-a-frame` writes a brief out of one of the three frames this package holds.
The section "Held batches,
and the tools that start,
hold and wait for rounds" says what each does and how the session moves to them.

One more command starts the waiting briefs of a queue as soon as each is queued,
each start standing for itself:
`start-each-waiting-brief-the-moment-a-place-frees` reads `queue.txt` and `started.txt` from its state folder.
There is no agent count:
where work runs follows `AGENTS.md` rule `LXO`.
The section named after that command says what it does and how the session moves to it.

Four commands steer the rounds a session holds and read what they answered,
which is what the last functions of the session's own scratch folder did until 2026-12-03
(`gh issue view 6370`):
`send-a-note-to-each-run-named` publishes one note into each run's inbox,
`list-the-notes-a-run-was-sent-and-whether-pi-took-each` reads back whether Pi took each note,
`print-the-whole-final-message-of-a-run` reads a run's whole report out of its session file,
and `list-unmerged-branches-of-finished-rounds` lists the finished rounds whose branch the integration lacks.
The section "The functions issue 6370 lists,
and who owns each" says which items of that list another package owns instead.

Two more commands read the same runs folder:
`watch-overdue-pi-runs` ends when a run should have come back,
and `check-in-on-pi-runs` describes one run that has not.
A run's own driver also names a tool call it holds open past the limit the watch computes,
in `overdue-call.txt` in its run folder,
so a session meets such a run without having started a watch for it.

Two more commands hold what the coordinating session's watch and send-back scripts did until 2026-12-18:
`wait-for-ended-silent-or-spinning-agents` waits for an agent that ended,
went silent or has a program spinning and sends an agent whose newest attempt stopped on its turn cap back once,
and `send-back-an-ended-agent` continues an ended agent in its own conversation with a new brief.
The section "Watching the session's agents and sending one back" says what each does and which files it reads.

The skill `.agents/skills/pi-as-subagent/SKILL.md` says how to start a run
and which command to run to watch for one that should have come back.
Evidence for how Pi behaves is in `doc/agent/drive-pi-as-a-coding-subagent.md`.

## Starting runs at all

A run is one Pi agent,
one worktree,
one unit and one run folder.
Four commands do that work,
and each offers the step it owns:

- `start-pi-run-when-a-pool-has-room`:
  counts the runs going now,
  chooses the pool one more run goes on,
  and starts it through the same start sequence the worktree launcher calls,
  in this command's own process.
- `start-pi-run-in-a-worktree`:
  is the one start path,
  makes the worktree,
  the run's folder under the runs folder and its scratch folder,
  leaves its copied `node_modules` to the wrapper's relink,
  sizes the turn cap,
  starts the driver as a capped systemd unit,
  waits for the unit,
  clears the scratch folder beside its `keep/`,
  and removes the worktree once the run has finished with it.
- `retry-pi-run-start-until-a-pool-has-room`:
  asks the pool gate again and again until a slot frees or its own deadline passes.
- `start-pi-runs-from-a-batch-list`:
  starts each entry of a list through the retrying start,
  one at a time,
  and prints the line each entry ended with.

Each has a Pants target of its own name under `//package/pi-shared/subagent-driver:`,
run as `pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:<name>`.

A start that runs for the whole life of a run is started with `node <entry>` directly,
with the checkout's `PATH`,
rather than through a task runner:
a task runner that waits for its child stays as a parent for the whole life of the command it started (issue 6991),
while a program run directly leaves nothing behind.
The `PATH` a start gives its session's processes comes from the checkout's folder list
`<checkout>/.chromapm/environment.list`,
which `chromapm install` writes from `environment.folders` in `chromapm.plan.jsonc`
(`package/chromapm/cli/README.md`,
"Folders a checkout adds to PATH").
The list's folders come first in its order,
then the inherited entries,
each entry once,
with missing folders and lines that are absolute,
leave the checkout or hold a colon passed over
(`src/the-session-path-of-a-start.ts`,
through `@monochromatic-dev/environment-checkout-folders-on-search-path`).
A checkout without the list was not installed with a chromapm that writes it,
and the error names what writes it:
`pants --no-pantsd run //:chromapm.install`.
The package's own commands already start each other with their own Node (`process.execPath`).
The Pants target of each command stays for a caller that needs only its short work.

Every word after the command's source name is the command's own argument,
so `--name=copy-route` reaches the command's own command line,
and `--help` prints that command's usage line and exits zero.
Before 2026-11-11 the tasks were `node -e` scripts and a task runner appended a word its `usage` spec did not claim to the script's
text;
the commands now answer `--help` themselves,
before they read an option or touch anything.
Every command that reads its own options uses one shared parser with its closed option set:
an unknown option,
an option given without the value it needs,
and a half-given pair are each refused in a sentence that names the option and its valid form,
before the command writes,
publishes or removes anything,
and the refused command exits non-zero and leaves nothing behind.
The description of each target says what the command does and which options it needs.

### The git a session would run

A session whose `git` resolves to the system binary never runs this repository's Git policy wrapper,
so it commits past every policy,
past the guards against discarding work,
and without the automatic push after each commit.
The wrapper cannot notice its own absence:
`git --version` prints the same text either way.
So the launchers ask before a session starts
([issue 1768](https://github.com/Aquaticat/Monochromatic/issues/1768),
`doc/troubleshooting/git-policy-wrapper-launcher-path.md`).
They resolve `git` on the `PATH` the session would get,
the way the session's own commands resolve it,
in the folder the session would work in,
and then ask that program for its policy namespace help:
`git monochromatic-git-policy-cli --help` prints that help only when the wrapper answers it.

The question is bounded,
and a slow answer is not a wrong one.
Three endings are told apart
([issue 1768](https://github.com/Aquaticat/Monochromatic/issues/1768),
`doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`,
"A start refused because the wrapper answered slowly"):

- It answered with the policy namespace help,
  and the session runs,
  however long that took.
  The wait for one answer is three minutes
  (`GIT_WRAPPER_PREFLIGHT_ANSWER_MILLISECONDS`);
  the measurement behind that bound,
  Plain Git's own `--help` time,
  and the walk over the repository's Git directories the wrapper now skips for this question alone are under
  [A start refused because the wrapper answered slowly](../../../doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md#a-start-refused-because-the-wrapper-answered-slowly).
- It answered something else,
  or could not be run at all,
  and it is not this wrapper,
  so the session is refused and the sentence names what the program answered.
- It had not answered when the wait ran out,
  and nothing is known about which program it is.
  That is refused by its own sentence,
  `GitWrapperPreflightUnansweredError`,
  which says a slow wrapper is not a wrong one
  and names `--wait-for-the-git-wrapper`:
  a launcher passed that switch asks again rather than ending the question,
  which is what a caller who knows the machine needs.

After five seconds of silence the wait says on the launcher's standard error that it is still waiting,
naming the program and the question,
because a silent wait cannot be told from a hang and the line is what tells an operator where the seconds went.

`start-pi-run-in-a-worktree` asks it first,
before any other check and before anything is made,
because the base a run starts at is read with git:
when git is the wrong program,
"the base `main` names no commit" would name a symptom of the wrong git and hide the cause.
The question is asked in the checkout rather than in the run's own worktree,
which does not exist yet and must not be made for a start that is refused.
A refused launch has made no worktree,
started no unit,
written no run folder and linked nothing,
and it exits 1 saying:

- the path of the `git` the session would run,
- what that program answered,
- and the fix:
  the wrapper is the `git` link in `.cache/monochromatic-git-policy-cli-bin` under the checkout,
  which `pants --no-pantsd run //:chromapm.install` makes,
  and that folder has to come before the system one on the session's `PATH`.

What the preflight asks has not changed:
the same `git monochromatic-git-policy-cli --help` through the same executable the search path resolves,
judged against the same first help line.
So a stand-in that prints that line is taken,
which is why the controls are the question's own spellings rather than a weaker signal:
a program named `git` that answers anything else is refused,
and one that never answers is neither accepted nor called a wrong git.

The launcher is the only place this is asked.
`drive-pi-subagent` used to ask the same question of the environment it was about to hand Pi,
and that second preflight is gone:
the owner's decision on issue 1768 is "Launcher preflight only" (the answers of 2026-11-11T16:35-05:00,
recorded in `doc/handover/cli-git-rust-implementation.md`).
A run started without the launcher,
by running the driver by hand,
therefore relies on the `PATH` it was given holding the wrapper's `git`,
and nothing in this package checks it.

What this does not decide:
whether `git-lfs` resolves,
which the same incident also needed;
and the launcher's own `git worktree add` runs with the launcher's own `PATH`,
which a protected session already sets.

### The built files Pi loads

Pi loads each of this repository's plugins from the file the plugin's `package.json` names under `pi.extensions`,
`./dist/final/node/index.mjs`,
which is a build product Git ignores.
A merge changes a plugin's `src/` and nothing rebuilds that file,
so until 2026-11-30 a merged change was not in effect until somebody ran the build by hand
(`doc/troubleshooting/a-merged-change-to-a-pi-plugin-is-not-loaded-because-pi-loads-a-built-file-nothing-rebuilds.md`).

The launcher therefore brings those files up to the commit the main checkout stands at,
before it asks Pi whether it loads what the session's settings name,
so that question is asked of the files this start would load.
It asks the same question again just before its unit starts,
because a merge can land while the worktree is made.

- What owes a build is decided by the checkout,
  not by one folder of it:
  every `package.json` below `package/` whose `pi.extensions` names an entry a build writes
  (`src/reading-the-plugin-packages-of-a-checkout.ts`).
  Eighteen packages answer so today,
  seventeen under `package/pi-plugin` and `package/search-fetch/pi-plugin`,
  and the account's Pi settings name the last of those too.
  The account's settings file is never read on this path:
  the checkout's own manifests are what it publishes to Pi,
  they answer the same question for a checkout other than the account's,
  and no file of the account's configuration enters a start.
  A walk stops at a folder that holds a `package.json`,
  because what lies below a package is its sources.
- The question is the main checkout's commit,
  read from its own `.git/HEAD` and ref files first,
  without starting a Git process,
  and the metadata stamps the record keeps of every built file
  (`<path>\t<size>\t<mtimeNs>\t<ino>`).
  When the record names that commit and every stamp still matches its built file by stat alone,
  the refresh answers current at once:
  no walk of `package/`,
  no hashing and no Git child.
  Only when that cheap question cannot prove it current does the refresh ask `git rev-parse HEAD`,
  walk `package/`,
  hash each built file,
  and compare the commit against `.cache/pi-plugin-built-files.json`,
  where a record naming another commit is stale,
  a file whose hash is not the record's was replaced,
  deleted or built by hand since,
  and is rebuilt whatever the commit says,
  and a record that is there and cannot be read makes every file be built again.
- A stale record asks `git diff --name-only <recorded> <head> -- package
  pnpm-lock.yaml pnpm-workspace.yaml` which paths moved,
  and rebuilds only the plugins whose inputs those paths touch
  (`src/the-paths-a-pi-plugin-is-built-from.ts`).
  A plugin's inputs are its own folder,
  every workspace package it reaches through the dependency fields of its `package.json`
  (`src/a-workspace-package-of-a-manifest.ts`),
  and the two root files `pnpm-lock.yaml` and `pnpm-workspace.yaml`,
  because they decide the third-party versions and the bundler configuration every bundle is built with.
  A commit that changes another package rebuilds nothing and records the new commit,
  so a start after it builds no plugin it is not built from.
- What is built is every stale plugin package whose manifest names a built file,
  by the same rolldown command the package's own `build:js:node` task runs,
  after whatever the package declares must run before it bundles.
  A package's committed `BUILD` file declares that as the `execution_dependencies` of its `build.js.node` target,
  in the order the target names them,
  and the refresh reads them from that target,
  rather than from a list of package names kept here
  (`src/steps-a-plugin-declares-before-its-bundle.ts`).
  Each step is run as `pants --no-pantsd export-codegen <the target address the package named>`,
  so Pants still owns that target's own dependencies,
  its shell and its environment,
  and a target another package declares is run by the address this package declared.
  The refresh finds Pants in `.cache/chromapm-bin` of the checkout it was given,
  so no step asks for Pants on the service's own `PATH`,
  and it gives Pants and the steps Pants starts a `PATH` whose first folder is that same `.cache/chromapm-bin`,
  so those steps still find the checkout's own tools.
  A package whose bundle is the whole of its build declares nothing there and pays nothing.
  Three packages do it today,
  each writing a module its bundle imports and Git ignores:
  `package/pi-plugin/neuralwatt`,
  `package/pi-plugin/qwen-token-plan-individual`
  and `package/pi-plugin/rate-limit-fallback`
  (issue 6792).
  The bundler is still called directly and not through the package's `build` task:
  the task runner's nested commands around it measured 10.4 s a package against 0.6 s of rolldown,
  and reading a package's BUILD file is one small file read,
  rather than a task-graph listing.
  A gate a package hangs anywhere else,
  in another task's `run` list for one,
  does not run here:
  this repeats the bundling task and what the package declares as its dependency,
  and nothing else of its build.
  A build that answers 0 and leaves no file is a failure,
  because Pi loads a folder's entry only when the file exists and otherwise drops the plugin with no line of its own.
- One refresh at a time is claimed through `.cache/pi-plugin-built-files.claim` of that checkout.
  Twenty starts that meet after one merge build once;
  a start that loses the claim waits for the winner's record,
  bounded by `CLAIM_WAIT_SECONDS`,
  and then goes ahead on the files that are there.
  The claim is an ordering and not a safety property:
  every package's rolldown config renames each emitted file into place,
  whichever of the two config families it builds with
  (`nodeConfig` into `<parent>/.<name>.building`,
  `perEntryNodeConfig` into a folder per entry inside it;
  `package/config/rolldown/src/atomic-output-dir.ts`),
  so a Pi that loads a plugin while another refresh writes it reads one whole file,
  and two refreshes of the same sources write the same bytes.
- Nothing here refuses a start,
  and no state in which a file could not be brought up to date is silent.
  Every such state ends in one line naming what could not be done,
  why,
  and what this start loads,
  and the same line is kept in `pi-plugins-refresh.txt` of the run folder,
  where a batch entry that succeeded still carries it:
  - a commit no reader could read:
    `could not read the commit <checkout> stands at (<what git said>),
    so no built file was checked or rebuilt, and this start loads the files that are there`;
  - a working tree holding changes no commit covers in a file that one of the plugins due for a build is made from
    (its own package,
    a workspace package it uses,
    `pnpm-lock.yaml` or `pnpm-workspace.yaml`):
    nothing is built,
    because a build reads the tree and would put another writer's unfinished work into the files every Pi on the
    machine loads,
    and the line says how many paths and what the files were built for.
    Any other uncommitted file,
    such as an article of the website,
    stops nothing;
  - an install that was not made from the checkout's lock file
    (`node_modules/.pnpm/lock.yaml` differing from `pnpm-lock.yaml`):
    nothing is built,
    because the versions the commit names are not the versions installed,
    and the line says so;
  - a manifest no reader could read:
    the line names it and says a plugin it names was not rebuilt;
  - a step the package declares before it bundles that did not end at 0:
    the line names the step,
    what it said and the package's own build command,
    and nothing is bundled,
    because a bundle made without the file the step writes either fails on the import or replaces the file Pi loads with bytes
    the package's own build would not produce.
    A step that reads a provider's live listing fails this way when the network does not reach it,
    which is the state `package/pi-plugin/neuralwatt`'s bundle is in with no network:
    the other plugins are still rebuilt and this start loads the file `neuralwatt` had before it;
  - a build that failed:
    the line names the plugin,
    what the build answered and the `pants --no-pantsd export-codegen //<the plugin's own folder>:build` that mends it by hand;
  - a claim that could not be made,
    and another start still rebuilding at the bound;
  - anything else this work did not expect,
    caught and answered as one line.
- A checkout with no `package/` folder is one that owes no built file,
  so nothing is claimed,
  built or recorded there,
  and the start says nothing about plugins.
- What the refresh does not cover,
  and cannot:
  a plugin a Pi loads from outside the checkout is not built and nothing is said about it,
  because the refresh reads the checkout's manifests and never the account's settings,
  so it does not learn such a plugin exists;
  and a session started before a merge keeps the code it loaded.
- What the full way reads when every file is current was found on 2026-12-27:
  the walk of `package/` openat-ed 7,439 directories and manifests under it,
  including 2,580 under `package/zfs/request-to-openzfs-kernel-device/target`,
  1,566 under `package/git-policy/cli.container-tests` and 1,560 under `package/ide/app`,
  because it enters build and test-fixture trees of packages that hold no `package.json`,
  and then it hashed the eighteen built files.
  On the main checkout that took 7,947 openat calls,
  5.65 MB of characters in 1,894 read calls
  and 0.857 s in the earlier measurement of 9.38 MB disk read in 1,787 read calls.
  With the cheap question the same start made 101 openat calls,
  read 0.38 MB of characters in 251 read calls and took 0.168 s
  (measured on 2026-12-27 in a fixture checkout whose record and stamps matched).
  The working-tree and install questions (98 to 231 ms for the first) are asked only when a build is due,
  and so is the task listing a package's steps are read from.

#### What a Pi start reads from the disk

- The refresh in "The built files Pi loads":
  one cheap answer of `.git/HEAD`,
  the ref file and one stat
  for each recorded built file when nothing changed.
- The finished runs' evidence,
  read once per run that is new or changed since the memory file was written,
  described under "What names a run with no watch running".
- The run's feed while the driver waits for work it left running,
  kept while the file's metadata is unchanged,
  described under "How a run ends".
- `package/pi-plugin/refresh-before-load` runs `file-enforcer write --outputs local` once at every Pi session start.
  On 2026-12-27 a fresh worktree server of `file-enforcer` read 31.28 MB from the disk,
  46.11 MB of characters in 6,309 read calls and took 2.95 s for that request even when nothing had drifted,
  because the program plans every rule against the checkout before it keeps only local outputs.
  That read belongs to `package/file-enforcer`,
  another program's,
  and is written here and left unchanged.

### The driver's own built files, rebuilt before a batch starts

A pass hands each held batch to a launcher,
and a batch's rounds run this package's own commands,
both from files a build writes under `dist/final/node`,
which Git ignores.
A merge therefore changed nothing those files held until somebody ran the build by hand.
A real batch met it on 2026-12-06:
the change `cc97bf8de6` merged at 13:23:34,
the launcher the pass starts its batches from had been built at 05:30:29,
and the first batch the session started after the merge still ran in `app.slice` at 13:29:44;
the session rebuilt `dist` by hand at 13:31:34.

So every start of a batch asks `src/bringing-the-drivers-built-files-up-to-date.ts` first,
and that module builds the driver when what is on disk is not what the checkout's commit produces.
It is the question this README's section on Pi's built files describes,
for one package instead of eighteen:

- the checkout's commit,
  `git rev-parse HEAD`,
  against the commit recorded in `.cache/pi-shared-subagent-driver-built-files.json` of that checkout,
  and against the hash the record keeps of every built file,
  so a file replaced or deleted or built by hand since is built again whatever the commit says;
- a record naming another commit builds nothing unless
  `git diff --name-only <recorded> <head> -- package pnpm-lock.yaml pnpm-workspace.yaml` names something;
- the build is the same direct rolldown call the plugin refresh makes,
  with whatever the package declares before its bundle,
  bounded at two minutes by `BUILD_SECONDS` in `src/building-every-pi-plugin-that-owes-a-build.ts`.

The question when nothing is owed is one `git rev-parse HEAD` and one read of the built folder:
a median 11.52 ms against the 7.63 ms of that one `git` call,
over five rounds interleaved inside one process in one scope on 2026-12-06,
against a fixture checkout whose record named its commit and whose 132 built files were the ones it left.

Three things keep a rebuild and a start of the same build apart:

- One build at a time is claimed through `.cache/.pi-shared-subagent-driver-built-files.claim`,
  which names the holding process's number and the tick the kernel started it at
  (`src/a-claim-on-a-held-file.ts`),
  and a claim whose holder has gone is taken again in one line that says so.
- A start holds the claim from before its build until the launcher it built for has returned,
  so no rebuild of those files lands while a launcher of that build is starting.
  A start that meets a live holder waits for the holder's record,
  bounded by `CLAIM_WAIT_SECONDS`,
  and goes ahead on the files that are there when the record does not become them,
  saying so in one line,
  because a queue held up by another start's build starts nothing.
- The bundler stages each file and renames it into place
  (`package/config/rolldown/src/atomic-output-dir.ts`),
  so a reader opens one whole file of one build;
  what a rebuild still removes is the previous build's files,
  which is why a start holds the claim until the launcher it built for has returned.

A build that ran and failed stops the start with one line:
it names the build and what it answered,
and it ends with the command that mends it by hand.

```text
the driver's build in <checkout> for <commit> failed (1: ERROR  Failed to load the config file "rolldown.node.config.ts" ...), so this batch is not started on files built before it; mend it by hand with pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:build
```

The batch's held file stays where it is,
with no count of a failed start beside it,
and the pass after this one tries the build again.
That line is a real invocation's own words:
the first two-arm check of this change met it twice,
when the fixture's package could not answer what it declares before its bundle,
and then when the bundler could not load its configuration.

Every other state this work cannot build in ends in one line,
and the start goes ahead on the files that are there:
a commit no reader could read,
a working tree holding changes under this package's own folder that no commit covers,
an install that was not made from the checkout's lock file,
and a claim no reader could read.
The working-tree question is asked about `package/pi-shared/subagent-driver` alone,
not about `package/`:
the main checkout of this machine usually holds another session's changes somewhere under `package/`,
and a queue that waited for a clean checkout would start no batch at all,
which `AGENTS.md` names as rule `NQH`.

Where the question is asked:

- `startedTheHeldBatchesOfOnePass` asks it before each held file it starts,
  so a pass asks it as many times as it starts a batch,
  and a merge that lands between two batches is what the second one runs.
- `start-a-batch-in-its-own-unit` asks it before it starts a batch's unit,
  which is the entry the resume loop reaches this package by.

### What the `could not rebuild` line means

A start never refuses to run because a built file is older than `main`:
it says one line and loads what is there.
The line

```text
pi plugins: could not rebuild <package> in <checkout> for main at <commit> (<why>), so this start
loads the file built before it at <file>; mend it by hand with pants --no-pantsd export-codegen //<package>:build
```

says four things,
in the order a person acts on them:

- which plugin package is on an older file,
  by its folder below the checkout;
- which checkout and which commit its built file does not come from,
  so a reader can tell a main checkout from a worktree;
- why,
  which is one of the states this section lists:
  the bundler's own complaint,
  the step a package declares before it bundles and what that step said,
  a commit or a manifest no reader could read,
  a working tree holding changes no commit covers,
  or an install that was not made from the lock file;
- the file this start loads instead,
  and the command that mends it by hand:
  the package's own `build` task,
  which runs the declared steps and then the bundler,
  exactly as the package declares them.

The refresh records nothing when any rebuild failed,
so the next start tries those packages again rather than reading a record that says this commit's files are in place.
Once the mend succeeds,
the next start says the files were rebuilt and records what they hold.
The same line is written to `pi-plugins-refresh.txt` of the run folder,
so a run that ended hours ago still says which code it loaded.

`pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:refresh-pi-plugins` is the same work asked for by hand,
which is what a person whose own Pi session started on a file older than `main` runs,
though `package/pi-plugin/refresh-before-load` does it at each Pi start once it is in the settings.
It prints the same lines and exits non-zero when the built files are not the ones the checkout's commit would produce:
a rebuild failed,
a step a package declares before it bundles did not end at 0,
the folder or a record could not be read,
the commit could not be read,
the working tree holds changes no commit covers,
or the install was not made from the lock file.

`--quiet-when-current` says nothing when every built file is already current,
which is what a Pi extension needs when it runs this refresh at every start:
that start has nothing to tell the person,
and a line per start would be noise.
A refresh that rebuilt something,
or could not,
says the same words either way.
The extension that asks for it is `package/pi-plugin/refresh-before-load`,
which is what closes the window a hand-started session used to leave
(`doc/planning/a-pi-session-started-by-hand-loads-the-merged-plugins.md`).

### The unit that rebuilds them when main moves

A run's start is what used to bring those files up to `main`,
so a session a person starts by typing `pi` loaded whatever the last start left.
The owner's answer is a unit at each move of the branch
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The plugin that refreshes Pi's built plugin files"),
and this package ships it as two systemd user units beside the code they run:

- `systemd/pi-plugins-refresh.path` watches Git's own reflog of `main` in the main checkout,
  below the Git directory every worktree of it shares,
  which Git appends one line to at every move of the branch,
  a fast-forward and a merge alike.
  That a watch on a file inside `.git` fires was measured,
  not read:
  on 2026-11-30 a commit to a throwaway repository started the watched unit 398 ms after the commit was made,
  inside a container whose user manager was its own.
- `systemd/pi-plugins-refresh.service` is a oneshot that runs the checkout's own source,
  `src/refresh-the-built-files-while-main-moves.ts`,
  with the interpreter the install found on `PATH`.
  Its source rather than a built copy,
  so a stale build can never be what runs there,
  which is the shape the daily update's service has.
  The service's `PATH` deliberately leaves `~/.local/bin` out,
  so the rebuild does not wait behind this repository's Git wrapper;
  the program finds Pants in `.cache/chromapm-bin` of the checkout it was given
  and puts that folder first on the `PATH` of Pants and the steps Pants starts.

  It has no start limit (`StartLimitIntervalSec=0`):
  on 2026-12-15 at 11:15:24-05:00 several commits to `main` within ten seconds passed systemd's default of five starts,
  which failed both units,
  and no move of `main` started a rebuild for the next five hours.

`pants --no-pantsd run //:node -- package/pi-shared/subagent-driver/src/install-the-pi-plugins-rebuild-unit.ts --install` writes both units into
`<home>/.config/systemd/user`,
checks them with `systemd-analyze --user verify`,
and enables and starts the path unit.
`-- --remove` stops and removes them,
and `-- --check` says whether every part stands without changing anything.
All three describe the main checkout this package belongs to,
whose absolute path the units name,
and they find it from the folder the command's own code lies in:
the walk up to the nearest folder a checkout marks,
then the Git directory every worktree of it shares
(`src/checkout-of-a-command.ts`).
So the task works wherever Pants starts it,
in the package's own folder,
and in any worktree of the checkout,
whose markers answer the checkout itself,
which is the folder that outlives the run.
`--repository <path>` names another checkout,
and a worktree named that way is refused,
because a worktree is removed with the run that works in it.
Git is asked only at that checkout's root:
this repository's wrapper answers nowhere else
(`doc/troubleshooting/cli-git-require-root-refuses-a-tools-git-question.md`),
and that refusal ended the task with "`<package folder>` is not a Git checkout",
until 2026-11-30 (issue 6796).
`--home <path>` names an account other than the one running the command,
and every path is derived from that home rather than from `$XDG_CONFIG_HOME`,
so a disposable home is a disposable install.

#### What the three steps ask the account's service manager, and why none of them asks it to reload

A reload of a unit file is a reload of the whole manager,
and on this workstation that has a recorded failure:
on 2026-11-12 a reload took 139,770 ms,
the manager's own reload operation timed out,
and the graphical session ended with every application in it
([the reload record](../../../doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md)).
So the steps ask for none;
[the record of a user manager's read of unit files](../../../doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md#a-user-manager-reads-a-unit-file-when-it-first-loads-that-unit-and-only-a-reload-makes-it-read-one-it-already-holds)
holds the measurements,
the passages of systemd's own documents they rest on,
and their limits.

What each step asks instead:

- `--install` writes the two files,
  verifies them,
  and asks which of the two the manager holds,
  with `systemctl --user list-units`.
  That is the one question about a unit that does not load it:
  `systemctl show` loads the file it finds and answers about the copy it just made.
  A manager that holds neither is then given `enable --no-reload --now pi-plugins-refresh.path`,
  which writes the enablement symlink a manager starting at a login or at a boot reads and starts the watch,
  and the start is where the manager reads the file it has just been given
  ([measured for a file written after the manager started](../../../doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md#a-file-written-after-the-manager-started-is-read-when-the-unit-is-first-loaded)).
- A manager that holds either unit is holding the words it read before,
  and runs those whatever the file now says.
  So the install clears the service's last run (`reset-failed`),
  stops the watch,
  and waits,
  bounded at five seconds,
  until the manager lists neither,
  and then enables and starts the path unit,
  which reads both files again
  ([the reload-free route and its timings](../../../doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md#the-reload-free-route-stop-it-wait-until-the-manager-lists-neither-then-enable)).
- A manager that will not let go is one whose copy another loaded unit references:
  a rebuild that is going keeps its unit loaded,
  and so does a manager that started with the path unit enabled,
  whose `paths.target` references the copy for as long as that manager lives.
  No step of the task makes that manager read a file it already holds.
  So the install starts the path unit again,
  which runs the words the manager holds,
  ends one,
  and says in one sentence that the watch runs on those older words and that the file it wrote is
  read at the manager's next read of its files,
  which is the next boot,
  or a reload a person runs with `systemctl --user daemon-reload`,
  on an account that lingers,
  and on an account that does not linger the next login after every session of it has ended too,
  with [the record of what a reload did here](../../../doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md) beside that sentence
  ([the manager that started with the unit enabled](../../../doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md#a-manager-that-started-with-the-unit-enabled-keeps-it-and-no-reload-free-step-makes-it-read-the-new-file)).
  The reload is never a step the task runs,
  and the watch is never left stopped where the install found it running.
- `--remove` asks `is-enabled` (a unit file that is not there is never disabled),
  runs `disable --no-reload --now`,
  removes both files,
  clears the service's last run,
  and asks what the manager still lists.
  A copy it still holds is named,
  with the same two steps a person can take.
- `--check` asks `is-enabled`,
  `is-active` and the service's last `Result`,
  and then asks the manager for the settings it holds for each unit,
  which it compares with the settings the files on disk make.
  Those settings are the ones that decide what a move runs and what it may use:
  `Description`,
  `ExecStart`,
  `MemoryMax`,
  `MemorySwapMax`,
  `OOMPolicy` and `TasksMax` of the service,
  and `Description`,
  `PathChanged` and `Unit` of the path unit,
  with a size read as the bytes the manager answers,
  and a program as the `argv[]` of its `ExecStart` struct.
  It says which of three states the watch is in:
  it runs with the words on disk,
  naming the settings it compared;
  it runs with older words than the file on disk,
  naming each setting that differs and saying that only the manager's next read of its files changes which words those are,
  which is the next boot or a reload a person runs on an account that lingers and the next login after every session of it has ended on one that does not
  ([a lingering account reads no unit file at a login](../../../doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md#a-lingering-account-reads-no-unit-file-at-a-login));
  or it does not run,
  and there the mend it names is the install command.
  `Description` alone would not do,
  because the file the 2026-12-08 merge changed kept its description,
  and a setting outside the list is not compared.
  It asks the manager for no reload.

What a person sees inside a session:
nothing.
The rebuild's lines go to the journal,
where `journalctl --user --unit pi-plugins-refresh.service --lines 50` reads them,
and `-- --check` names that same command when the service's last run did not succeed.

The window it leaves is the length of one rebuild after each move of `main`.
One rebuild of every plugin of this repository measured 8.1 s on 2026-11-30,
taken under `systemd-run --user --scope` from the `memory.peak` and `cpu.stat` of that scope's own cgroup,
so a `pi` started inside those 8.1 s loads the files built for the commit before the move.
A session that was already running keeps the code it loaded in every case.

A move that lands while the service runs is not lost,
because the service does not leave it to the manager:
systemd starts no second run for a change of a watched path that lands while the unit is running.
Measured the same day:
a commit landed two seconds into a six second run of a stand-in,
and the manager started nothing more for it.
So the program reads `main` again after each pass and takes another pass while it differs,
bounded at five passes and 300 s,
and a run that stops on either bound says so with the commit it left unbuilt.
`src/refreshing-the-built-files-while-main-moves.ts` is that loop,
and `doc/lint/sequential-awaits.md` says why its passes are sequential.

The limits of the service are each sized from that measurement,
and each is explained beside its value in `src/the-pi-plugins-rebuild-unit.ts`:

- `MemoryMax=3G` against a measured peak of 1.05 GiB across the rebuild of every plugin.
- `MemorySwapMax=3G`,
  the same value as `MemoryMax`,
  so the pass's whole allowance is twice what the measurement sized,
  and a build that ran away cannot page the machine out:
  on 2026-12-08 two rounds' units with a memory cap and no swap cap held a swap peak of `90G` and `77.4G`,
  each as its unit's own closing line in the user manager's journal printed it,
  and `systemd-oomd` killed both whole
  (`doc/troubleshooting/systemd-oomd-kills-a-whole-unit-that-swaps-past-its-memory-cap.md`).
- `OOMPolicy=continue`,
  so a build the kernel kills for memory is the plugin it was for:
  the pass reports that plugin and rebuilds every other one,
  rather than losing the whole pass.
- `CPUQuota=400%` against 16.0 CPU seconds in 8.1 s,
  which is 198% of one processor on a machine with two.
- `TasksMax=1024` against a measured peak of 334 processes and threads,
  which is the eighteen builds at once.
- `TimeoutStartSec=360s`,
  the program's own 300 s bound plus a minute for it to say so in the journal.

A rebuild that cannot run says why in words a person can act on.
Two of the states the refresh can meet are ones only a person can mend,
and the service's lines name the step:
a working tree of the main checkout holding changes that no commit covers in a file the plugins are made from,
and dependencies installed in it from anything but its own `pnpm-lock.yaml`.
Every other line is the refresh's own and names the plugin and the build that mended it by hand.

Three things about the state this unit runs in:

- Every plugin's build reaches its emitted file by a rename:
  `nodeConfig` stages into `.<name>.building` beside the output folder,
  `perEntryNodeConfig` into a folder per entry inside it,
  and each renames into place (`package/config/rolldown/src/atomic-output-dir.ts`).
  This unit was written while five packages,
  which build per entry,
  still wrote into the output folder in place,
  and the owner's order of work was that fix first and this unit after it (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "The plugin that refreshes Pi's built plugin files").
  That round has merged,
  so the state this unit was waiting for is the state it runs in.
- Nothing here reloads a session that started before a move:
  it keeps the code it loaded,
  which the owner's answer accepts.
- The unit names the interpreter it was installed with,
  as this command's own `PATH` named it.
  On a mutable Linux that is the distribution's `/usr/bin/node`;
  where `chromapm` installs `node` itself it is that tool's link in `.cache/chromapm-bin`,
  whose name stays across a toolchain update.
  `-- --check` reports an interpreter path that no longer runs,
  and `-- --install` writes the current one.

### `check-a-start-after-a-merge-to-the-drivers-source`

`--never-answers`
and `--keep`.

The launcher uses its own Node executable and looks beside itself for the driver
(`src/unit-request-of-a-start.ts` and `src/sibling-command-entry.ts`).
The Pants start targets run the TypeScript source,
so a merge under `src/` can change the next start immediately (issue 6747).
A built launcher uses the neighbouring `drive-pi-subagent.mjs` when the source entry is absent.
Rebuild that launcher and driver together to pick up a source change.

The Pants targets inherit `PATH` so the launcher can identify the account's Git wrapper.
A separate Git lookup in an empty environment can select plain Git and cause the launcher to refuse the run.
Check that the startup output identifies the policy wrapper and that the round reaches `idle`.

Two merges met that on 2026-11-30:
`e5082d47a9` changed a run's stand-ins under twenty-four running rounds,
and `8a5b19f582` made the launcher write a note the driver's own check refuses,
so thirty-two starts left a run folder holding only that note,
which the session's starter took for a start.

This command is the check the project decided a merge owner runs:
it starts the launcher as the package's own task does,
against a `pi` on `PATH` that is a stand-in for Pi,
with a stand-in for the system manager,
in a throwaway repository and a runs folder of its own.
The stand-in `systemd-run` runs the unit's own command in the check's process tree,
inside a private user and mount namespace of its own exactly when the launcher's unit command carries a path property:
`ReadOnlyPaths=` or `ReadWritePaths=`,
as a real systemd unit does;
the launcher always encloses the checkout,
so the check judges the enclosed run in a mount namespace of its own,
and its `gh issue view` question answers because the host's AppArmor profile lets `gh` reach its login there
(`doc/troubleshooting/gh-has-no-login-in-a-private-mount-namespace-under-apparmor.md`).
The driver really runs and really talks to the stand-in Pi;
the stand-in `systemctl` names no unit at all.
Nothing the check starts asks this machine's service manager for a unit:
its `PATH` holds stand-ins for both manager tools,
and `DBUS_SESSION_BUS_ADDRESS` is deleted from the check's own process before anything is started,
then handed to the stand-in Pi alone so its `gh` can reach the keyring.
The check links the account's `gh` configuration folder into the run's disposable home,
without copying or printing a token,
and asks `gh issue view 6998 --repo Aquaticats/Monochromatic --json number` from the stand-in Pi inside that mount namespace.
Nothing reads or writes this machine's real runs folder either:
every path a start is given lies under `${HOME}/temp/agent/check-a-start-after-a-merge-to-the-drivers-source-<stamp>/`,
which holds the repository,
the runs folder,
a home of its own,
and the stand-ins.

It reads the run folder the launcher made and passes only when Pi took a turn in it
and its `gh issue view` reached the issue with the run's login.
A run folder is refused,
with a non-zero status and a sentence naming the file it read and what that file held,
when it:

- holds only the launcher's note and no feed and no summary,
  which is the state the second incident left;
- holds a summary whose `endReason` names a start that never took the prompt
  (`pi-exited-before-prompt`,
  `prompt-rejected`,
  `compaction-failed`,
  `masking-not-armed`),
  or whose turn count is zero;
- holds a feed whose records include no `turn_start`;
- is not there at all,
  in which case the refusal also quotes the launcher's own last line;
- has no `gh-login.json`,
  or one whose `gh issue view` ended non-zero or named no issue.

A pass prints the clock,
the lines the launcher printed,
the evidence it read and the seconds the start took.
The paths below stand for the check's own folder as `<check>`;
the run's own output names each of them whole.

```text
check-a-start-after-a-merge-to-the-drivers-source: 2026-12-07T12:15:59-0500
git: <checkout>/.cache/monochromatic-git-policy-cli-bin/git answers as the policy wrapper
the-start-after-a-merge: scratch folder: <check>/home/temp/agent/the-start-after-a-merge-scratch was made, and the run reads its path in its first prompt
the-start-after-a-merge: the launcher that started this run is ending with status 0 (its wait saw the unit end); unit pi-the-start-after-a-merge.service is inactive now, and a run that is still working keeps working. Run folder <check>/runs/the-start-after-a-merge-1; worktree <check>/repository
the-start-after-a-merge: the scratch folder <check>/home/temp/agent/the-start-after-a-merge-scratch held no keep/, so it was removed: nothing was removed
the-start-after-a-merge: the launcher ended with status 0 after 2.2 s
a round started: <check>/runs/the-start-after-a-merge-1/summary.json holds endReason "idle" over 1 turn(s), so Pi took a turn and this round started
gh login: <check>/runs/the-start-after-a-merge-1/temporary-files-pi-wrote/gh-login.json holds gh issue view of issue 6998 answering "{\"number\":6998}", so the run's gh reached GitHub with its login
the scratch folder <check> was removed
```

That output is from 2026-12-07.
The line about the run's empty scratch folder now ends `was empty, so it was removed`.

A refused check keeps its scratch folder and says where,
so the run folder and the launcher's own output stay for a reader.
`--keep` keeps the folder of a passing check as well.
`--never-answers` starts a stand-in Pi that reads every message and answers none,
which the check must refuse:
it is how the refusal is shown to work,
and the arm a change to the check is tried against.

The merge owner runs it after a merge to this package's `src/`,
in place of the fifteen-minute watch the handover describes
(`doc/handover/cli-git-rust-implementation.md`,
"The merge owner"):

```sh
pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:check-a-start-after-a-merge-to-the-drivers-source
```

Nothing runs it by itself:
a merge that lands outside such a run is caught only by the next start.

What it costs is the start it makes:
2.2 seconds of wall clock in the passing run above,
against the quarter of an hour the second incident of 2026-11-30 stood
before anybody read the note it left
(`gh issue view 6747 --comments`).
What it does not cover is anything outside the driver's own start:
the stand-ins for Pi
and the manager answer in the shapes this package's tests hand the driver,
so a real Pi that answers differently is the first real run's to show,
and the worktree add,
the refresh of Pi's built plugin files,
and the batch's own check of the driver's built files are not exercised here.

### The main checkout is read-only for a run

A run works in a worktree,
and the checkout it was made from is read-only for it:
an edit left there blocks merges for everyone,
and a build run there tests a tree that is not the run's
(`doc/rules-every-pi-brief-carries.md`,
"Where the run works").
The rounds of issues 6632 and 6625 left edits there on 2026-11-27 (issue 6636),
so the driver now arms a guard in every Pi it starts.

The guard is one of two protections.
The unit a run runs in is also started with the checkout held read-only
by systemd's path properties (`src/file-system-of-a-run.ts`),
which the operating system refuses a write through whatever words the shell wrote
("The unit is started with the checkout read-only" under `start-pi-run-in-a-worktree` below),
and which names the holes that remain.

`src/main-checkout-guard-extension.ts` is loaded with `--extension` beside the masking extension
and registers one `tool_call` handler,
which reads an `edit` or a `write` call as a path and a `bash` call as a shell command
(the command is read in "A shell command that writes the main checkout" below).
The driver reads the folders from the folder the run works in
(`src/main-checkout-guard-of-a-run.ts`):
the repository that folder belongs to,
the worktree it was started in,
and the folder every worktree of the repository lies in,
each resolved through the file system.
It hands them over on `MONOCHROMATIC_RUN_MAIN_CHECKOUT_GUARD` as JSON,
or as the word `off`
(`src/main-checkout-guard-words.ts`).

An `edit` or `write` call is refused when the path it names lies inside the main checkout
and outside that checkout's `.claude/worktrees/`,
after being read the way Pi's own tools read it
(a leading `@`,
the Unicode spaces,
`~`,
a `file://` URL) and after every `..` segment and symbolic link is resolved
(`src/refusal-of-a-write-to-the-main-checkout.ts`,
`src/path-with-symbolic-links-resolved.ts`).
The refusal names the path as the call gave it,
says that it is the main checkout's copy,
and gives the worktree copy of the same path:

```text
this run may not change the main checkout. The edit call's path "<given>" is the main
checkout's copy of that path, under <main checkout>. This run works in the worktree
<worktree>, so the worktree's copy of the same path is <copy>: edit that copy instead.
Reading the main checkout's copy of a path stays allowed. Nothing was written.
```

What stays allowed,
and each is a test of its own:

- the worktree's own copy of the same path,
  and any other worktree's copy;
- the run's scratch folder,
  and every other path outside the repository;
- a read of the main checkout,
  which most briefs tell a run to do;
- every path at all in a session that is not a run started in a worktree.

A run started in no worktree,
which is `--branch=none`,
and a run started in a folder that is in no repository,
are handed `off` and refuse nothing.
A Pi the driver did not start never loads the extension,
so a person's own session behaves exactly as it did before.
The feed says which of the two every run got,
as a `main-checkout-guard` line naming the folders or the word `off`.

The path is read the way Pi's own tools read it
(`resolveToCwd` in `dist/core/tools/path-utils.js` of `@earendil-works/pi-coding-agent` 1.6.0):
a leading `@`,
the Unicode spaces,
`~`
and a `file://` URL are Pi's own,
and only then is the path walked through the file system.
So `link/../x` is the folder above whatever `link` names,
which `path.resolve` would have read as this folder's own `x`.

#### A shell command that writes the main checkout

A `bash` call is read too,
because the two tools left the loudest hole open:
on 2026-11-27 a round's command wrote the main checkout's `package/git-policy/cli/README.md` without its own `cd`,
and on 2026-11-30 another round wrote three untracked files into the checkout's root (issue 6378,
both sightings in its body).
A command that only reads the checkout stays what most briefs tell a run to do,
so the guard reads the shell grammar with the analyzer this repository ships,
`@monochromatic-dev/agent-harness-shared-shell-command-analyzer`,
and refuses the call before any program runs (`src/paths-a-shell-command-writes.ts`).

What it refuses,
each a test of its own in the file beside this one,
`src/refusal-of-a-shell-command-that-writes-to-the-main-checkout.unit.test.ts`:

- a redirect that writes a file,
  `>` and `>>` alike,
  whose target lies there;
- the destination of `cp`,
  and every operand of `mv`,
  the source among them because a move removes it where it stands,
  including the one a `-t` or `--target-directory` names;
- every operand of `tee` and of `touch`;
- the files an in-place `sed` rewrites,
  in each spelling of the option (`--in-place`,
  `-i`,
  `-i.bak`,
  a cluster holding `i`);
- the folder of a `git -C` whose subcommand changes the repository,
  which is the analyzer's own reading of a mutating
  subcommand (`mutatesRepository` in its `src/git-subcommand-mutation.ts`);
- any of those the command reaches after changing into the checkout itself,
  as in `cd <main checkout> && printf x > written.txt`.

The folder a relative word is read from is the one the command line has reached at that word:
the session's own folder until a `cd` inside the command changes it,
and after that the folder the `cd` names.
Words are read with the quotes removed,
and each is resolved the way the `edit` and `write` guard resolves a path,
so `../../../package/x.ts` from a worktree is refused as the checkout's copy.

What it allows,
each a test of its own in the same file:
`cat`,
`grep` and every other command that only reads,
`git -C <main checkout> status`,
`sed` without in-place,
`cp <main checkout>/x <worktree>/y`,
`mv <worktree>/x <scratch>/y`,
every path of some worktree of the repository,
the run's scratch folder,
a folder whose name merely begins with the checkout's,
and every command of a session that is not a run started in a worktree.

What it still does not refuse,
named so a reader does not trust it further than it goes:

- a word the shell computes,
  `> "$HOME/x"` and `> "$(cat a-path)"` alike,
  which names no path this guard can compare;
- a `cd` whose folder the shell computes,
  as `cd "$WHERE" && printf x > y` does,
  or which names no folder (`cd`,
  `cd -`),
  after which every relative write is left unjudged;
- a command the analyzer's parser rejected,
  or one whose syntax it names rather than walks
  (`analyzeShellCommand(...).notUnderstoodNodeKinds`);
- a plain `git commit` in the session's own folder,
  and every program this reading does not name as a writer:
  a program of the run's own,
  `install`,
  `truncate`,
  `dd` and the rest;
- a command that runs a script file,
  whose own words the analyzer would have to open;
- a `bash` call in a Pi the driver did not start as a run in a worktree,
  which loads no guard at all.

These are the routes the guard's own reading does not judge,
and for a run the launcher started in a worktree they are refused by the second layer:
the unit's checkout is held read-only by systemd's path properties
("The unit is started with the checkout read-only" under `start-pi-run-in-a-worktree` below),
so the operating system refuses a write there whatever words the shell wrote.
What that layer leaves writable is its own list:
the repository configuration,
the refs of the shared Git directory,
the checkout's `.cache`,
a transient unit the manager starts,
and a container the run's own `podman` hands to that manager.

The refusal is one sentence,
shared with the `edit` and `write` refusal
(`src/the-words-of-a-refusal-of-a-write-to-the-main-checkout.ts`),
so a person reads one shape and not two:

```text
this run may not change the main checkout. The path this shell command writes "<given>"
is the main checkout's copy of that path, under <main checkout>. This run works in the
worktree <worktree>, so the worktree's copy of the same path is <copy>: write that copy
instead. Reading the main checkout's copy of a path stays allowed. Nothing was written.
```

An `edit` or a `write` keeps the words it answered with before this guard existed,
which the harness of the same sentence builds from the tool's own name.

It lives in this package's extension rather than in `pi-plugin/guardrail`,
which already depends on the analyzer and runs its guards on every `bash` call of a session that loads it:
a plugin guards only the sessions that load it,
and the driver never learns whether one did,
while `--extension` names this extension on every Pi the driver starts
(`src/main-checkout-guard-in-pi.ts`).
What that costs is one dependency and its row in the lockfile:
`package.json` names `@monochromatic-dev/agent-harness-shared-shell-command-analyzer` as a workspace dependency,
and `pnpm-lock.yaml` holds the importer entry `pnpm install --frozen-lockfile` reads for it,
so a branch that adds the dependency without regenerating the lock fails every workflow on `main`.

### The system service manager a run may not ask

A request an account's process makes to the system service manager does not fail:
polkit asks the person at the screen,
the dialog waits,
and the command ends only when that dialog is cancelled or expires.
It happened twice on this machine,
and both are recorded
(`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`):
a probe that ran `systemctl kill` on a system unit on 2026-11-22,
and on 2026-11-29 a round's own script that built `systemd-run systemd-run --user --scope ...`
and ran it again on every refusal.
The rule every brief carries tells a run to say `--user`,
and the script's words did say it:
the program name in front of them is what reached the system manager,
and a guard that reads typed commands could not see a program the run wrote.

So the guard is a program.
`src/arming-the-stand-ins-of-a-run-from-the-copy-in-its-folder.ts` makes `<run folder>/stand-ins-for-the-system-manager/`,
puts a link in it for each of `systemctl`,
`systemd-run`,
`reboot`,
`poweroff`,
`halt` and `shutdown`,
and puts that folder first on the `PATH` Pi is handed,
the way the checkout's Git wrapper is the `git` a session reaches.
Both routes end at the same links:
a typed command,
and a program of the run's that starts the tool by name.

The links point at `src/the-call-a-stand-in-passes-on.ts`,
a shell written into that folder on every start,
and that shell asks the copy of the guard described below in "The guard a run executes is its own",
which is `src/system-manager-guard-of-a-run.ts`.
Which link named an entry,
and which words the call gave it,
are read in one place,
`src/the-call-a-stand-in-was-given.ts`,
by both entries,
because a guard folder reaches an entry in two shapes:
a link that starts the entry itself,
where `argv[1]` is the link and the call's words follow it,
and the shell of a run armed today,
which names the link as the entry's first word after its own path.
An offset fixed for one shape drops a call's first word in the other,
which is what the twelve minutes after `9741f787ee` measured:
the rounds armed before that commit held links that started the entry themselves,
and `systemd-run --user --scope -- true` reached their guard as `systemd-run --scope -- true`
and was refused for a `--user` it had been given
(`doc/troubleshooting/a-merge-changed-the-guard-of-the-rounds-it-was-starting.md`).
The words are never read by counting them,
because a call's own first word can be a name the folder holds:
`systemctl reboot` is a verb,
not a link.
An entry that a link starts rather than the shell has nothing to run what it answers,
so it says on its standard error that the call it read was not run,
naming the call and the shell a run's guard folder writes beside its links,
and ends with a status that is neither zero nor a refusal's.
Either entry reads its words the way the tool's own parser reads them
(`src/reading-the-words-of-a-call-to-the-system-manager.ts`,
from the option table in `src/options-the-system-manager-tools-accept.data.ts`,
read out of systemd 262's own tables for `systemctl` and `systemd-run`):

- `--user` and `--system` are read in the order they stand,
and the last one wins,
as it does in the tool;
- `--host`,
`--machine` and `--capsule`,
with their short letters,
reach another machine's manager,
so a call that names one is refused wherever it stands;
- `systemctl` reads its options wherever they stand,
and stops at `--`;
- `systemd-run` stops at the first word that is not an option,
so everything after the command word belongs to that command,
which is how the doubled name asked the system manager;
- an option or a letter the table cannot place is refused rather than guessed at,
because an option nobody here knows may be one that picks a manager,
and the table is systemd 262's;
- every `--property=` and `-p` assignment before the command word is read,
with every spelling a caller can use
(`--property=NAME=VALUE`,
`--property NAME=VALUE`,
`-p NAME=VALUE`,
`-pNAME=VALUE`,
a short bundle ending in `p`,
and a unique long prefix),
and a later assignment of one property replaces an earlier one as systemd reads it;
a value that is empty or `infinity` sets no limit;
`--unit=` and `-u` are read the same way,
and `--scope` says which unit type the call starts.

A `systemd-run --user` call starts a scope or service whose control group is its own and inherits none of the run unit's caps.
So a `systemd-run --user` call that does not set `TasksMax`,
`MemoryMax`,
`CPUQuota` and `RuntimeMaxSec` is refused before it leaves this process,
and the refusal names each missing property on a line of its own,
with the `--property=NAME=<...>` word that adds it and how to size it.
The guard chooses no value and writes no number:
the caller sizes every property to its command.
`RuntimeMaxSec` applies to a scope on the systemd 262 this machine runs:
`systemd.scope(5)` says "Configures a maximum time for the scope to run.
If this is used and the scope has been active for longer than the specified time it is terminated and put into a failure state.
Pass \"infinity\" (the default) to configure no runtime limit",
and `systemd.service(5)` states the same limit for a service,
so the guard requires it on both.
A `--help` or `--version` call opens no unit and is not asked for the properties.
The controls are in `src/refusal-of-a-call-to-the-system-manager.unit.test.ts`,
including a hostile spelling for each property and a property that only stands after the command word.

A run's environment names `<run folder>/system-manager-units.jsonl` and a unit prefix made from the run folder's name.
For a `systemd-run --user` call whose words name no unit,
the guard adds `--unit=<prefix>-<pid>-<hex>` in front of the call's words,
and it appends `{"unit":"<name>"}` for each run unit it lets through.
The [libvirt session service](../../mvm/cli/src/libvirt-session-policy/unit.ts) is shared across runs.
The guard omits it from new cleanup manifests.
The driver skips its full and short names in old manifests before asking for a control group.
This preserves every client's running guests even when the first client exits.
The [cold start decision][shared-cold-start] lets the first client start the standard daemon.
The guard uses `mvm`'s own argument list and recalculates the memory ceiling from this host.
Only the exact `virtqemud` start with that ceiling can omit the per-run limits.
The normal slice and user manager checks remain in force.
A different program,
another unit name,
a different cap or an extra option still faces the ordinary guard.

[shared-cold-start]: ../../../doc/decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md#starting-the-shared-daemon-at-2026-12-21t142238-0500

The driver reads the manifest when the run ends,
asks `systemctl --user show` for each unit's `ControlGroup`,
and writes `1` to that control group's `cgroup.kill`,
falling back to `systemctl --user kill --signal=SIGKILL <unit>` where the cgroup file cannot be written;
it never finds or signals processes one by one.
The scopes and units it ended are in `summary.json`'s `endedUnits`.
This is the run's own record rather than the slice or the run unit's cgroup tree:
from the code and a real scope started from inside a run's unit,
a scope with `--slice=agent-work.slice` is a sibling under that shared slice,
not under the run unit's control group,
and systemd's automatic name (`run-p<pid>-i<id>.scope`) carries no run name.

A call that says `--user` runs,
and the shell becomes the real tool with `exec`,
so the call keeps its process number,
its exit status,
its output and its signals,
which is what most commands of a run are.
A Node program cannot be the one that becomes the tool:
it cannot keep a word that is not UTF-8,
and reaching any of its three streams puts the caller's descriptors into non-blocking mode
(`doc/troubleshooting/node-cannot-pass-on-a-calls-bytes-or-descriptors.md`).
So the entry answers the shell on a descriptor of its own,
with the real tool's path and then on the lines after it the words to put in front of the call's own,
and the shell reads that answer and `exec`s the tool.
Up to two words can stand there:
`--no-ask-password` for a call that only reads the system manager;
`--slice=agent.slice` for a `systemd-run --user` call whose own words name no slice;
and `--unit=<the run prefix and a fresh identifier>` for a `systemd-run --user` call whose own words name no unit
when the run's environment carries that prefix.
`systemd-run --user` starts its unit in `app.slice` unless the call names a slice,
so the unit of a slice-less call stood beside the owner's desktop applications,
where the polkit rule that answers a run's requests does not match it:
the rule's helper answers `run` only for a control group under `agent.slice`,
under `app.slice/pi-*` or under one of the two `claude-code-bash` patterns
(`polkit/an-agent-run-asked-polkit.sh`),
and a request from inside a unit it does not match is answered as such a request is today,
with a password dialog that waits on the owner's desktop.
So such a call is handed `--slice=agent.slice` in front of its own words,
which keeps it an option of the call wherever those words begin,
and every other call keeps exactly the words its caller wrote:
a call that names a `--slice` of its own keeps that word whatever its value,
so `systemd-run --user --scope --slice=agent-work.slice ...` reaches the tool as written,
and a call that names `--slice-inherit` keeps the slice the call itself runs in,
which is the run's own slice under `agent.slice` already.
A `systemctl` call is never given the word:
`--slice` is an option `systemd-run` reads and `systemctl` does not,
so a `systemctl` call is handed the words its caller wrote.
The controls over all of that are in `src/refusal-of-a-call-to-the-system-manager.unit.test.ts`,
beside the one in `src/system-manager-guard-of-a-run.unit.test.ts`
that reads the words a recording tool was handed through a link of a run's guard.
The one exception is a `systemd-run` whose command word is a name this folder stands in front of,
which is refused even with `--user`
("The names that end the machine" says why).
A call that only reads a system unit runs with `--no-ask-password` in front of its words,
and those verbs are the ones whose manager methods consult no polkit:
`status`,
`show`,
`cat`,
`list-units`,
`list-unit-files`,
`list-sockets`,
`list-timers`,
`list-jobs`,
`list-dependencies`,
`list-machines`,
`is-active`,
`is-failed`,
`is-enabled`,
`is-system-running`,
`get-default`,
`show-environment`,
`whoami` and `help`.
Every other call to the system manager is refused before it leaves the process,
with the status `77` (`EX_NOPERM`,
which no verb of either tool returns),
and a sentence that names the call,
says what it would have asked and that a request like that puts a password dialog on the owner's desktop,
says what to write instead,
says the program name is written once when the call's command word is a second manager client,
and says the refusal comes from the guard rather than a manager that was busy.
Each refusal is also appended to `<run folder>/system-manager-refusals.jsonl`,
so a reader of the run finds the attempts even when the model said nothing about them,
and the run's feed holds a `system-manager-guard` line naming the folder,
its links and each tool's real path.

The table is held against the tools this machine has by
`src/the-options-of-the-installed-tools-are-the-ones-this-table-holds.unit.test.ts`,
which gives each long name and short letter to the installed tool as `--user --<name>=1 --version`:
the tool reads the option and prints its version before any request,
so a name the table has wrong,
a name it lacks,
and a release whose options changed all fail there.

#### The names that end the machine

`reboot`,
`poweroff`,
`halt` and `shutdown` are not tools of their own here:
each is a symbolic link to `systemctl`
(`lrwxrwxrwx 1 root root 9 Nov  5 08:36 /usr/bin/reboot -> systemctl`),
so a run that typed one reached the real tool by `PATH` under a name this folder did not hold.
That is the sharpest word a run can say,
because the login manager's policy answers it with no dialog at all:
`power-off`,
`reboot`,
`suspend` and `hibernate` are `allow_active` `yes` in `/usr/share/polkit-1/actions/org.freedesktop.login1.policy`,
polkit resolves a process with no session of its own to its owner's graphical session,
and `/run/systemd/sessions/2` on this machine holds `STATE=active`;
so one typed word would end this machine and every run on it,
and rule `RBT` of `AGENTS.md` says what a reboot costs here.

So the folder holds a link for each of the four as well,
and no call of one of them runs:
the stand-in refuses every word it is given to them,
with status `77` and one sentence naming the call,
saying that no run may power this machine off,
reboot it,
halt it or put it to sleep,
and saying that a machine that needs restarting is the owner's to decide.
There is no word a run can add to make a call of `reboot` safe,
so the refusal does not read the words at all.

A `systemd-run` whose command word is a name this folder holds is refused the same way,
and this is the shape a control found during the round of 2026-11-30:
`systemd-run --user -- systemctl suspend` was let through,
because the unit a manager starts is handed the manager's own `PATH` rather than this run's,
so the guard's link was not in front of the `systemctl` inside it,
and a `--user` in front of the call selects which manager starts the unit,
not which `PATH` the unit gets.
The command word is read without the folder it stands in,
so `/usr/bin/systemctl reboot` is refused there too,
and `systemd-run --user --scope -- <command>` is what the sentence says to write instead:
a scope keeps this run's `PATH`,
so the guard's link is in front of the command it runs.

#### What it does not see

An absolute path names the real tool and skips this folder:
`/usr/bin/systemctl kill the-unit` and `/usr/bin/reboot` are not refused,
and neither is a program of the run's that hands its own child a `PATH` without this folder in front.
A program the run writes can also speak the bus itself,
which no folder of links can stand in front of.
The same limit covers the other clients of the system manager and the login manager a run could start:
`pkexec` and `run0`,
`busctl --system call org.freedesktop.login1 ...`,
`gdbus call --system`,
`dbus-send --system`,
`qdbus6 --system`,
`timedatectl set-time`,
`hostnamectl set-hostname`,
`loginctl terminate-session`
and `loginctl terminate-user`.
A `loginctl` power verb is not among them:
the `loginctl` of systemd 262 has none,
so `loginctl poweroff` answers `Unknown command verb` in the tool itself.

Three routes are worth naming where a reader meets them,
because no link on a `PATH` reaches them at all.

- The desktop's own interface:
  `/usr/share/dbus-1/services/org.kde.Shutdown.service` starts `plasma-shutdown`,
  whose interface holds `logoutAndShutdown` and `logoutAndReboot`,
  and a run that calls it on the session bus has asked a session process to shut the machine down.
  The request the login manager receives comes from that session process,
  which is the owner's own session,
  so polkit answers `allow_active` and no dialog stands.
  Nothing in this repository can refuse it:
  the requester is the desktop,
  not the run.
- `sudo reboot`,
  if the owner's account still holds the passwordless sudo recorded on 2026-11-17.
  A run may not run `sudo`;
  the rule is a sentence,
  and this guard cannot see the program.
- `systemctl --user exit`,
  which ends this account's user manager and every run under it.
  The guard hands `--user` calls to the real tool,
  and the real tool accepts this one.

What covers the routes in the first paragraph,
whatever a run types or writes,
is a polkit rule that refuses a request from a process of an agent's run without asking,
which is proposed and not installed
(`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`).
What the run's own unit could be denied instead,
and what each denial costs,
is in `doc/planning/a-run-cannot-power-the-machine-off-or-reboot-it.md`
with the policy and source lines that decided it.

#### The guard a run executes is its own

A link is a path,
not a copy:
until 2026-11-30 every run's links pointed at `src/system-manager-guard-stand-in.ts` in the main checkout,
so the guard of every running round was whatever that file held at the moment of a call.
A merge changed it under the twenty-four rounds then running,
which refused 1,918 calls in thirteen minutes,
and the merge was reverted
(`doc/troubleshooting/a-merge-changed-the-guard-of-the-rounds-it-was-starting.md`).

So a run is armed with a copy:
`armingOfTheStandIns` writes the guard's own files into
`<run folder>/stand-ins-for-the-system-manager/the-guards-source/`,
the shell the links point at names that copy's entry,
and nothing a call reads after arming lies outside the run's folder.
The copy is

- the entry,
  `src/system-manager-guard-of-a-run.ts`,
  and every file it imports
  (`src/the-call-a-stand-in-runs.ts`,
  `src/the-call-a-stand-in-was-given.ts`,
  `src/refusal-of-a-call-to-the-system-manager.ts`,
  `src/reading-the-words-of-a-call-to-the-system-manager.ts`,
  `src/required-properties-of-a-unit-the-guard-starts.ts`,
  `src/options-the-system-manager-tools-accept.data.ts`,
  `src/names-of-the-stand-ins.ts`,
  `src/error-code-of.ts`),
  byte for byte,
  with the mode that lets the kernel run the entry;
- a `package.json` saying `{"type": "module"}`,
  because Node reads a `.ts` file as an ES module only where the nearest manifest says so;
- the source folders for `@monochromatic-dev/caught-value-core`
  and [mvm's libvirt service policy](../../mvm/cli/src/libvirt-session-policy/index.ts),
  copied under `the-packages-the-guard-imports/` with links leading out of `node_modules`,
  because Node refuses to strip the types of a file under `node_modules`
  (`ERR_UNSUPPORTED_NODE_MODULES_TYPE_STRIPPING`);
- `armed-from.json`,
  which names the commit the copy was made from,
  the folder it was copied from,
  a digest of every file,
  and one digest of the whole copy.
  A folder no commit can be named for says so in that file instead of naming a commit it does not know.

`src/copying-a-runs-own-guard.ts` is the copying,
`src/names-of-a-runs-own-guard.ts` is the list of files and packages it holds,
and `src/the-folder-a-runs-guard-is-read-from.ts` finds the folder a driver reads them from:
the folder its own code is in when it runs from a checkout,
and `../../../src` beside a build when it runs from the package's build,
which is where the package ships its sources.

One thing the copy must not pick up is another run's guard.
A start happens inside the environment of the run that made it,
so the `PATH` a new run is handed has the arming run's guard first,
and the search for a real tool leaves out every path that names a guard's folder,
as it stands or as its link resolves.
What the search met before it left every guard's folder out is in
[A start inside another run's environment](../../../doc/troubleshooting/a-merge-changed-the-guard-of-the-rounds-it-was-starting.md#a-start-inside-another-runs-environment).

A run that resumes another's session is armed afresh:
a resumed run gets a run folder of its own (`nextRunNumber` in `src/start-pi-run-in-a-worktree.ts`)
and arming reads the code as it is at that moment,
so the resumed run executes what `main` holds then and the earlier run keeps what it was armed with.

#### The files kept for runs armed before this copy, and how a later change may delete them

The runs armed before 2026-11-30 hold links to `src/system-manager-guard-stand-in.ts` in the main checkout,
so that file is kept for them,
and its answers are pinned by `src/the-old-stand-in-entry-answers-as-main-does.unit.test.ts`.
The files it imports are the ones a run armed today executes as well,
so they are not a second copy of anything:
`src/the-call-a-stand-in-runs.ts`,
`src/the-call-a-stand-in-was-given.ts`,
`src/refusal-of-a-call-to-the-system-manager.ts`,
`src/reading-the-words-of-a-call-to-the-system-manager.ts`,
`src/required-properties-of-a-unit-the-guard-starts.ts`,
`src/options-the-system-manager-tools-accept.data.ts`,
`src/names-of-the-stand-ins.ts` and `src/error-code-of.ts`.
They read the link and the call's words through one function,
so no shape of a link can lose a word to either entry,
and a change to any of them moves both entries together.

`src/the-old-stand-in-entry-answers-as-main-does.unit.test.ts` is the control that keeps them honest.
It starts the entry the way an old link starts it,
through a link of the name `systemctl`,
`systemd-run` or `reboot`,
and fails when any of eight answers moves:
five calls a guard lets through,
the incident's `systemctl --user show app.slice --property=ControlGroup --property=Job` among them,
each beside the words the real tool is handed,
and three it refuses with the status `77`.

A later change may delete those seven files when no run folder holds a link to any of them,
which is a question about the runs folder and not about this repository:

```sh
# every link a run's guard folder holds, and what each points at
find "$HOME/temp/agent/pi-runs" -mindepth 3 -maxdepth 3 -path '*/stand-ins-for-the-system-manager/systemctl' -type l -exec readlink {} + | sort | uniq -c
```

The answer names `system-manager-guard-stand-in.ts` for every run armed before this change and
`passes-the-call-on-unchanged.sh` for every run armed after it,
and once no line names the former,
`src/the-old-stand-in-entry-answers-as-main-does.unit.test.ts` and that one file may go in one commit,
which leaves the files it imports in place because a run armed today executes them too.

#### What it costs

A call that the guard lets through pays Node's startup before the tool runs,
because the guard's decision is a Node program's.
Measured on this machine on 2026-11-29,
when the entry became the tool itself and no shell stood between the two,
three arms interleaved over 15 rounds
(`~/temp/agent/pi-shared-subagent-driver-a-runs-request-to-the-system-service-manager-is-refused-before-it-opens-a-password-dialog-scratch/keep/the-guards-added-time.jsonl`):
`systemctl --user is-active` took 4.96 ms bare and 37.34 ms through the guard,
a ratio of 7.3 (2.6 to 32.9 over the 15 pairs),
and `systemd-run --user --scope -- true` took 17.18 ms bare and 35.76 ms through the guard,
a ratio of 2.1 (0.6 to 2.9);
the control arm,
the bare tool measured twice,
gave 0.91 (0.3 to 1.8),
so the pair-wise extremes are that arm's noise and the medians are the measurement.
A compiled stand-in would cut most of the ~30 ms,
and is not built:
it would be a Rust package beside this one,
built before a run starts,
where the Git wrapper is Rust for the same reason.

What arming a run with its own copy costs is one write of the guard's files and one question to git.
Measured on this machine on 2026-11-30,
two arms interleaved over 15 rounds inside one process,
against a run folder of the same shape:
`armingOfTheStandIns` took a median 69.90 ms (60.92 to 81.65),
where the same arming without the copy took a median 0.72 ms (0.44 to 1.97),
and one call of `git rev-parse HEAD` through this repository's Git wrapper,
which is the question the record needs,
took a median 78.21 ms (60.73 to 249.59) over 15 rounds on the same loaded machine.
So the copy,
72,460 bytes in nine files,
is invisible beside that one question,
and a start of a round spends seconds on its worktree add and on Pi's own start before this matters.
A start that runs from a build finds the sources the package ships,
and one whose checkout holds no commit still arms,
recording why no commit could be named.

A call pays no more than it did:
`systemctl --user is-active an-ordinary-unit.service` through this run's own copy took a median 108.70 ms (94.18 to 146.25),
and through a link to `src/system-manager-guard-stand-in.ts` in a checkout,
which is what a run armed before this change holds,
a median 108.04 ms (90.45 to 134.33),
a ratio of 1.05 (0.82 to 1.30 over the 15 pairs),
where the control arm,
the tool alone measured twice,
gave 0.97 (0.72 to 2.22).
Both are Node starts,
and both strip types from TypeScript sources,
which is what the 108 ms is against the tool's own 5.55 ms.
A run started from this package's build now pays that stripping too,
where its links used to point at a built `.mjs` entry,
and what it buys is a guard no merge can change under it.

The four names this folder gained on 2026-11-30 cost a start four more links and nothing else:
no real tool is looked for behind them,
because no call of theirs is handed on,
and a name that is not in the folder costs the one failed `stat` it cost before.
Measured over 20 interleaved rounds on 2026-11-30,
the four links add 0.18 ms to a start whose whole arming step is 0.43 ms,
and a shell resolving `git` with this folder first on its `PATH` answers the same with six links in it as with two,
with a positive control of 500 links moving nothing either.

### The provider pools

A pool is how many runs one provider account answers at once,
which is not the work a run does.
Every limit sits in `src/pool-limits.ts` beside the owner's words or the measured refusal it came from,
and the commands read them from there.
Which model a pool runs,
and the order the pools are taken in,
come from [`package/pi-shared/model-pool/src/models-the-pi-pools-run.ts`](../model-pool/src/models-the-pi-pools-run.ts),
the one record Pi's router plugin reads too.
In the table's order,
which is also the order the counts print them in
and the order a run that names no model of its own takes the pools that accept one:

- `qwen-plan-deepseek`:
  the qwen plan's DeepSeek model,
  5 runs,
  a pool that a run naming no model of its own takes first since 2026-11-26.
  The owner that day answered the writers' order as "Qwen,
  opencode-go,
  flex (Recommended)" (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
  "The writers' order"),
  and kept its room of 5 until a run measures this model's.
  The writer's own member list is the reviewer's since 2026-11-27
  ("The writer's members become the reviewer's"),
  which leaves this pool first for a run that names no model of its own.
  No session lowers its 5.
  A quota ending is reported instead of lowering it.
  The owner answered that on 2026-11-30 with "Only your word (Recommended)":
  "both rows stay at 5 and change only when you say so;
  a session that sees a quota ending reports it to you,
  with the runs going counted by hand from the run feeds (no tool counts them)."
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "The two rows on the Qwen Token Plan").
  The owner reopened it on 2026-11-18:
  "Add my qwen individual token plan deepseek-v4.1-flash-1017 to the deepseek pool."
  and "Orderings:
  qwen individual token plan first."
  Those words supersede the removal of 2026-11-13
  ("Remove Qwen hosted Deepseek from the pool."),
  which had closed it at limit 0 for five days.
  Its 5 is taken from `qwen-token-plan` on the same plan rather than measured on this model,
  with that pool's reasoning below.
- `opencode-go`:
  20 runs,
  which a run that names no model of its own takes once `qwen-plan-deepseek` is full or closed.
  Its account has a weekly limit.
  The owner,
  2026-11-11:
  "Be careful with opencode go as it has a weekly limit and I'm 99% through the weekly limit."
  It was closed from then until the owner wrote,
  on 2026-11-16:
  "My opencode-go limits have been reset."
  It stands before both Neuralwatt pools because the owner ranked it so the same day:
  "Prefer opencode-go over neuralwatt because opencode-go uses my less versatile sub."
  That reverses the ranking of 2026-11-11
  ("In practice,
  opencode-go may have worse inference quality and worse speed than neuralwatt's flex,
  so prefer neuralwatt."),
  whose words about its speed are why a run moved there gets twice the wall clock it asked for,
  as on flex,
  until this pool's own runs have been timed.
  No control holds this pool's factor of two in place,
  so it can change with no test failing:
  it stands on the owner's words about this pool's speed,
  and this pool's own timed runs are what would move it.
  `PI_RUNS_POOL_LIMITS=opencode-go=0` closes it when its week is spent again,
  and default runs then go to `neuralwatt-flex`.
- `neuralwatt-flex`:
  DeepSeek flex at its `flex-10` tier,
  which waits a minute at most for capacity,
  and which a run that names no model of its own takes when `qwen-plan-deepseek`
  and `opencode-go` are full or closed.
  A start counts this lane at the account's own `flex_floor`,
  read from Neuralwatt's endpoint before the run starts,
  less the owner's margin of 2
  (see "The two flex lanes' limits are read at a start" below).
  The 20 the row carries in `src/pool-limits.ts` is the reading of 2026-11-09 less that margin,
  which is the last number on record,
  and a start never counts the lane at it.
  Flex answers about 100% slower,
  so a run moved there gets twice the wall clock it asked for.
  No run on the `flex-10` tier has been timed.
- `neuralwatt`:
  standard DeepSeek,
  closed to new runs (limit 0) since 2026-12-15.
  The owner wrote:
  "Change Neuralwatt's flex to flex 10,
  closing the standard Neuralwatt pool."
  (`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
  "Synthetic's member is its 1214 checkpoint,
  and Neuralwatt's flex pool is flex-10").
  Its `closed` field carries that reason,
  and a command asked to start a run naming this pool refuses it and shows it.
  Its runs are still counted there,
  and a run naming the launcher's own default provider and model still reads as a default run.
  `PI_RUNS_POOL_LIMITS=neuralwatt=<runs>` reopens it for one command.
- `neuralwatt-kimi-flex`:
  Kimi K3.1 Pro flex,
  taken only by a run that names that model,
  closed to new runs since 2026-11-15 while it keeps its limit of 20 (the room it returns to).
  The owner,
  2026-11-15:
  "I just checked my bills and found that Kimi K3.1 Pro is almost prohibitively expensive.
  Please use Sonnet for reviews and audits from now on.
  Close the Kimi pool for now,
  but let the already running runs finish.
  Anyway,
  I'll probably figure out something better in the next week."
  The runs already on it are still counted there and left to end,
  and a run that names its model gets no room while it is closed,
  so no start reads this lane's account floor either:
  a lane that takes no new run has no room a reading could set.
  `PI_RUNS_POOL_LIMITS=neuralwatt-kimi-flex=20` reopens it for one command,
  and a lane a caller set that way keeps the caller's number rather than a reading.
- `qwen-token-plan`:
  5 runs of Qwen 4 Max,
  taken only by a run that names that model.
  Reviews of a change run here.
  It ran the model's preview until 2026-12-15,
  and everything measured on this pool was measured on the preview.
  It took 18,
  the owner's number of 2026-11-11,
  until 2026-11-13.
  That day the plan answered eighteen reviews "429 … Allocated quota exceeded",
  its limit on tokens a minute,
  each with six to nine runs on the model going;
  Pi never retries that answer,
  so each one ended its run.
  Five does not prevent it:
  the same afternoon it ended three more runs with two and three runs on the model going.
  The provider says the plan's limits move with its overall load,
  that a limited caller waits about a minute and tries again,
  and that its largest personal tier is meant for six to eight agents at once,
  so five is a number inside that and a retry is what lets a run live through the answer.
  The measurements and the provider's words are beside the number in `src/pool-limits.ts`.
  That lowering is past:
  the same answer of 2026-11-30 says no session lowers either row and a quota ending is reported,
  so this 5 changes only when the owner says so.

### The two flex lanes' limits are read at a start

The owner decided on 2026-11-30 that the two Neuralwatt flex lanes follow the account and not a number in this table:
"before it starts a run,
the driver reads the model's `flex_floor` from Neuralwatt's endpoint and sets that lane's limit to it minus 2;
the key comes from the Neuralwatt plugin's own credential chain."
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The two Neuralwatt flex limits").
So every command that counts a pool's room reads it once,
at the start,
and the pools it counts are at the account's floor less the owner's 2,
which stays typed because it is the owner's margin.
`src/flex-floor-of-a-lane.ts` reads it,
`src/pools-at-the-accounts-flex-floor.ts` decides which lanes a start reads and what a reading leaves them,
and `src/pool-counts-before-a-launch.ts` is the one place a start wires them together.

Which lanes one start reads:
the flex lanes the run could be counted in that take new runs and that no caller set by hand.
A run naming no model of its own may be moved onto the DeepSeek flex lane,
so that lane is read;
a run pinned to a pool only its own model takes is read for that lane alone,
which is the only case the Kimi lane is ever read in.
A lane the owner closed is not read at all,
because no reading could give it room.

The key comes from the same three homes the Neuralwatt plugin resolves its own key through,
in the plugin's order.
First comes Pi's own `auth.json` credential for this provider.
Then the checkout's encrypted store answers with `NEURALWATT_API_KEY`.
Then the driver's own environment answers.
`src/neuralwatt-key-of-the-account.ts` reads those three and nothing else.
It is handed to one `fetch` in the driver's own process and never written anywhere:
no command line,
no log line,
no unit property,
no run folder.
A key Pi writes as a `${NAME}` reference or as a `!` command is Pi's own to resolve,
so that home answers nothing for one.

What a start does when the read fails is the fallback the decision left open,
which the coordinating session picked and the owner may veto:
that lane takes no new run at that start,
one line on standard error names the lane and the failure,
and a run that names no model of its own goes to the next pool of the owner's order.
No typed number stands in for a reading.
The read is bounded at 2,500 ms,
a bound taken from the measurement the `rate-limit-fallback` plugin's own read of this endpoint is bounded by,
and a read that reaches the bound is that lane's failure.

`PI_RUNS_POOL_LIMITS` still overrides by hand,
and it meets the reading this way:
the variable is applied first,
a lane it names keeps the caller's number and is not read,
and every other flex lane the start may take is read.
So `PI_RUNS_POOL_LIMITS=neuralwatt-flex=0` closes the lane without a request,
and `PI_RUNS_POOL_LIMITS=neuralwatt-kimi-flex=20` reopens a closed lane at 20 rather than at a reading.

A test that starts the gate or the launcher starts no request to Neuralwatt:
`PI_RUNS_FLEX_FLOOR_URL` names an endpoint of the test's own,
and `src/the-flex-lanes-follow-the-accounts-floor.unit.test.ts` answers the controls with a stand-in there.
A refused endpoint is one that is neither Neuralwatt nor this machine:
the key is sent nowhere else.

A closed pool takes no new run at all,
and keeps its place in the table,
so the count prints it at zero room (`neuralwatt-kimi-flex 0/0`) and the runs already on it are still counted where they are.
`drive-pi-subagent` and `start-pi-run-in-a-worktree` refuse a run whose `--provider` and `--model` name a closed pool,
before Pi starts and before a worktree,
a run folder or a unit is made,
and exit `5` rather than run it.
The refusal names the pool,
the reason its `closed` field gives,
and the open pools a run that names no model of its own may take instead,
in the table's order.
A worktree launch that names no provider is not refused for the pool its default provider and model name:
it takes the first open pool in the table's order,
counted the way the pool gate counts,
and is refused only when no pool such a run may take has room
(see the `start-pi-run-in-a-worktree` section below).
A provider and model that belong to no pool are not refused:
a stand-in and an audit's account are outside every pool.
Every pool's limit can be set for one command without a code change,
which is how a pool with a weekly or monthly quota is closed and reopened:
`PI_RUNS_POOL_LIMITS` holds `<pool name>=<n>` pairs separated by commas,
a limit of zero closes the pool,
and any number above zero is the room it takes again.
The two commands read that variable too,
so a pool reopened through it takes runs again for that one command.
The launcher gives it to the unit the run starts as,
because a unit inherits nothing from the shell that asked for it,
so the driver inside the unit reads the same setting the launcher did.
A setting one of these commands cannot read,
such as a pair naming no pool of the table or a limit that is no whole number,
refuses the runs it could have touched and names the setting and its fault;
the pool gate refuses every run that way,
because it counts every pool,
while a run whose provider and model belong to no pool is left alone.

```sh
# close OpenCode Go when its week is spent
env PI_RUNS_POOL_LIMITS=opencode-go=0 start-pi-run-when-a-pool-has-room --counts-only
# reopen Neuralwatt's Kimi flex pool, which the owner closed on 2026-11-15, for one command
env PI_RUNS_POOL_LIMITS=neuralwatt-kimi-flex=20 start-pi-run-when-a-pool-has-room --counts-only
# close the qwen plan's Qwen 4 Max pool for the day
env PI_RUNS_POOL_LIMITS=qwen-token-plan=0 start-pi-run-when-a-pool-has-room --counts-only
```

A pair naming no pool,
or holding anything but a whole number,
is refused rather than counted,
because a mistyped name would otherwise close nothing and read as though it had.
A run that names a model only one pool takes stays on that pool.
A run that resumes a session stays on the pool it named while that pool takes new runs,
with no wall factor;
a resume whose pool is closed takes the first pool with room,
because staying on a closed pool would refuse the run for ever.
Every other run takes the first pool with room,
in the order above.

A run is counted from its launcher's own command line while the launcher is still running,
and from the unit's `ExecStart` once the launcher has gone,
so a launcher that has not made its unit yet still holds its slot.
An audit (`sol-`) is counted in no pool,
because an audit runs on another account and competes for none of these slots.

A run whose pool cannot be read holds a slot in every pool it could be running on,
and the command names the unit it could not read on standard error:
every pool for an ordinary run,
the Kimi flex pool alone for a run named `kimi-`,
and no pool for an audit.
Holding a slot in each is the safe direction:
a guessed single pool read that pool full while the others read empty,
which is how runs sat on standard Neuralwatt while the count said it had room.
A count can therefore read fuller than the runs really are.

### Runs on Pi's virtual writer

Pi's `rate-limit-fallback` plugin publishes two virtual selections,
`rate-limit-fallback/writer` and `rate-limit-fallback/reviewer`
(`package/pi-plugin/rate-limit-fallback/README.md`).
A run on one holds no single pool,
and the driver counts it in none.
The owner,
2026-11-26,
asked how the driver's pool gate counts a run on the virtual writer:
"No count (Recommended)".
So the gate counts only the runs pinned to one pool,
and a run on `--provider=rate-limit-fallback --model=writer`,
or on the reviewer selection the same way,
holds no slot in any member pool,
because the router moves a refused request on by itself.
The members each selection's router may take are read from `VIRTUAL_POOLS` in `src/pool-limits.ts`,
in the order it tries them.
Both selections ask Synthetic's DeepSeek model too,
which belongs to no pool of this table and so is not in `memberPools`.

The writer asks the reviewer's members since 2026-11-27,
when the owner typed "Change writer's list to match the reviewer's list."
(`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
"The writer's members become the reviewer's").
The members and their order are the shared record's,
which the router asks from too,
so the two packages cannot disagree.

No pool's room decides whether a run on a virtual selection may start,
so it starts whatever any member's own count reads,
and its router moves each request on when a member refuses with a `429` before any output,
or passes it over when that member's own window cannot hold the request
(`src/member-admission.ts` in the plugin).
Since 2026-11-27 a selection advertises its head member's window,
1,000,000 tokens over the members both pools ask,
where it advertised the smallest member's 524,288 before,
so a run on a virtual selection may fill a million tokens before Pi compacts,
and Synthetic's member is asked only for the requests its own 524,288-token window can hold
(`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`,
section "Skip a member too small for the request,
and advertise the head's window").
A member a caller closes with `PI_RUNS_POOL_LIMITS` adds no room to any count,
and it does not by itself stop a run on the selection,
because the gate counts no run of it:
that member's provider refusal is what moves the request on.
A pool's own room bounds only the runs pinned to it,
and a run on a virtual selection neither fills a pool nor keeps one from taking a pinned run,
so a run that names no model of its own may take the first pool of the owner's order
while virtual-writer runs are going.

The counts line counts the runs pinned to each pool,
and says nothing about a virtual selection,
whose runs hold no slot to show.
A run on a virtual selection gets a line of its own when its launcher places it,
naming the members its router may take and saying it holds no slot in any pool.
A refusal names each member pool a run that names no provider may take,
with its count and the reason it takes no run now,
and gives the setting that gives a pool room again.
A run on the reviewer selection is counted the same way,
from the same pools.

A run on a virtual selection keeps the provider and model it named,
because that pair is what lets the plugin's router move a refused request on;
rewriting it into one member's pair would pin the run to that member.
It gets the largest wall factor of those members,
because the run keeps one wall clock wherever its router lands.
A run naming one pool directly is not this case:
that pool's own room takes it.

### The room a new run needs

No run starts while the volume that holds the repository,
every agent worktree and every build folder has less than 100 GiB free.
That volume filled on 2026-11-11 at 13:1x,
6.5 MB of 3.7 TB,
and every Pi driver exited at once with no summary.
Measured that day:
the pinned nightly's build folders held 372 GB for about 40 agent worktrees,
so about 9 GB an agent,
which makes the floor about eleven agents' builds.
`src/free-space-floor.ts` holds the volume and the floor,
and a refusal names the room it read and the floor it needed.

### `start-pi-run-when-a-pool-has-room`

It takes the worktree launcher's options,
plus these:

- `--name`:
  the run's name.
  Required unless `--counts-only` asks for the counts alone.
- `--runs-folder`:
  the folder the runs live in,
  `${HOME}/temp/agent/pi-runs` by default.
- `--counts-only`:
  print the counts and the room the build volume has,
  and start nothing.
  It needs no name and never refuses because a run is already going.
- `--session-of`:
  a run folder of this runs folder,
  whose session this run continues.
  The run may have ended,
  which is what `summary.json` says,
  or its unit may have been killed before it ended,
  which is the state the out-of-memory daemon,
  a `systemctl --user stop`,
  a unit's `RuntimeMaxSec` and a reboot each leave
  (the section "Continuing a run whose unit was killed").
  The value is the folder's own name
  as `copy-route-4`,
  or its path inside the runs folder,
  as `${HOME}/temp/agent/pi-runs/copy-route-4`,
  either of them with a trailing separator or without.
  A relative path is read under the runs folder rather than from the folder the command was started in,
  so the same words name the same folder wherever they are run.
  Any other value is refused in one line naming the value and those two forms,
  before anything is counted or started:
  a path beside the runs folder,
  the runs folder itself,
  a folder below a run folder,
  or an empty one.
  A run folder that names no session file this start can hand Pi,
  and one whose unit still runs,
  are each refused in one line naming what the start looked for
  (the same section).

The gate reads the words with the worktree launcher's own parser
and starts the run through the same start sequence that launcher calls,
in its own process.
It writes a pool it moved the run onto into `--provider` and `--model`,
multiplies `--wall` for a pool that answers more slowly,
turns `--session-of` into `--session`,
and adds `--no-enforce-task-time-limit` when that stretched wall passes the time one task has to fit in.
Every other word is the launcher's.

It prints its own answer,
and on a start the lines the start sequence prints,
and exits `0` when it started a run,
`3` when no pool has room or the build volume is under the floor,
and `4` when a run of that name is already going,
which is what the retrying start reads.
The counts line ends with `<n> GiB free on <volume>`,
and a refusal under the floor names that room,
the floor,
and the run it did not start.

Two environment variables exist so the gate's own tests read nothing of the machine they run on:
`PI_RUNS_PROCESS_FOLDER` points the process table at a folder the test made,
and `PI_RUNS_FREE_SPACE_BYTES` gives the build volume's room in bytes instead of reading the disk.
The worktree launcher reads `PI_RUNS_PROCESS_FOLDER` for the same reason,
for the count it makes of a launch that names no provider.
A caller starting real runs sets neither.
Either one can only make the gate count a run that is not there,
or start a run it would refuse.

### `start-pi-run-in-a-worktree`

This command makes the run's worktree and the run's own folder under `${HOME}/temp/agent`,
lets the run read that folder's path in its first prompt,
starts the driver as a capped unit,
and clears the folder beside its `keep/` once the run has ended
(the section "The scratch folder of a run").
The unit runs the driver on the node that is running this launcher (`process.execPath`),
not on a node found by a question of the task runner.
The launcher already runs on a node,
so no answer is known before the question is asked,
and on 2026-11-30 a start was given up because asking Mise for node took more than the thirty seconds a question of the machine gets under a mass start (issue 6785).
It takes these options:

- `--name`,
  `--branch`,
  `--prompt`,
  `--cpu-percent` (a percentage of one processor,
  so `200` is two processors),
  `--memory`,
  `--tasks`,
  and `--wall`,
  which are all required.
  A `--wall` above the time one task has to fit in,
  `TASK_TIME_LIMIT_SECONDS` in `src/run-settings-of-one-run.ts`,
  is refused before anything is made unless `--no-enforce-task-time-limit` is given.
- `--no-enforce-task-time-limit`:
  lets one task that cannot be split run past the time one task has to fit in.
- `--branch=none` runs in the checkout itself and makes no worktree.
- `--base`:
  the commit or branch the run's new branch starts at,
  `main` when it is not given.
  A fix for a reviewed branch names that branch;
  a review names the commit it reviews.
- `--run`:
  the run folder's number.
  Without it the next number no folder of that name holds is taken,
  so a restart never writes over an earlier run's summary.
  The folder's name is a claim,
  not a read:
  it is made by a directory creation that fails when the name is there,
  so two starts of one name at the same instant each get a folder of their own,
  the one that loses the number taking the next one.
  A number whose folder already holds anything refuses the launch,
  and so does the driver when it is given that folder,
  because whatever is there is another attempt's record,
  whether that attempt finished its summary or was killed before it,
  with two entries neither of them counts:
  `pi-plugins-refresh.txt`,
  the note the launcher itself writes there before it starts the driver,
  and `bin/`,
  the folder holding the run's own `podman`,
  which the launcher makes there just before it asks for the unit
  and the driver makes there when it starts a run whose launcher did not,
  and no run writes over one.
  The refusal names the folder and what it found there,
  and offers three ways out:
  a launch with no `--run`,
  whose folder takes the next number,
  a runs folder of its own,
  or moving that folder aside when nobody needs what it holds.
- `--turn-cap`:
  how many model turns the run may start.
  Without it the cap is a quarter above the longest finished run of the same kind,
  and a runs folder with no finished run refuses the launch rather than guess.
- `--idle-seconds`:
  how long to wait for a new steering message after Pi settles.
  It defaults to `0`,
  with no extra wait when nothing else holds the run.
- `--last-stretch-seconds` and `--report-reserve-seconds`:
  the wall-clock last stretch and report reserve the driver is given,
  whose defaults and shares are in the `drive-pi-subagent` options below.
- `--session`,
  `--provider`,
  `--model`,
  `--runs-folder`,
  and `--checkout-folder`.

The old option name `--cpu` is refused before a worktree,
a run folder,
a unit or a file is made,
with a sentence naming `--cpu-percent` and `cpuPercent`,
the unit in plain words,
and the value the caller gave.
An old launcher process carries the old name in the words it parsed when it wakes or resumes a run,
and the launcher carries that value over only when the run's own record names the session file the launch continues.
`src/old-cpu-option-of-a-resumed-run.ts` reads the record that names it:
the `session.json` or `summary.json` of a folder of that run's name under the runs folder.
That bridge is removed once no launcher started before 2026-12-20 can still be running.

A `--cpu-percent` below `25` is refused before a worktree,
before a run folder and before a unit is made,
naming the option,
that its unit is a percentage of one processor,
the value it got,
the smallest accepted value,
and the measured start cost that smallest value rests on
(`MINIMUM_CPU_PERCENT_OF_A_RUN` in `src/minimum-cpu-percent-of-a-run.ts`).
The driver records the CPU time the unit had used when Pi first answered on the feed's `state` line as `cpuUsedMicroseconds`,
so every later start adds to that measurement.

A start prints what every run going now holds open past the limit the finished runs give,
one line per finding under the unit it belongs to,
as soon as it has read its options and before its first refusal,
so even a start that is refused names them
(the section "What names a run with no watch running").
That read is no part of the start:
a runs folder or a unit listing it cannot read is printed as what could not be read,
and the start goes on.

`--provider` and `--model` name the pool the run takes.
A run naming a pool that takes no new run is refused before the worktree,
before the unit,
and before any question is put to the session,
with the status `5`:
the refusal names the pool,
the reason its `closed` field gives,
and the open pools a run that names no model of its own may take instead,
in the table's order.
A line that names only one of the two keeps the one it named,
and the refusal says which one it kept and which this launcher took,
so nothing tells a reader the command line named nothing when it named a model.
A provider and model that belong to no pool are not refused.

A command line that names no provider takes the first open pool in the owner's order,
which is the project's decision of 2026-11-23
(`doc/decision/pi-driver-closed-pools-and-the-worktree-launchers-default.md`):
`qwen-plan-deepseek`,
then `opencode-go`,
and Neuralwatt's flex pool when both are closed or full.
The pools of that order are the ones that take a run naming no model of its own,
so a pool that only a run naming its own model takes is never taken this way,
and a closed pool is never taken.
A command line naming no provider and no model reads as Neuralwatt's standard DeepSeek model,
whose pool is closed,
and it is placed on the first open pool rather than refused for that.

The pools are counted the way `start-pi-run-when-a-pool-has-room` counts them,
with the same functions and the same setting:
the launchers that have not made their unit yet and the units systemd lists,
each placed by the pool its own command line names,
which is why a run this launcher placed holds the slot it took for its whole life.
The run's own name is left out of that count,
because the launcher is already a launcher of that name and the slot it is choosing is the one it would hold,
and a resumed run keeps the pool its own model names while that pool takes new runs.
The launcher prints the pool it took beside every pool's count,
as `pool: <name>, the first open pool a run that names no provider may take: <count>/<limit>, ...`,
so a reader sees what was full.
A run no pool has room for is refused before anything is made,
with the status `3`,
naming every pool such a run may take,
why each takes no run now,
and what gives a pool room again.
A pool that answers more slowly gives the run more wall clock,
as the pool gate gives a run it moves there:
both `opencode-go` and the flex pool carry a wall factor of two,
which stretches `--wall` for the unit's `RuntimeMaxSec`,
the driver's wall clock and the launcher's own wait.
When the caller's own wall was within the time one task has to fit in and the stretch passes it,
the stretched clock carries `--no-enforce-task-time-limit` by itself.
A limits setting or a unit listing this launcher cannot read refuses the run that could have taken such a pool,
naming the setting or the fault and starting nothing,
because a run started on a guessed count could take a pool that is full.
A resumed run is started with the same command line it had,
so it takes the first open pool with room at that moment,
as its first start did.

The worktree is `<checkout-folder>/.claude/worktrees/pi-<name>`.
A branch this launcher creates starts at `--base`,
and a branch that already exists is added as it is,
keeping its own commits,
because moving it would rewrite work someone else may be reading;
the line the launcher prints says which of the two it did.
The add is bounded by the wrapper's own silence and never by a clock,
which is the owner's answer of 2026-11-29,
in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"How a slow `git worktree add` is judged:
a bound on silence".
An add that goes on showing work is waited for however long it takes,
and one that shows none stops being waited for after the window its step runs under:
60 seconds for a quick query step and 300 for a bulk one,
the wrapper's own two figures.
The add is never ended,
killed or abandoned:
when the window passes the command says so and leaves the add running to its end.
The wrapper states them in its README,
defines them in the one file of its source that declares both windows,
and names the subcommands that separate the two kinds of step there too.
`CLI_GIT_CHILD_WAIT_SECONDS` in the launcher's environment gives both windows one figure of the person's own,
read the way the wrapper reads it,
so a launcher never stops waiting for an add on a window the wrapper would not use.
`quiet-windows-of-the-git-wrapper.unit.test.ts` holds four controls to that source file
and one to the wrapper's README,
and fails when any of them would differ.
It finds that file by walking `package/git-policy/cli/src` for the one file that declares both windows,
so no folder path of its own stands in the control.

What counts as a sign of work is what the wrapper counts,
read the way a launcher can read it:

- the lines of the wrapper's two notices,
  the standing notice and its notice of a Git child,
  are read for the step or the child they name and never for the seconds they count,
  so a notice that names the same step again is no sign of work;
  both notices are printed by a clock,
  and a copy that stopped would print one for ever,
  as `add_standing_notice.rs` and `wait_progress.rs` both say;
- any other line is a sign of work,
  because the wrapper and Git print one only for something that happened,
  such as Git's own `Updating files: 12% (3221/26836)` meter;
- the bytes the add's process tree moves on the disk are a sign of work,
  from `read_bytes` plus `write_bytes` of `/proc/<pid>/io` for the add and every process it started.
  This is the sign the lines cannot give:
  the copy of the checkout's ignored state runs inside the wrapper,
  and prints nothing but the standing notice,
  while an add of 2026-11-27 spent 801 to 891 seconds in it and moved bytes.
  The figure is the block layer's and not the `rchar` and `wchar` the wrapper sums for a push,
  for the reason the wrapper itself recorded:
  `git-lfs` wrote its own upload meter while it waited,
  and "each of those lines reset the window",
  so a process's account of its waiting is no work.
  An add's notices are written from inside the process whose bytes would be counted,
  so counting them would keep a wedged add alive for ever.
  Processor time is left out for the same reason,
  and a task able to run or waiting for the disk is left out so that a stuck add is noticed after the window:
  a process wedged in the kernel moves no bytes and prints nothing.

What that gives up,
which the owner's answer states:
an add on a busy machine takes longer instead of failing,
and a stuck add is noticed only after its window.
Two limits are worth naming.
An add whose copy moves no disk byte for a whole window,
while its lines only count,
stops being waited for at the window;
a kernel that keeps a whole copy in its cache could produce that for a short while,
and the add is left running to its end instead of being killed.
And an add wedged in an uninterruptible wait is left running at the window rather than waited for,
which is the opposite of what the wrapper does for the Git steps it watches itself.

The launcher runs that add through `runWatchedCommand`,
which starts the command,
reads its standard error as it arrives,
and looks at its process tree every second.
Once a whole window has passed with no sign of work it stops waiting,
hands each of the add's pipes to a detached keeper that drains it,
and lets its own process end without waiting for the add.
The line the failed start then prints names the add,
the step it last said it was in,
the window that held,
which kind of step that window belongs to,
and `CLI_GIT_CHILD_WAIT_SECONDS` as what changes it,
and says the add was left running to its end,
because an add left to finish on a machine that was only slow is a cost a reader has to be able to read and act on.
No command of this package kills a `git worktree add` that is still running,
and one that must stop waiting leaves the add running and says so.

An attempt that ended non-zero on its own is cleared and tried once more,
and when both attempts fail the branch the first one made is removed too:
whoever makes a thing cleans it up,
and `git branch --delete`,
never the forced form,
is what decides,
so a branch holding anything unmerged stays and the line that says the start failed names it.
Nothing is cleared,
retried or deleted while an add is still running.
The clearing,
`git worktree remove --force`,
keeps a bound of its own,
which is a clock of fifteen minutes:
it is another program with another job,
this launcher reads no progress of it,
and leaving a clock over the add itself would make "the add's bound is progress and no longer a clock" false.
A removal of what an ended add left took 25 to 124 seconds on 2026-11-27,
so fifteen minutes is a bound rather than a measurement.
The add's own children keep the pipes they were given,
so the launcher answers at the command's own exit,
and gives the last bytes of a pipe a quarter of a second.
The checkout it works in is the repository,
found by walking up from the folder it was started in to the folder a checkout marks and then reading which repository that
folder belongs to:
a linked worktree's `.git` is a file naming the Git directory it was given,
whose `commondir` names the Git directory every worktree shares.
Every command of this package that needs the repository finds it the same way from anywhere inside it or inside a linked
worktree,
so a run's worktree is never made inside another worktree and a default never names two different folders.
A checkout that keeps its Git directory elsewhere,
such as a submodule,
is not read that way and is named with `--checkout-folder`.
Reading folder by folder is also what works here at all:
this repository's Git wrapper refuses every command whose folder is not the root of the repository,
and a command of this package runs from the package's own folder.
On 2026-11-11 that refusal ended all ten starts of a batch before any of them made a worktree.

The worktree holds what the checkout held when the add filled it:
the files the branch has checked out,
and the checkout's ignored files copied in,
`node_modules`,
the build folders and the toolchain launchers among them
([Repairing package-manager state in a new worktree](../../git-policy/cli/README.md#repairing-package-manager-state-in-a-new-worktree)).
That copy keeps the checkout's own links,
which name the folder they were made in.
So the wrapper's add repairs those links in the new worktree,
through the commit service where one answers and itself otherwise
([what the repair runs](../../git-policy/cli/README.md#repairing-package-manager-state-in-a-new-worktree)).
pnpm's relink runs where `pnpm-lock.yaml` and `node_modules` are both there;
a worktree whose copy ended before it reached them is filled by the next command run in it;
and a checkout that held no `node_modules` at all has none to copy,
so its worktree has none for pnpm's relink to rewrite.

This launcher runs no install of its own.
That relink is the install a copied worktree needs,
so a second one started in the same window is what left two worktrees on 2026-11-21
whose ignored-state copy could never finish,
with a warning about each on every `git` command of every session until they were removed
(issue 6339).
It used to run `pnpm install --offline --frozen-lockfile` through Mise in the new worktree straight after the add
and print `dependencies: status <n>`:
the same install as the wrapper's relink,
which it could only repeat,
and its status stopped nothing and named nothing a reader could act on
(issue 6418).
It now prints one line saying where the worktree's `node_modules` comes from,
and one line after it saying which of the queue's states that relink is in.
Before reusing a worktree,
the launcher requires an ordinary `.git` pointer file.
It never runs Git inside a copied `.git` directory.
It checks that the checkout registered this path,
the common Git directory agrees,
the full branch reference is the one requested,
and the folder and index both hold checkout entries.
A tag with the same name as the branch does not prevent reuse.
Local edits and missing dependencies also allow reuse.
A refused path stays in place and other launches can continue.

A reused worktree needs no new add.
The launcher reads the state of any relink already requested and installs nothing itself.

For as long as the service has not run that record,
the worktree holds the copied links,
which is the state the copy left.
The line after the add reads the queue once:
it asks git for the common Git directory in the new worktree,
reads the four state folders under it
(`<git-common-dir>/monochromatic-git-policy-cli/work/pending`,
`claimed`,
`done` and `failed`),
and compares each `relink-…` record's own `repository` field with the worktree the add made,
answering the state of the newest record that names it.
The folder it read is in the line,
so one look at the line answers whether the relinking has finished:
`done` says the service finished the record,
`pending` and `claimed` say it has not,
and `failed` says the service gave it up
(`package/git-policy/cli/README.md`,
"What the hand-over costs you").
A worktree no record names is said as that,
and a queue the launcher cannot read is said as a state it could not read,
never as `done`.
That doesn't tell a run when the relink has finished either:
the line is printed once,
before the unit starts,
so a run whose first commands need `node_modules` may still read it while it is being rewritten;
the wrapper's own reading of that cost is in `package/git-policy/cli/README.md`,
"What the hand-over costs you".
The launcher does not wait for the relink:
the coordinating session took that choice on 2026-12-07,
veto open,
under the owner's instruction to take non-destructive choices
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
its section "The session's determinations of 2026-12-07T05:16:33-05:00").
The read is the launcher's own and carries no wait of its own:
the question to git is bounded the way every other git question of this launcher is (two minutes),
and the pass over the queue is one listing of four folders and one read of each `relink-…` record there,
which is bounded by how many records the queue holds rather than by a clock.
Measured on this repository's queue on 2026-12-07,
4,337 relink records took 167 to 199 ms on each of three warm passes and 3.3 s on the first cold one,
so a start pays a moment rather than a wait
(issue 6339).

Three further cases are open,
and no record decides them.
A checkout that held no `node_modules` when the add filled the worktree copies nothing for pnpm's relink to rewrite,
so the run starts without dependencies;
the install this launcher ran until 2026-11-27 made them from the offline store whenever the store held every tarball.
A worktree that was already there holds what the add that made it left,
which nothing here hands a relink over for;
the queue line reads the state of any record naming it and installs nothing for it.
The install this launcher used to run applied to it as well.
And the `git` this launcher makes the worktree with is the one its own `PATH` names,
while the preflight above checks the `git` the session would run:
a plain `git worktree add` copies no ignored files and relinks nothing,
so both lines this launcher prints would be wrong about such a worktree,
and the run would start without the dependencies the checkout holds.
A run that finds something its build needs missing names it in its report
(`doc/rules-every-pi-brief-carries.md`).

The unit's `RuntimeMaxSec` is the run's wall clock plus what the driver needs to put the run away,
which is the only bound that reaches a driver stuck in a file system call.
The unit carries the runtime directory the launcher itself reached the manager through,
but only when the manager's own socket is in it,
because every brief on this machine tells a run to put its commands into a `systemd-run --user --scope` of their own,
and a scope reaches the manager through that folder.
A launcher whose `XDG_RUNTIME_DIR` is not the manager's (a disposable one,
an ssh session,
a login session's scope) would otherwise hand the run a folder whose scopes cannot reach the manager at all:
measured,
a scope there ends `Failed to connect to user scope bus via local transport`,
and a commit through this repository's Git wrapper ends by failing to find the wrapper's commit service.
Where the socket is not in that folder the unit is given no runtime directory,
and inherits the manager's own,
which is what a start did before this question existed.
A review read the bus client's `Argument list too long` from a scope inside a run's unit
as a fault of these properties,
and it was not one:
with the unit's own runtime directory the same properties start a scope,
and with a runtime directory that holds no manager socket every property set fails the same way,
measured with the read-only set,
the writable set and both.
The repository's own test starts a scope from inside the unit the launcher builds,
and requires the checkout to stay read-only around it.

Inside the unit `gh` keeps its login (issue 6998),
and a run's unit holds its own copy of every worktree's mount,
which the Git wrapper's removal leaves out of the holders that stop it when no task of the run works in that worktree,
so a finished worktree is removed while runs go on (issue 7037).
The guard that reads each shell command for a write into the main checkout stays on beside the enclosure.

The unit is started with the checkout read-only:
the checkout's own path is a `ReadOnlyPaths=`,
and a `ReadWritePaths=` carves the run's worktree out of it,
its Git directory,
the Git directory every worktree shares,
the checkout's `.cache`,
and the run's folder.
A unit with a path property runs in a private mount namespace,
where AppArmor's local `gh` profile refuses the session bus socket with `EACCES`:
`/run/user/<uid>/bus` is a disconnected path there,
so `gh` loses its keyring login,
and an enclosed `git` cannot fill a GitHub password through `gh auth git-credential` either.
The remedy is a widened host profile,
not a wrapper around `gh`
(`doc/troubleshooting/gh-has-no-login-in-a-private-mount-namespace-under-apparmor.md`),
and this workstation has it.
A write a run makes anywhere else under the checkout is refused by the operating system with `Read-only file system`,
which is what a run's agent sees when it tries.
The folders are Git's own answers about the checkout,
asked with `git rev-parse --path-format=absolute`,
so a checkout whose Git directory lives elsewhere keeps working;
a folder systemd would leave out of the unit when it is missing carries its `-` prefix,
which is only the marker of a checkout Git cannot name.
The checkout's `.cache` is not one of those:
systemd ignores a writable path that is not there,
so a `-` prefix would let the unit start and then refuse the very folder a tool makes by installing itself,
and the launcher makes that folder right before it asks for the unit,
which is what lets a checkout whose first run must install a tool work at all.
A run started with `--branch=none` works in the checkout itself and so gets no writable worktree:
it can read the checkout and run its tools there,
and it cannot change a file of it.
It gets no writable Git folder either,
which is the mode rather than a path:
the checkout is read-only there,
so there is nothing of its own to commit,
and a writable Git directory would let it write `HEAD` and the refs of a checkout it cannot change otherwise,
which is how a run that could not edit one file still moved `main` backwards in a review's reproduction.
A run with a worktree of its own keeps both Git directories writable,
and that is where its refs are writable too:
Git writes a branch by renaming a lock file in the folder that holds it,
so a unit that may write its own branch may write `refs/heads` with it,
and a folder list cannot say "this branch and no other".

On 2026-11-14 two runs wrote into the main checkout:
one wrote twenty new files and four edits there over fifty minutes while its own worktree was empty,
because its brief named main-checkout paths to read and nothing stopped the same paths from being written.

What this confinement does not reach,
measured on 2026-11-16 and 2026-11-17 with stand-in units of this package and two reviews of it,
each with the write that shows it,
so that nobody takes the confinement for more than it is.
Each of these is a hole `main` has too,
and wider,
because `main` confines nothing.

A run with a worktree can move,
delete or write the root of its repository's Git directory.
Git writes a ref by renaming a lock file in the folder that holds it,
so a run that may write its own branch may write `refs/heads` with it,
and a folder list cannot say "this branch and no other":
`git update-ref refs/heads/main <commit>`,
`git branch -f` and `git update-ref -d refs/heads/main` all work,
and deleting `main` leaves a checkout that reads "No commits yet on main".
Protecting `refs/heads/main` itself as a read-only path does not stop it,
because the rename replaces the file.
The same folder's root stays writable for Git's own housekeeping,
so a run can write `index.lock`,
`MERGE_HEAD`,
`ORIG_HEAD`,
`rebase-merge/`,
`refs/replace/<sha>`,
`objects/info/alternates` and `logs/HEAD` there;
a planted `index.lock` makes the owner's next `git commit` in the checkout fail,
and a planted replace ref changes what `git log` shows for a commit.
A plain `git commit` run in the checkout can land on `main` when the index needs no rewrite,
which is the shape of the incident this branch was made for.

A run can write its repository's configuration.
`git push -u`,
`git branch --set-upstream-to` and `git switch -c x origin/y` record the upstream there,
and with the file read-only they ended zero having recorded nothing,
which is worse than a refusal,
so the file is writable and a run may add settings to it,
`core.fsmonitor` and `core.hooksPath` among them.
The `HEAD`,
the index and the hooks stay read-only,
so a hook named in the configuration is not there to run;
a program named as a file monitor is.

A run may write its worktree's `.git` file,
which names where its Git directory is.
The launcher runs `git status` in the worktree after the run ends,
and a file monitor or a filter the run configured can be what that command then runs,
as the launcher rather than inside the unit.

The checkout's `.cache` stays writable and holds the programs this session runs.
This repository's tools install their launchers there,
and a tool that makes the folder itself would be refused without the grant.
It stays writable in the `--branch=none` mode too.
Measured:
a real Pants build and type-lint pass with `.cache` read-only,
so the grant is wider than the build needs.
A run could overwrite `<checkout>/.cache/chromapm-bin/<tool>`,
and a session that runs that tool afterwards runs the run's text.

A run can ask the user manager for a transient unit,
and that unit is not confined.
A `systemd-run --user --unit=<name> …` started inside the unit is a service,
which the manager starts in the host's mount namespace,
so it can write anywhere its user can,
the checkout included,
from a run with a worktree and from a run without one.
A scope stays in the caller's namespace and is confined as the run is.
This cannot be closed from inside the unit:
the manager is outside it,
and a run needs the manager for the scopes every brief asks of it.
Measured:
the file an inner service wrote into the checkout was there afterwards.

`podman` works through a program the run's unit has first on its `PATH`,
which hands each command to a service of the account's manager,
outside the unit's namespace and mounts,
and that container is therefore outside the confinement:
it can mount the checkout writable and write it,
and it reads the manager's environment rather than the run's.
The launcher resolves the account's own `podman` once from the session's path when it makes the run's `bin/` folder,
and writes that path in `bin/account-podman.json` beside its `podman` link
(`src/the-account-podman-of-a-run.ts`).
The driver also makes that folder and puts it first on Pi's `PATH` (`src/environment-of-a-run.ts`),
so a run started by `drive-pi-subagent` directly reaches the run's own podman too.
The hand-over reads that record before it falls back to the `PATH` it was started with,
so a hand-over started with no `PATH`,
as Pants fingerprints a `system_binary` candidate,
still answers through the account's podman,
and it still refuses any candidate that resolves to the hand-over itself.
When its environment lacks `XDG_RUNTIME_DIR`,
the hand-over adds the account's `/run/user/<uid>` folder
when the manager's own socket is there,
so `systemd-run` reaches the manager from the empty environment Pants fingerprints with.
A command that only asks for podman's version or help still answers outside a run's unit,
because it starts no container;
a container command outside one is refused because there is no run's unit to label the container with.
A container is not in the run's unit either,
and its `conmon` runs under the account manager's pause process,
so stopping the service or its `RuntimeMaxSec` alone left the container running
(issue 7052).
The unit that owns a hand-over is the run's own `pi-*.service` unit,
found through the process's ancestors when the command runs in a scope the run started,
because that scope sits in the shared slice as a sibling of the run's unit
(`src/the-run-unit-of-a-hand-over.ts`).
The transient service carries `BindsTo=` and `After=` on that run unit,
so ending the run stops the service.
A `run` command's service also carries `ExecStop=` and `ExecStopPost=`,
which run `podman rm --force --time=0 --ignore --filter label=pi-container-service=<service unit>`
to remove the one container that hand-over labelled
(`src/container-service-lifecycle.ts`).
A `create` or `start` command's service carries the binding and no stop removal,
so the container a `create` made or a `start --attach` left stopped stays for a later `podman cp`.
The container gets podman's own `--timeout` of the service's bound (`CONTAINER_SERVICE_SECONDS`),
so it ends within that bound even if the service's `RuntimeMaxSec` kills only the client
(`podman-run(1)` and `podman-create(1)`).
The launcher still removes what a run left,
by the `pi-container-of=` label its containers carry once the run's unit has ended,
including a container created or left stopped in a scope the run started
(`src/containers-of-a-run-that-ended.ts`).
The service carries `KillMode=process`,
because the manager's default killed the cleanup child,
`conmon`,
`fuse-overlayfs` and the network helper as soon as the podman client exited;
that left a stopped container whose rootfs was gone while its record still named the merged folder,
and a later `podman cp` from it failed with `could not be found on container`.

That program also keeps a run from reaching the containers of others.
Before it hands a command on,
it asks the account's own `podman` for its `ps --all --format json` container list through the same manager route,
and refuses the command when a container the command would reach does not carry this run's label
`pi-container-of=<the run's unit>`:
the run's own unit is found through the process's ancestors when the command runs in a scope the run started,
so every scope of a run sees that run's containers and no other run's.

- `podman system migrate`,
  `podman system reset`,
  `podman system prune`,
  `podman container prune` and `podman pod prune`,
  when any container the account holds lacks this run's label;
- `podman stop`,
  `kill`,
  `rm`,
  `pause`,
  `restart` and their `podman container` forms,
  when they name a container without this run's label,
  or when `--all`,
  `--latest` or `--filter` would reach one.
  A `--cidfile` is read and its ids are checked;
  `--depend` and any option the guard's installed podman 6.2.1 table does not know
  are refused as commands whose reach podman cannot state.

Everything else stays allowed,
and so do these commands when they reach only this run's own containers.
The guard passes the command's `--filter` and `--latest` selectors to the listing,
and its `--all` covers the states the command's own man page says it reaches,
so a stopped container of another run does not refuse `podman stop --all` while another run's running one does.
If podman cannot list the containers or its answer cannot be read,
the command is refused and the refusal says that podman could not say what it would reach.
A refusal ends with status `78` (`PODMAN_GUARD_REFUSAL_EXIT_STATUS`),
names the protected container and the run its label names when that is known,
and gives the three ways out of the troubleshooting page:
run it on a machine at Beam,
which has a Podman of its own (`package/mvm/cli/README.md`,
`run-commit`);
leave it to whoever lands the branch,
who runs it in the main checkout,
which Podman sees;
or say in the report that the check did not run,
and not that it failed
(`doc/troubleshooting/podman-cannot-see-a-zfs-worktree-mounted-after-its-pause-process-started.md`).

The guard's stand-in tests are `src/a-podman-command-that-reaches-containers-of-others.unit.test.ts`:
they use a stand-in `podman` that prints a container list and writes down what it was asked,
with a stand-in `systemd-run`,
so no real podman command and no manager is asked.
They also write a fixture process tree in which a scope's parent shell is in the run's unit,
and check that the guard,
the create label and the start binding use that run's unit.
`src/a-podman-hand-over-answers-version-with-no-search-path.unit.test.ts` starts the run's `bin/podman` link with no
`PATH` and checks that it answers `--version` through the account's podman recorded beside the link,
both inside a run's unit and outside one,
and that a record naming the hand-over itself is refused.
The owning-unit walk is controlled by `src/the-run-unit-of-a-hand-over.unit.test.ts`,
which feeds fixture process records and checks the run unit above a scope,
nested scopes,
no run unit above,
a loop and the bound.
`src/containers-of-a-run-that-ended.unit.test.ts` hands the cleanup a stand-in run command,
and checks the run unit label it asks podman for,
what it removes and what it reports on each answer.
The container lifetime control is `src/an-agent-container-ends-when-its-run-ends.unit.test.ts`:
it starts its own named container through the hand-over,
ends the unit named to the hand-over,
and checks that the container is gone;
on a machine with no answering manager,
no account podman,
or without the image the container runs,
it fails as [a test without what it needs](#a-test-without-what-it-needs-fails) does.

The rest of the paragraph below is what stood before that program existed,
kept for the measurements it names.
Any path property makes the unit run in a user namespace of its own that maps one uid,
because the manager can only mount inside a namespace it owns,
and that namespace cannot hand `newuidmap` the subuid range rootless containers need:
`podman unshare`,
`podman run` and `newuidmap` all end with `write to uid_map failed: Operation not permitted`.
`PrivateUsers=`,
`ProtectSystem=` and `PrivateMounts=` change none of that,
and dropping the path properties gives the containers back and the confinement up.
The project's rule that work which may exhaust the host goes into `podman run` is therefore not kept by a run
inside this unit;
the owner decides which of the two gives.

`link()` and `rename()` between two writable folders,
and between one of them and anything else,
end `EXDEV`.
Each writable folder is its own bind mount,
so a cross-mount link or rename is refused where `main` allows it;
`cp --reflink=always` and `mv` (which falls back to a copy) still work.
No tool of this repository was found to break on it:
a commit,
merge,
rebase,
stash,
`gc`,
`repack`,
a `pnpm install` and a Cargo build all ran inside the unit.
A write to `HEAD` or the index is refused with `Device or resource busy` where a plain write is refused with
`Read-only file system`,
because those two are single-file bind mounts.

Filesystem calls before any unit exists are not all bounded.
Reading a folder as the file system names it and reading an ordinary file are bounded;
`access`,
`stat`,
`mkdir`,
`readdir` and `writeFile` on the paths a start reads before it asks for the unit are not,
so a filesystem that stops answering can still stop a start there.

A run's driver is given a path systemd would expand only if the unit did not say otherwise,
and the unit now says otherwise:
it carries `--expand-environment=no`,
so a checkout folder holding `${HOME}` reaches the driver as written.

Every path in those two properties is quoted as one systemd item,
and only a backslash or a double quote inside it is escaped,
because systemd reads each property as a space-separated list:
a checkout folder whose path carries a space,
a quote or a line break would otherwise be split into several paths,
or break the parse,
and the unit would refuse to start with `Invalid ReadOnlyPaths`.
A folder that is not an absolute path cannot be named in those properties at all,
so a relative `--checkout-folder` or `--runs-folder` refuses the start,
naming the folder and what systemd takes,
before anything is made.

The folders a unit may write are Git's own answers about the checkout,
asked with `git rev-parse --path-format=absolute` once per folder,
never rebuilt from the files Git writes there:
a checkout whose Git directory is kept elsewhere and a submodule both carry no `commondir`,
and a walk that guesses names the folder above the checkout,
which would grant the checkout writable with it.
The folders Git names as its own are writable wherever they lie,
the checkout's files being what is read-only:
a bare repository's Git directory is the checkout itself,
and a commit there fails if that folder stays read-only.
Inside that Git directory a run writes its own worktree's state,
new objects,
its branch's ref,
the reflogs,
and what Git's own housekeeping needs,
and seven names inside it are read-only instead:
`HEAD`,
`index`,
`config`,
`config.worktree`,
`hooks`,
`info`,
and `worktrees`,
which is held read-only with the run's own worktree directory carved out of it.
That is what a run does not need and a review measured a run doing when the whole directory was writable:
retargeting the checkout,
replacing its index,
planting a hook a later plain `git` there would run,
adding configuration,
and writing into another run's Git directory.
Those names carry systemd's `-` prefix,
so a repository that has no `info` folder or no `config.worktree` still starts.
The checkout and those folders are compared as the file system names them,
with symbolic links resolved,
so a path reached through a link and the same path written as its target are one folder.
A Git folder that holds the checkout is refused,
and so is a checkout Git cannot describe,
because a start that cannot say which folders a run writes does not start.
One question per folder,
and only that answer's own final newline taken off,
because a Git pathname may hold a newline:
two answers in one stream cannot be told apart from one pathname with a newline in it,
and trimming would eat a pathname's own trailing space,
so a valid checkout named that way was refused before this.
A checkout whose path holds a line feed cannot be committed in here for another reason:
this repository's Git wrapper refuses to classify such a worktree,
and a commit prints its own words about it.
Where the repository is found by reading files,
a marker whose Git directory names no shared one is refused,
with words saying to name the checkout.

The launcher makes the checkout's `.cache` folder before it asks for the unit,
since systemd leaves a writable path that is not there out of the unit's namespace
and a tool that made that folder under the run's read-only checkout would be refused.
Where this machine's user manager does not answer,
the start is refused before it makes anything:
no worktree,
no run folder,
and words that name the question and both answers,
because a run's driver only ever runs as a unit of that manager,
so a machine without one cannot start a run at all.
The question is the very call the start makes a moment later,
`systemd-run --user --wait --collect --quiet --unit=<run name>-manager-check /bin/true`,
asked twice,
because a manager that missed one answer on a loaded machine is not a missing manager.
What runs outside the run's unit runs no branch code:
the git questions,
the environment questions,
and the question about Pi,
each a tool of this machine.

The run's worktree is read once more immediately before the launcher asks for the unit,
because a launcher of another start of the same name removes a finished worktree,
and it can do so in the moment between the first read and the unit.
When the worktree has gone after the unit ended,
the launcher says which of the two things happened,
and it reads that from what the run left rather than from the unit's status and a missing folder:
a run that ran is named with how its summary says it ended,
with what it left in its run folder and where its branch and its commits are,
and only a unit that never started is reported as a start where no run happened.
The unit's own record is not read:
the launcher asks for its unit with `--collect`,
and the manager has collected it by the time its waiter ends.
Both lines say only what is kept:
the run's branch by name and every commit on it,
and that what the worktree held uncommitted,
including the files Git ignores,
is not there any more,
because a removal takes those with the folder.

Every file the launcher reads outside the unit is read as an ordinary file and within a bound of its own:
the checkout's Git marker and the shared directory it names,
the remembered answer about Pi,
the summaries a turn cap is sized from,
before the unit exists,
and the run's summary and feed after it has ended.
`readOrdinaryFile` opens without waiting,
so a named pipe is refused rather than waited on,
and the bound is made before anything is opened,
so it covers the open and the metadata read as well as the read itself,
and stopped when the reading answers,
so nothing of it keeps the process alive after the answer is in hand;
a read that has not finished inside the bound says so instead of holding the launcher;
the unit's `RuntimeMaxSec` covers none of those reads,
since the unit exists for none of them.
What the bound cannot reach is work the kernel has already been asked for:
when it fires,
the open,
the metadata read or the read it interrupted stays the kernel's until the filesystem answers,
and nothing here waits for it any more.

Reading the checkout and its Git folders as the file system names them is bounded the same way,
by the same module and with the same reason:
those three reads happen before any unit exists,
so no unit's `RuntimeMaxSec` covers them,
and a filesystem that has stopped answering path resolution would hold the start for ever.
A folder that has not answered inside the bound refuses the start,
naming the folder and the bound,
rather than waiting for an answer that may never come.

What a run's unit is given,
as `--property=` words of `systemd-run`:

- `--property=MemoryMax=<the memory the run asked for>`,
  which is the run's `--memory`.
- `--property=MemorySwapMax=<the same value>`,
  so the unit's whole allowance is twice the memory it asked for,
  and no second number exists
  (`swapCapOf` in `src/unit-command-of-a-run.ts`).
  A memory cap with no swap cap is no cap:
  on 2026-12-08 at 13:39 two rounds' units capped at 8 GiB reached a swap peak of `90G` and `77.4G`,
  each as its unit's own closing line in the user manager's journal printed it
  (`journalctl --user --output=cat --since "2026-12-08 13:30" --until "2026-12-08 13:45"`),
  and `systemd-oomd` killed both units whole,
  each a run of more than two hours.
  The machine's own lines of that moment name a memory total of 66,219,859,968 bytes (61.7 GiB)
  and a swap total of 203,658,616,832 bytes (189.7 GiB).
  The same moment's fifteen healthy rounds' units held 0.0 to 0.3 GiB of swap each.
- `--property=OOMPolicy=continue`,
  so the kernel's kill of one process of the unit,
  a command the agent wrote that ran away,
  costs that command and not the run:
  the agent reads `Killed` and exit status 137 in its tool result,
  and writes a smaller command.
  The default,
  `stop`,
  terminates the unit's processes cleanly and loses the run
  (`OOMPolicy=` in `systemd.service(5)`).
- `--property=CPUQuota=<the run's --cpu-percent, in percent>`,
  `--property=TasksMax=<the run's --tasks>`,
  and `--property=IOWeight=10`.

The scopes the run's agent starts are cgroups of their own,
which the unit's words never reach,
so the frames tell it to give each one `MemorySwapMax` at its `MemoryMax` value
(the troubleshooting record's section "A scope a round makes caps its swap too").

No `OOMScoreAdjust=` is set:
the kernel picks the process holding the most memory,
resident and swapped,
so a command of several gibibytes is picked long before the driver or Pi.
At 13:41 that moment's unit held one `python3 -` at 7437 MiB resident and 2789 MiB swapped,
while Pi held 220 MiB and the driver's `node` 201 MiB
(`doc/troubleshooting/systemd-oomd-kills-a-whole-unit-that-swaps-past-its-memory-cap.md`).

The wait for the unit is the launcher's own:
it starts the waiter,
and asks the manager for the unit's `ActiveState` every minute,
and ends the waiter once the unit has read as not running twice in a row,
or once the run's wall clock plus fifteen minutes has passed.
It used to wait on `systemd-run --wait` alone,
and while an impostor manager held the session bus name on 2026-11-11,
sixteen launchers never heard their units end and waited about ten hours.

The line a launcher prints as it ends names what is ending,
which is the launcher,
and what the run's unit is doing at that moment,
read with `systemctl --user is-active`:
a wait that gave up while the unit was still `active` says so,
because a line that read `unit the-unit-ended with status 1`
was taken for the run's end while the run it had started was alive and working.

Nothing is made before the pool check above and six more checks pass,
the first of those being the `git` the session would run is this repository's policy wrapper,
the next being that a scratch folder may be named for the run,
the prompt file exists and can be read,
the base names a commit,
no unit of the run's name is there,
and Pi starts in this session and loads the extensions its settings name.
That last one is `pi --help` in the session's `PATH` and `HOME`:
Pi loads its extensions before it prints the help,
and exits without calling a model.
It took 1.55 to 2.90 seconds in this checkout on 2026-11-11,
with a 7.89 second outlier under load,
and 95 to 145 seconds later that evening while other agents loaded the machine.
So the answer is kept for ten minutes beside the runs,
for the same session,
`HOME` and checkout only,
and a batch asks it once instead of every launcher paying for it.
The bound is two minutes,
and what a killed question means is said in the line it prints:
a Pi that failed and printed its reason is a refusal,
a Pi this check's own bound killed is a warning and the start goes ahead,
because a loaded machine is not a broken Pi,
and a Pi a signal from outside killed is a warning that names the signal.
Only the first is a reason to refuse a run.
A session whose extension cannot be loaded is refused with Pi's own error.
On 2026-11-11 a rebuilt extension imported a workspace package the checkout had not linked,
and thirteen runs ended `pi-exited` with no turn before anyone read what Pi had printed.
A start that fails one of them prints every reason it found and exits non-zero,
with no worktree,
no run folder and no unit,
so no provider slot is spent on a run that could not have worked.
A scratch folder is one of them:
a home that is not an absolute path,
a run name holding a path separator,
and the empty run name each refuse the start there,
because a run that cannot be told which folder it writes in is a run whose work lands where its launcher's clearing never looks.
Before this,
a launcher took a slot,
made a worktree and ran an install of its own,
and only then did the driver find that its prompt file was not there.

### After the unit ends

An agent may end its turn while work it started still runs,
such as a build or a reproduction in a scope of its own,
and before 2026-11-11 this launcher called such a run finished and removed its worktree,
so a review whose reproduction was still running was never written.
Now the launcher waits for that work,
at most its own grace of `OWN_WORK_GRACE_SECONDS` (five minutes,
and never longer than the run's own wall clock),
then resumes the agent's session with a short note naming what it left running,
at most five wakes per run name.
The wait's bound is the launcher's and not the run's,
because the run is over.
On 2026-12-08 three runs of one round were each held hours,
by a lock-holding process a test of that round had left in its worktree,
during the round's first run.
The run's own wall clock was all the bound that wait had,
thirty-one hours and twenty minutes in the journal of one of them.
Two rules now decide whose work a process is.
A process that started before this run did is no work of its at all,
because a process the run never started cannot be a result it would read,
and the launcher prints one line naming it and waits for it no more,
with its number and how long it has run,
the unit or scope it is in,
and the head of its command line.
A process the run did start gets exactly one wake.
Work that ends inside the grace wakes the run once to read its result.
Work that is still running at the grace wakes it once,
with a note naming each process,
stating the seconds the launcher really waited,
and saying that this is the only wake that process gets:
the agent waits for its own work inside that turn and ends a leftover.
When a turn ends and the same process still runs,
the launch ends,
the worktree is kept and one line names the process,
so no finish of a round spends a second session on a process that has already had its say.
One run is launched more than once for one turn of its agent,
because a wake starts a launcher of its own and that launcher reads a clock of its own,
which stands after every process its run began under the launcher before it.
So a wake also writes the clock the first launcher of the run read,
beside the processes its note named.
Every later launch of the same run then classifies a process against the earlier of its own clock and that one.
A process the run started stays the run's work in every launch of it,
which is what keeps its worktree and its scratch folder when its turn ends again.
A launcher that cannot know when its run began,
which is a resumed launch whose wake wrote no record because it ran `main`'s code,
classifies against no clock at all and so reads every process as the run's own,
which keeps that worktree as well.
The record a wake writes names only the processes that wake named,
so in a chain of three launches a process woken for in the first can be woken for once more in the third,
though the number of wakes stays bounded by `WAKE_LIMIT` and nothing is removed.
A resumed run gets a folder number of its own,
so it never writes over the summary the first run wrote.
The number is dropped however it was written,
attached as `--run=5` or detached as `--run 5`,
because the resumed words are built from what the launcher's own parser read
and not from the text of the first command line,
and every other option is carried the same way,
with the value that first command line gave it.

A process counts as the run's own work only when its working folder is the run's worktree or run folder,
or when one whole path component of that folder is the run's own name.
A substring match tied five re-merge launchers to the Kimi review of the same branch,
whose worktree `pi-kimi-review-<the run's name>-round-<n>` contains that name:
they waited on another agent's work and would have resumed finished sessions.
The note carries no claim about a person:
it states what the run left running and asks it to continue,
the same way every brief this package writes carries requirements as plain statements.

When the run has ended the worktree is removed only if the run ended `idle` or on its stop file,
its HEAD is a branch,
and `git status` holds nothing.
It is never removed by force,
and every other ending keeps it and prints why.
A worktree something of the run still works in is kept too:
a removal would take the folder of a build or a reproduction the run left working,
and a wake would have nothing to return to.

### The Markdown line breaks a run left

The owner chose that the program that runs the agents repairs the Markdown an agent changed
and adds one more commit to its branch
(`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
"The program that runs the agents inserts missing line breaks").
The launcher does that step after its unit has ended,
outside the unit whose checkout the operating system holds read-only
("The unit is started with the checkout read-only" above),
and before it weighs the worktree for removal
(`src/fixing-the-line-breaks-of-a-runs-markdown.ts`,
issue 6267).

What the step does:

- A run without a worktree of its own,
  `--branch=none`,
  is left alone:
  it has no branch of its own to commit to.
  A run whose unit did not end `idle` or on its stop file is left alone too,
  and one line says which ending kept it out.
- It finds the Markdown and Rust files the branch changed among its own commits,
  against the merge base of `--base` and `HEAD`,
  so a base branch that moved while the run worked adds nothing.
  Only `.md` files,
  `.mdx` files and `.rs` files are checked:
  the linter runs `markdown/semantic-line-breaks` over Markdown and MDX files and over the doc comments of Rust files,
  which it extracts as virtual Markdown files,
  and it reads no line breaks in Actions YAML files,
  which it checks for shell rules alone.
- A file holding uncommitted changes,
  staged,
  unstaged or untracked,
  is left out and named,
  and no path outside the fixed files is ever staged or committed.
- It runs the checkout's installed linter from the worktree,
  `.cache/chromapm-bin/monochromatic-lint --fix -- <paths>`,
  bounded at 120 s.
  A status of 0 or 1 is a fixer that ran;
  a missing linter or any other status puts every file back with the bytes it held before
  and reports the failure in one line.
- For each file the fixer changed,
  it checks that only whitespace changed.
  For a Markdown or MDX file,
  it compares the words before and after,
  with every run of whitespace standing for one space.
  For a Rust file,
  it also requires every line outside comments to stand unchanged,
  with comment-only lines dropped,
  and compares the words with the comment markers a broken doc-comment line adds removed.
  A file whose words differ,
  whose Rust code line changed,
  or whose text after the fixer is not UTF-8,
  is put back with the bytes it held before and named in the line.
- The files whose bytes changed while their words stood the same are committed together as one commit on the branch,
  with the subject `style(*): insert the missing Markdown line breaks of a run`
  and a body saying `pi-shared-subagent-driver` wrote it when the run ended.
  A failed commit puts the files back and names a lock on the index when that is what stopped it.

Every failure of the step leaves the run ending as it would have without the step:
its status and its worktree are unchanged,
and the run's summary gains one line under `markdownLineBreaks`,
which the launcher also prints.
The summary is rewritten whole under a temporary name and renamed into place,
so a reader sees either the driver's record or the record with that line.
A file that cannot be read before the fixer runs is named there too,
and nothing is changed.
A run folder whose summary is absent gets none:
a run that wrote no summary is not made to look finished.

The commit sits on the run's branch before the worktree is weighed,
so a clean worktree the commit cleaned is still removed as it was before,
and a later start that continues the run finds its branch with the commit on it.
`src/fixing-the-line-breaks-of-a-runs-markdown.unit.test.ts` holds the controls,
whose linter is a stand-in written in the test file,
covering a Rust file whose doc comment is fixed and committed,
a Rust file whose fix would change code and is put back,
and a Markdown file as before.

### The package lock a run's branch owes

The launcher also reads the branch's workspace manifests against `pnpm-lock.yaml` after its unit has ended,
before the worktree is weighed for removal
(`src/the-pnpm-lock-a-finished-runs-branch-owes.ts`,
issue 6743).
It names a branch that adds a workspace package without an importer entry in the lockfile,
and a branch that changes a workspace manifest's `dependencies`,
`devDependencies` or `optionalDependencies` without changing that importer's block in the lockfile.
Only manifests whose paths match the `packages` patterns of `pnpm-workspace.yaml` are counted,
so a package under `package/test-fixture/` that is outside the workspace is left alone;
the root `package.json` is checked too,
as the lockfile's `.` importer.
A branch whose manifests and lock agree,
a run without a worktree of its own,
and a checkout with no `pnpm-workspace.yaml` all answer with no line.
Each disagreement is named in one line and written into the run's summary under `packageLock`,
with `pnpm install --lockfile-only` as the command that mends it.
A file the step cannot read and a git question that failed are named there instead of reading as a pass.
`src/the-pnpm-lock-a-finished-runs-branch-owes.unit.test.ts` holds the controls,
over fixture repositories whose git commands run the standing Git under the harness's fixture environment.

### Continuing a run whose unit was killed

A run folder outlives the run that wrote it,
and the conversation that run held is the one thing a second run can continue.
The state has two shapes.
A start reads the one that stands.

A run that ended wrote `summary.json`,
whose `sessionStats.sessionFile` names the Pi session file it kept.

A run whose unit was killed never writes that file:
the out-of-memory daemon,
a `systemctl --user stop`,
the unit's `RuntimeMaxSec` and a reboot each end the unit without the driver reaching its last step.
On 2026-12-08 at 13:39 the daemon killed two rounds' units whole,
each holding about 80 GiB of swap;
at 13:43 and 13:44 the session started each again with `sessionOf` naming the killed run,
and both starts ended with `SessionFileUnreadableError` whose cause was `ENOENT ... summary.json`,
so a conversation of more than two hours was lost.

Such a run leaves `session.json` instead,
written as soon as Pi's own `get_state` answer names the session file,
which is before the prompt and before any work a kill could take.
The path is not derived from the run folder,
because Pi names its own session file itself:
`${fileTimestamp}_${sessionId}.jsonl` inside its `sessions/` folder for the working folder,
with an identifier it draws itself
(`@earendil-works/pi-coding-agent` 1.8.0,
`dist/core/session-manager.js:735` and `:291`).
Deriving it would mean copying Pi's naming rule,
or forcing `--session` on a fresh run,
which would turn "Pi makes a session" into "Pi resumes a file that is not there".

A start reads the summary first and the record second,
and refuses in one line when neither names a session file it can hand Pi,
naming the run and both paths it looked at,
with no trace and exit status `1`.
The path one of them names must then be an ordinary file.
Pi opens a path that is not there as a session with no message in it,
with no error and a `messageCount` of zero.
So a start handing one on would silently begin a new conversation
where the reader expected the old one
(`doc/troubleshooting/pi-opens-a-session-path-that-is-not-there-as-a-new-empty-session.md`
holds Pi's own code path and the probe that shows it).

A start also refuses to continue a run whose unit still runs,
naming the unit it read,
and exits `4`,
which is what the retrying start reads as a run still going:
a second process would write the session file the first is still writing.

What a continued run keeps,
and what it drops:

- Every message the killed run's session file holds,
  which is what Pi builds its first request from.
  The file itself is left exactly as it was:
  the run masks a copy of it into its own folder as `resumed-session.jsonl`,
  and Pi resumes that copy.
- Not the folder it worked in.
  Pi works in the folder a session's first line names,
  wherever it is started,
  and ends at once when that folder is gone.
  So the copy names the resuming run's own folder,
  the first prompt tells the agent both folders,
  and the `movedFrom` field of the `session_resumed` line names the old one
  (`src/the-folder-a-resumed-session-works-in.ts`).
- Not the turn the kill landed in.
  A session file can end with an assistant message whose tool call no result answers,
  or with a line the writer had not finished.
  Pi skips a line it cannot parse.
  For the unanswered call Pi's own request builder would do the repair itself,
  by inserting a result reading `No result provided` at the next user message and at the end of the conversation
  (`@earendil-works/pi-ai` 1.8.0,
  `dist/api/transform-messages.js:138-210`,
  an installed copy that sits beside `pi-coding-agent` in the package store),
  so the cut of that message is this package's choice and not a need.
  What it buys is a transcript that ends on a whole turn by this package's own decision,
  so the continued agent makes that step again rather than being told by a result no tool produced that no result came.
  What it costs is that message's text and the calls it asked for,
  which the continued conversation does not see,
  while the killed run's own session file keeps them.
  The copy is cut at the last whole entry
  (`src/the-tail-of-a-session-a-run-resumes.ts`),
  and the run's own `feed.jsonl` says what the cut left behind,
  in the `dropped` field of its `session_resumed` line.
- Not what the kill took besides the conversation:
  a command it started,
  and the state of its worktree.
  The continued run works in a worktree of its own.
  The killed run's folder keeps its feed,
  its standard error and its inbox,
  unchanged.

### The scratch folder of a run

One run's scratch folder is `${HOME}/temp/agent/<the run's name>-scratch`,
and everything the run writes outside its worktree goes there
(`doc/rules-every-pi-brief-carries.md`,
rule `ATH`).
The owner,
on 2026-11-13:
"So the launcher gives each run one scratch folder and deletes it when the run ends,
except a `keep/` subfolder for its report,
logs and measurements;"
(`doc/decision/owner-instructions-of-2026-11-13-after-the-restart-the-cap-of-four-and-the-scratch-rules.md`).
`AGENTS.md` carries it as rule `1SF`,
and the launcher does both halves:
`makeScratchFolderOfARun`,
in `src/making-the-scratch-folder-of-a-run.ts`,
makes the folder before the unit starts,
and `clearScratchFolderOfARun`,
in `src/scratch-folder-of-a-run.ts`,
names the folder too and clears it once the run has ended.

The folder a run writes in is therefore the folder its launcher clears,
because the launcher is the process that knows which folder that is.
The launcher makes it after the start's checks pass and before the unit is started,
and hands its path to the driver as `--scratch-folder=`,
which puts one line naming it above the brief's own text in the run's first prompt:

```text
Your scratch folder for this run is <the folder>: write there everything that is not part of the
worktree, and put your report, your logs and the measurements a reader of the report needs in its
keep/ subfolder, which is what stays when the run ends.
```

Every word of the brief follows that line,
whole and unchanged,
and the feed's `scratch-folder` line names the same folder,
so a reader of a run that left a build folder behind reads where it went.
A folder that is already there is the run's own and is left as it is,
which is what a resumed run and a run of a name whose earlier attempt left a `keep/` meet,
and the launcher's line says which of the two it did:

```text
refused: scratch folder: ~/temp/agent/refused-scratch was made, and the run reads its path in its first prompt
```

The folder is made the way the run's own folder in the runs folder is,
with `mkdir` under the umask and no mode of its own,
so nothing private is kept there by the launcher,
and a run that wants a folder only its account reads sets that mode itself.
A home that is not an absolute path,
a run name holding a path separator,
or the empty run name refuses the start before a worktree,
a run folder or a unit is made,
with the sentence `scratchFolderOfARun` answers,
so the folder a run writes in is never one no folder may be named for.

The launcher clears it,
and not `remove-finished-worktrees`:
the launcher is the process that started the run,
and it is still there when the run's unit ends,
so the folder goes at the run's end rather than at the next sweep a coordinator runs by hand.
A run no sweep ever reached is what left 346 folders under `~/temp/agent` (issue 6618),
and the daily expiry of `~/temp` took each folder's `keep/` with the rest.
The readings that command makes about a run's own work are made here too,
so a folder some process still works in is left whole by this step,
exactly as the worktree of such a run is left by that command.
That command clears no scratch folder itself,
and this change leaves it that way:
what is to become of a folder whose launcher was killed before its unit ended is a choice of its own,
and it waits for the owner.

What is removed,
and what stays:

- Everything the run left beside `keep/` goes once these hold:
  the unit has ended,
  the run was not resumed,
  none of the run's own work still runs,
  no process works in the folder,
  and no newer run of the same name has taken a run folder since this one ended.
  A resumed run and a fix run each take a folder number of their own,
  so the newest folder of the name says whether the scratch folder is still this run's.
- `keep/` stays exactly as it is,
  with everything in it,
  nested folders included.
  That is where a run puts its report,
  its logs,
  and the measurements a reader needs,
  so a resumed run finds them,
  and so does a reader while the folder is still there.
- An entry whose name merely starts with `keep` goes:
  only the entry named exactly `keep` is kept.
- A file beside `keep/` that the run's `keep/report.md` names by its path relative to the scratch folder
  is moved into `keep/` at that same path before anything beside it goes,
  and the line counts the files it kept that way and says what became of every path the report names.
  The report is the one file this step reads,
  a bare file name is no path relative to the folder,
  and neither is the worktree path a report also cites,
  so neither is moved or named in the line.
  The move is a rename inside the folder's own filesystem,
  it never writes over the file `keep/` already holds at that path,
  and a path that is a folder,
  a symbolic link,
  or not there is left as it is and said in one sentence of its own.
  A link is never followed,
  neither at the named path nor in a folder above it,
  so nothing outside the run's own folder is ever moved.
  On 2026-12-07 a run's `keep/report.md` cited two check logs under `logs/`,
  the clearing took `logs/` with the rest,
  and the round's merge owner held the round for want of a check log the report promised.
- The folder itself goes when it holds no `keep/`,
  so a run that left nothing worth keeping leaves no folder behind at all.
- An entry the operating system will not remove is tried once more
  after the owner bits of the folders inside it are given back:
  a container build leaves its mount folder as a folder of mode `0o100`,
  which holds no read of what is inside it,
  so a removal cannot list it,
  `rm -r` over the folder answers `Permission denied`,
  and so does the removal this launcher makes,
  with `EACCES: permission denied, scandir`.
  Issue 6331 holds the capture.
  `doc/troubleshooting/a-container-build-leaves-a-folder-no-removal-can-enter.md` says what was done about it.
  Every owner bit the folder lacks is added to the mode it already carries,
  and only where this account owns the folder,
  on the filesystem the run's folder is on.
  Nothing is granted to the group or to another account,
  no symbolic link is ever followed,
  and the run's scratch folder is given the same bits first,
  so a scratch folder a run left of mode `0o500` or `0o000` is cleared too.
  The line says which folders were given their bits back,
  with the mode before and after when one folder was.
- A scratch folder that is a symbolic link is kept and never followed,
  and a symbolic link inside the folder is removed as the link it is:
  what it named is not touched.
  That holds while nothing swaps the entry in the moment between the reading and the removal,
  which is the same limit the folder a run's Pi writes into states:
  Node has no call that removes an entry relative to an open folder.
- A path under the folder's name that is not a folder is kept,
  because what it names is not this run's to remove.
- A home directory that is not an absolute path,
  a run name holding a path separator,
  or the empty run name refuses the step before anything is read or deleted,
  and the line it prints says which of them it was.

Every other answer leaves the folder whole,
or says exactly which entries stayed,
and prints why:
the launcher's wait for the unit gave up while the unit may still run,
the run's own work still runs,
a process still works in the folder,
a newer run of the same name has started since this one ended,
the path is a link or is not a folder,
the folder could not be read at all,
or the folder itself would not be removed once its entries went.
An entry the operating system refuses to remove is reported with all three of these:
which entry stayed,
what was tried of it,
and the exact command that removes it,
with the path as one shell word so a copied command names the path the line named and no other.
The count of entries that went comes first,
so a line never reports a folder as removed when it stayed.
None of them fails the launch:
the run ended the way its unit ended.
A run that is resumed is the one case where the folder is not cleared,
and only because the launcher of the resumed run clears it when that launch ends.

Two states of a folder are left to a person,
because their modes are not this launcher's to give back:
a folder this account does not own,
and a folder on another filesystem,
which a mount put inside the run's own folder.
Such a folder keeps its mode,
and the line names it with whose folder it is,
or that nothing of it was touched,
together with the command that removes it.
That command needs the account that owns the folder:

```sh
chmod --recursive u+rwX -- '<the folder>'
rm --recursive --force -- '<the folder>'
```

A folder whose mode the operating system refuses to change is left as it is,
and the line names the mode it kept and what was answered.
A folder the launcher may not read at all is kept whole,
with what the operating system answered.
Its bits are not given back either when it is not the run's own folder:
the folder that holds every run's scratch belongs to no run,
so a mode taken away from it stays in the line for a coordinator,
who gives it back with `chmod u+rwx` on that one folder.

A launcher killed before its unit ends clears nothing,
so that run's scratch folder stays whole until `~/temp` expires it,
a day after its last write.
A run started without this launcher,
such as one started by hand with `drive-pi-subagent`,
neither makes nor clears one:
both are the launcher's steps,
and the driver it is started with is handed no `--scratch-folder`,
so its first prompt is the brief's text exactly as it stood.

### `retry-pi-run-start-until-a-pool-has-room`

`--deadline-seconds` and `--period-seconds`,
then the pool gate's words.
A `--` between them is optional:
the command reads its own two options wherever they stand,
because a task run of it lost its second `--` before the script saw it,
so the task could not be used as its own usage line said.
It ends when the gate starts the run,
when the gate answers something other than "no slot",
or at its deadline,
when it prints `no slot freed before the deadline:` and what it was asked for.

Every ask that finds no slot prints a `WAITING:` line as it happens,
which names the run,
the pool it asks for,
both ends of the wait,
and the gate's own counts,
so the number and the limit of every pool on that line are the gate's answer rather than a second count.
It goes on standard output,
which is the batch's output file when a batch started this command.
Before this the command printed nothing until it gave up:
on 2026-11-12 two reviews of finished branches waited behind four running reviews
while the launcher's output file was empty,
and the only sign was a `node` process without children in the launcher's unit.
A wait that prints nothing is a defect.

### `start-pi-runs-from-a-batch-list`

`--batch-file`,
`--runs-folder`,
and `--deadline-seconds`,
which is two hours by default.
The file holds a JSON array of entries,
each with `name` and `branch` required.
An entry may also name `prompt`,
`cpuPercent` (a percentage of one processor,
so `200` is two processors),
`memory`,
`tasks`,
`wall`,
`noEnforceTaskTimeLimit`,
`run`,
`sessionOf`,
`session`,
`provider`,
`model` and `base`,
which is the commit or branch the run's new branch starts at
(`main` when the entry names none,
and never used when the run's branch already exists).
An entry that names a field this command does not read refuses the whole list,
with a message naming the field and the entry,
so a field is never dropped silently.
An entry that names none of `cpuPercent`,
`memory`,
`tasks` and `wall` gets the shared defaults in `src/run-settings-of-one-run.ts`.
An entry whose `wall` is above the time one task has to fit in refuses the whole list
unless its entry sets `noEnforceTaskTimeLimit` to `true`,
which is for one task nobody can split.
An entry whose `cpuPercent` is below `25` refuses the whole list before any entry starts,
with the same refusal the launcher gives,
so a batch list that can only fail is never started.
An entry naming the old field `cpu` refuses the whole list before any entry starts,
with a sentence naming `cpuPercent` and `--cpu-percent`,
the unit,
and the value the entry gave.
`rewrite-batch-lists-from-cpu-to-cpu-percent` moves queued lists from `cpu` to `cpuPercent`.
A `prompt` that is not a path is read under the runs folder,
and an entry with none reads `<name>-prompt.md` there.
A `sessionOf` names the run folder whose session this entry continues,
by the folder's own name,
or by its path inside the runs folder,
and the two name the same folder.
The run it names may have ended or had its unit killed before it ended;
the gate's `--session-of` section says what a start reads to continue either one.
Any other value is refused in one line naming the entry,
the value and those two forms,
and that entry's line carries the refusal,
so an entry whose `sessionOf` names no run folder starts nothing.
Entries start twenty seconds apart,
and the command prints one line per entry once every run it started has ended.
What each entry's start says while it waits,
such as the `WAITING:` line above,
reaches the batch's own standard output as it arrives,
which is the file `start-a-batch-in-its-own-unit` sends it to,
so a coordinator watching that file sees which run waits and why.
That line names the run and the reason it failed by,
which is the error's own message,
never the line a stack happens to end with:
Node ends an uncaught error with `Node.js v26.13.0`,
and for all ten starts of 2026-11-11 that was the whole of what the batch printed.
The whole of what a failed start printed is appended to `<runs-folder>/<name>-start-failure.log`,
and the line names that file.
It is written as soon as that entry's start ends,
while the batch's other entries are still starting or running,
so the session's watcher reads the failed start's reason from the file without waiting for the whole batch to end
(issue 6785:
one start of a batch failed on 2026-11-30 while the batch's other entries ran for hours,
and the watcher read the round as not yet started until the batch ended).
The command exits 0 only when every entry started:
when one entry's start ended non-zero,
or could not be started at all,
it prints how many of how many failed and which they were,
and exits 1.
Before this it exited 0 whatever happened,
so a unit that ran a batch,
or a coordinator reading that unit's status,
could not tell ten started runs from ten refusals.

### `rewrite-batch-lists-from-cpu-to-cpu-percent`

`--batch-file=<file>` rewrites one batch list,
or `--runs-folder=<folder>` rewrites every batch list under a folder.
Each entry's old `cpu` field becomes `cpuPercent` in the same place,
and each changed file is replaced whole by a rename.
One line is printed per file changed,
and one per file left with why:
no `cpu` field,
a file naming both `cpu` and `cpuPercent`,
invalid JSON,
or a file that is not a JSON array of objects.
A file that is left is never changed.
The command reads no batch list before the caller names one source,
and it refuses a command line naming both sources or neither.

### `start-a-batch-in-its-own-unit`

`--batch-file`,
`--deadline-seconds`,
and `--output-file`.

A batch ran as a background shell of the process that asked for it until 2026-11-11,
when that process was restarted,
about fifty launchers ended with it while every agent kept running in its own `pi-*` unit,
and the launchers' after-run steps were lost.
This command starts `start-pi-runs-from-a-batch-list` as a systemd user unit of its own,
named `launch-<the list's name>` and never `pi-*`,
because the slot count reads every `pi-*` unit as a run.
Its caps are the batch's own:
four processors,
16G of memory and 4096 tasks,
since the launchers only make worktrees and wait while the agents work in units of theirs,
its swap capped at that same 16G,
and its `RuntimeMaxSec` is two days,
which bounds the longest run,
a flex pool's doubled wall clock and the wakes that may resume it.
Its `OOMPolicy=continue` keeps the batch going when the kernel kills one launcher for memory:
that entry is reported as failed and the rest of the list still starts.
Both streams go to the list's own name and `.out` beside it,
and nowhere else,
because a unit has no terminal.
Before it starts that unit,
the command brings this package's own built files up to the commit of the checkout it was run in,
which is the entry a resume loop reaches this package by
("The driver's own built files,
rebuilt before a batch starts").
A build that failed starts no unit:
the command prints the line that names the build and what mends it and ends `1`,
and the batch list is left exactly as it was.

## Held batches, and the tools that start, hold and wait for rounds

Eight tools of the coordinating session's scratch folder became commands of this package on 2026-12-02,
because the day-old cleaner under `~/temp/agent` removed some of them under running work (`gh issue view 6893`):
between 05:20:55 and 05:25:55 on 2026-12-02 the batch launcher was taken away,
eleven batches were logged as starting and started nothing,
and the starter's own filter on the launcher's output kept only three kinds of line,
so the launcher's `No such file or directory` reached no log.
A state a real run met gets a fix with a control (`AGENTS.md`,
rule `SZ1`),
and the controls are the ones this section names.

A held batch is a batch list the session has written and wants started later:
when the writer pool has room,
or when the rounds whose files it touches have merged.
The queue is a folder of files,
one per held batch,
named `<order>-<the batch list's name>`,
whose content is the batch list's name,
which is the batch's own name:
a list is `batch-of-<the day it was written on>-<the batch>.json`,
and the day says only when the list was written.
The launcher finds a list by the batch name a held file carries,
whatever day the list's own name holds,
and it matches that name whole,
so the batch `round` never finds the list of `a-round`.
A file is written under a dotted name and renamed into place,
so a pass never reads half a name,
and a started batch's file moves to the folder of started batches.
The order is read as a number:
a pass that sorted the names as text took `100-...` before `98-...` and `99-...`,
which is what the queue held on 2026-12-02.
Beside a held file a pass keeps two dotted files of its own,
which a reader of the queue skips:
one says that a pass is starting that entry,
and one counts the starts of it that have failed.

### `start-held-batches-at-the-writers-pace`

`--waiting-folder`,
`--started-folder`,
`--gate`,
`--launcher`,
`--runs-folder`,
`--checkout-folder`,
`--resume-log`,
`--resume-unit`,
`--ceiling-rounds`,
`--pass-seconds`,
`--passes`,
`--launcher-seconds`,
and `--deadline-seconds`.

One pass:
it reads the queue,
asks the gate whether a held batch may start this pass,
and starts that many held batches through the launcher,
moving each started batch's file from the waiting folder to the folder of started batches.
Before it starts each held file it takes,
the pass brings this package's own built files up to the checkout's commit,
because the launcher it hands the batch to and the commands the batch's rounds run are built files a merge does not rebuild
("The driver's own built files,
rebuilt before a batch starts").
A build that failed stops the pass with one line naming it,
and every held file stays where it is for the pass after this one.
A pass starts up to four held batches while fewer than 25 rounds run,
and one otherwise.
Those two numbers are the session's own,
from the script this replaces:
with one provider answering on 2026-12-01,
about 33 rounds ran without a run being ended for want of room,
and with seven rounds running and seven batches held,
one a pass kept ready work waiting half an hour for no reason.
The machine-wide count is no gate here:
where work runs follows `AGENTS.md` rule `LXO`.
The gate it asks bounds what the writer pool admits:
a pass starts no held batch while the rounds running reach the ceiling,
which is 20 unless a session sets `--ceiling-rounds` otherwise,
and the launcher keeps its own machine-wide question.
`--ceiling-rounds` is the count of rounds running at which the gate refuses a held batch,
which a session sets with that option:
this pass hands the value it was given to its gate unchanged on every question it asks,
so a session that raises the ceiling to measure it writes the count once,
on this pass's own command line.
A pass given none hands nothing,
which leaves the gate's own default standing,
and no count of the ceiling is typed in this pass.

A start that fails ends its batch with one line naming it as not started and why,
the batch's file stays in the waiting folder with the count of that entry's failed starts beside it,
and this same pass goes on to the entry behind it:

```text
2026-12-02T09:00:00-05:00 starting the held batch a-round (the pool cut 0 run(s) in the last 15 minutes; ...)
2026-12-02T09:00:30-05:00 NOT STARTED: a-round (Error: Cannot find module '/pkg/src/start-batches-in-turn-and-say-which-rounds-did-not-start.ts'); its file 98-a-round stays in the waiting folder (3 failed starts)
```

The reason is the launcher's own `FAILED TO START:` line when it printed one,
then the first line that names an error,
then the last line that stands on its own:
Node ends an uncaught error with its own version and a code frame,
so neither the last line of a stack nor a lone closing brace is ever given as the reason.
A gate that could not answer is no gate:
the pass holds the whole queue and says what the gate did,
because a gate's silence is the one state a pass may never read as `yes`.

The launcher is bounded by `--launcher-seconds`,
which is 3,000 seconds:
the launcher's own wait for its batch's rounds to start,
which is forty minutes (its `--start-deadline-seconds`),
and ten minutes beside it for its wait for room and its looks at the machine.
A launcher that bound ends is named in one line,
its file stays where it is,
and no count of a failed start is written beside it:

```text
2026-12-04T18:00:13-05:00 the launcher for a-round was still running after 3000 seconds, so this pass ended it; the batch may be starting, and its file 98-a-round stays in the waiting folder, with no count of a failed start beside it
```

A launcher this pass ended says nothing about its batch:
it may have started the batch and be waiting for its rounds,
as the launcher of 2026-12-04 had when the thirty seconds a question of the machine gets ended it.
A count of a failed start beside that entry would be a count of the pass's own bound.
The pass that follows starts the same batch again,
and its launcher finds the batch's unit up,
says so and ends `0`,
which is what moves the file then.

A start that failed takes none of the pace a pass is held to,
so the entry behind the failing one is started by that same pass,
and a pass ends when it has started as many batches as its pace allows or has tried every entry once.
The harm a failing entry did before this was the entries waiting behind it:
the filling unit started nothing from 04:00:14 to 08:40:02 on 2026-11-14,
108 starts failed at that one first entry,
and the machine ran no agent for two hours and forty minutes with fifty-seven entries standing
(`gh issue view 6425`).
The determination of 2026-12-04 is that no count sets an entry aside
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The session's determination of 2026-12-04T10:10:34-05:00:
a failed start never makes the entries behind it wait"):
an entry whose start failed keeps its file,
its place in the queue and the count of its failed starts,
and every pass tries it again and names it with the reason its launcher gave.
What that gives up is an entry whose start can never succeed:
it is tried on every pass,
and named each time,
until someone mends or removes it.

The count beside a held file names the file,
the batch,
the reason the launcher gave last and how many starts have failed,
so it is the whole of what a person needs to decide what to do about that entry,
and a batch that starts leaves no count behind it.

Two passes given one waiting folder read the same queue,
and until this claim nothing between the listing and the rename of a started batch's file held a held file against another pass:
both passes took the same head,
the second start was refused by the pool gate as `ALREADY RUNNING`,
and the second pass's rename of a file the first had moved failed.
So a pass claims a held file before it starts it,
in a dotted file beside it which a reader of the queue skips,
made by the one call the file system lets name a path once,
which is the project's rule on concurrency
(`AGENTS.md`,
rule `NLK`),
and it leaves one owner per item and no lock.
That claim names the process that holds it and the tick the kernel started that process at,
so a pass that meets a claim can tell a working holder from one that ended without finishing:

```text
the held file 98-a-round is claimed by the process 4194305, which is still running, so nothing is started for it this pass
```

A claim whose holder has gone is taken again,
in one line that says so,
which is the recorded adoption for the queue of runs
(`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`):

```text
the claim on the held file 98-a-round named the process 4194305, which is gone, so this pass took it again
```

The holder's start tick is what tells it from a later process the kernel gave the same number.
Two passes that meet the same dead claim at the same instant can both take it,
because the take-over removes the claim and then links a new one,
and the pool gate then refuses the second start as already running.
The claim never moves the held file,
so a pass killed between its claim and the launcher's return leaves the entry startable by the next pass,
which says the holder is gone and starts that batch.
A claim a pass cannot read is not one it takes,
and the line names the file and why,
because two passes starting one entry is the harm the claim is for and one entry waiting a pass longer is not:

```text
the claim on the held file 98-a-round (/w/.98-a-round.claim) could not be read (its content names no process number and start tick), so nothing is started for it: a claim this pass cannot read is not one it may take
```

An entry waiting on a claim like that one,
or on a claim whose holder this pass cannot look at,
costs the pass none of its pace either,
so it is that entry which waits and only that entry:
the entries behind it are started by the same pass,
and every pass prints the line naming the file and why.

`--pass-seconds` is 300,
which is the unit's own five-minute timetable,
and `--passes` is `0`,
which is as many passes as `--deadline-seconds` allows;
`--deadline-seconds` is 86,400,
the longest a batch's own unit may last.
A run the caller counted with `--passes` ends when its last pass has ended and waits for nothing after it,
so a caller that asks for one pass has the command's own exit to read at once;
the unit's run names no count and is unchanged:
it makes a pass every `--pass-seconds` until its deadline.
Nothing here waits for ever:
a command that waits for ever never answers.
This command starts the launcher,
never a copy of itself:
a copy of it refuses at its first line when the environment says one started it (`AGENTS.md`,
rule `SPG`),
and the variable is `MONOCHROMATIC_ROUND_TOOL_STARTED_BY`.

It prints one line per held batch it starts,
one for each that did not start,
one for a launcher its own bound ended,
and one line per pass that holds the queue:

```text
2026-12-02T09:05:00-05:00 holding 3 batch(es), first 98-a-round (the pool cut 2 run(s) in the last 15 minutes; ...)
```

### `start-each-waiting-brief-the-moment-a-place-frees`

Unapproved and non-final:
written and tested on 2026-12-18;
the scratch script and the unit that runs it stay in place until the coordinating session switches over after the merge.

`--folder`,
`--launcher`,
`--deadline-seconds`,
`--period-seconds`,
and `--arcstats-file`.

It starts each waiting brief of a folder's queue as soon as it is queued,
with no agent count:
a loaded computer holds back no start of an agent,
only heavy commands here (`AGENTS.md` rules `LXO` and `SNB`).
Each start stands for itself so a slow start holds up no other.
It is the scratch script `fill-each-place.py` as a command of this package,
so the day-old cleaner of `~/temp/agent` cannot remove it mid-session.
The batch pass (`start-held-batches-at-the-writers-pace`) made eight briefs wait
behind one worktree that took seven minutes to copy;
here each brief is handed to its launcher and the next brief is looked at while that start goes on.

`--folder` is the state folder,
`--launcher` is the program that starts one waiting brief,
and `--deadline-seconds` is how long the command runs.
`--period-seconds` is 5 when no caller names one,
and `--arcstats-file` is `/proc/spl/kstat/zfs/arcstats` when no caller names one.
The files are the scratch script's own,
in `--folder`:
`queue.txt` holds one brief folder per line in start order,
and `started.txt` gets each folder's line appended when its start begins.
A `level.txt` left in the folder is ignored;
no level is read.
Each start's output is kept in `start-of-<name>.log` in that folder,
where the name is the brief folder's last part.
The command reads `queue.txt` on every look,
so a session changes the queue while it runs.

On each look it:

- completes every start that ended,
  printing `started <name> | after <n> s, <n> other starts going` or
  `NOT STARTED <name> | after <n> s, <n> other starts going <reason>`;
- reads the latest of six ZFS cache target readings from `--arcstats-file`;
- holds the queue,
  printing `memory is short: ZFS gives its file cache away, <n> briefs wait`,
  while the smallest reading leaves less than 4 GiB plus 2 GiB for each start in flight;
- holds it,
  printing `4 starts going, <n> briefs wait`,
  while four starts are going;
- otherwise takes the head of the queue,
  removes its line from `queue.txt` under a `.new` name renamed into place,
  appends it to `started.txt`,
  writes an empty log for it and starts the launcher with the folder and 1800 seconds,
  printing `starting <name> | cache target <n> GiB`;
- prints `the queue is empty` once when no brief waits and no start is going.

A failed start is told apart and named with its reason:
a nonzero launcher status,
a launcher that could not run,
a start this command ended at its own bound,
or a waiting-brief starter output line holding `agent started   -1.0`.
The reason is the launcher's own `FAILED TO START:` line when it printed one,
then that failed-agent line,
then `reasonInAFailedLauncher`'s reading of the output.
The folder's line stays in `started.txt`,
as the scratch script left it.

The launcher is a Node file,
or a `.py` file run with `python3 -I` as the scratch `start-a-batch.py` is,
and it is started with `startOneHeldBatch` and `reasonInAFailedLauncher` from `a-pass-of-held-batches.ts`.
No agent listing is read.
The recursion guard refuses a copy started by itself.
The scratch script and the unit that runs it are unchanged until the coordinating session switches:
its command line changes only the command it runs,
naming the state folder and the launcher the scratch script held as constants.

### `start-batches-in-turn-and-say-which-rounds-did-not-start`

`--batch`,
`--runs-folder`,
`--most-rounds-at-once`,
`--wait-deadline-seconds`,
`--period-seconds`,
and `--start-deadline-seconds`.

Each `--batch` names a batch,
and the list is found by that name among the runs folder's entries,
whatever day the list's name holds:
the day is read from the name and never typed into the command.
A name that no list carries is refused in the line this command already printed for a list that is not there,
and a name that two lists carry is refused with both lists named,
because one batch name names one list and a round started from the wrong list is worse than one not started.
The launcher checks each batch in order.
If the batch alone exceeds `--most-rounds-at-once`,
it refuses that batch before counting running processes or waiting for room.
The launcher checks the remaining batches and exits with status `1`.
Split that batch or set the cap high enough for all its rounds.
A batch exactly at the cap can start when no other rounds or worktree adds are running.

For a batch that fits,
it waits until no `git worktree add` is in flight
and until the running rounds plus the batch fit the cap,
for at most `--wait-deadline-seconds`:
a wait that reaches its deadline refuses to start the batch,
prints the line below naming the batch that remains unstarted and what the wait last saw,
and ends `1` without starting the batch or reporting any round as started,
starts the batch through `start-a-batch-in-its-own-unit`,
then waits,
for at most forty minutes,
until every round it names has started or has failed to start,
and prints which.
A round has started when its unit is active,
or when it has one more run folder than it had before the start and no failure log was written since this start began:
a failed start recorded for this attempt is evidence of failure that folder growth alone cannot override,
while an active unit stays started and a failure log written before this start began is no evidence about it.
An earlier shape took any run folder as a start,
so a round resumed from a finished run,
whose first folder already stood,
read as started when its start had failed,
and a failed start that allocated its run folder before it failed read as started too.
A start that failed leaves `<name>-start-failure.log`,
and one written after this start began counts as this start's.

It prints:

```text
2026-12-02T09:00:30-05:00 starting a-batch (2 rounds; 4 running)
2026-12-02T09:00:31-05:00 the start of a-batch ended with status 0
2026-12-02T09:02:00-05:00 FAILED TO START: b-round (see b-round-start-failure.log)
2026-12-02T09:02:00-05:00 a-batch: 0 of 2 rounds not yet started, 1 failed to start; 5 rounds running
```

The command's own status says whether each batch's unit is up,
which is what its caller reads for "started".
`start-a-batch-in-its-own-unit` waits for the unit's start-up to be over,
so a status of `0` is the manager's word that the unit came up.
A batch whose unit was up already is a batch that started too,
because the manager names a unit once.
A start whose command answered anything else asks the manager what that unit is doing,
prints its state and the file the unit writes its own reason in,
and does not wait for rounds of a batch that is not up:

```text
2026-12-04T09:00:31-05:00 the start of a-batch ended with status 1; its unit launch-batch-of-2026-11-29-a-batch.service is active, so the batch is already running and this start started nothing
2026-12-04T09:00:31-05:00 the start of a-batch ended with status 1; its unit launch-batch-of-2026-11-29-a-batch.service is failed, so the batch did not start, and the unit's own reason is in /runs/batch-of-2026-11-29-a-batch.out
```

When the wait for room reaches `--wait-deadline-seconds`,
the batch is not started,
no round is looked at or reported as started,
and the command ends `1`:

```text
2026-12-02T09:00:30-05:00 a-batch was not started: --wait-deadline-seconds=86400 expired while waiting for room (worktree adds in flight: 1, rounds running: 5, room for 62); its 2 rounds did not start
```

The command ends `1` when a batch's unit is not `active` or `activating` after its start,
or when the wait for room reached `--wait-deadline-seconds` before a start,
and `0` otherwise,
so a caller that keeps a batch's file until the batch has started is never told `0` of a batch that started nothing.

`--most-rounds-at-once` is 64,
which the session's own script carried and cited to `doc/handover/agents-at-once-on-this-machine.md`;
that page's section "The cap now" sets no machine-wide count (each provider pool's measured limit is what bounds the runs,
where work runs follows `AGENTS.md` rule `LXO`,
and no run waits for a disk cap),
so 64 is the session's own setting with no measurement on record,
kept because it is what the queue was started under.
A caller names its own,
which is what this round's own task means by a starter that reads no number of its own for the cap.
`--wait-deadline-seconds` is 86,400,
which bounds the wait for room before each batch in turn starts:
a ready batch,
with no worktree add in flight and room inside the cap,
starts without waiting,
and a wait that reaches the deadline refuses to start that batch and ends `1`.
A caller that bounds the whole launcher,
such as the pass's `--launcher-seconds` (3,000 seconds) or a unit's `RuntimeMaxSec`,
still bounds the command too.
`--period-seconds` is 11,
which is the session's own pause;
the count of worktree adds is read again after forty-one seconds,
which is three of them.
`--start-deadline-seconds` is 2,400,
forty minutes,
which is the session's own bound:
a batch of one round started within a minute in the log of 2026-12-01 and 2026-12-02,
and the longest a launcher's queueing took was about five.

The batch's unit is started by this package's own command,
which is found beside this one,
so no path of the session's is written into this command.

### `say-whether-a-held-batch-may-start-this-pass`

`--resume-log`,
`--resume-unit`,
`--runs-folder`,
`--window-seconds`,
`--line-age-seconds`,
and `--ceiling-rounds`.

It prints `yes` or `no`,
then one line that says why:

```text
no
the pool cut 2 run(s) in the last 15 minutes; the resume loop's last pass kept 1 of 3 cut round(s); 20 round(s) are running and the ceiling is 20; the resume loop is active
```

A batch may start only when the pool has cut no run in the last quarter of an hour,
the resume loop left no cut round waiting in its last pass,
and the resume loop's unit is active.
It also refuses a held batch while the rounds running reach the ceiling,
and its one line names the count it read and the ceiling it applied.
The ceiling is the session's own rather than a count this package measured,
and two records of the collapse of 2026-12-02 say where 20 comes from.
`doc/handover/questions-for-the-owner.md`,
in its entry of 2026-12-02T21:23:30-05:00:

> on 2026-12-02 41 runs ended on that state,
> 19 of them within three minutes,
> which left four rounds running of twenty-five

And the session's own change that hour,
in the record of the virtual writer
(`doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md`),
section "What a day of rounds showed on 2026-12-02,
measured at 2026-12-02T21:23:30-05:00":

> its loop that starts cut rounds again now starts none in the five minutes after a cut,
> then up to six a pass,
> and never past twenty rounds running,
> where it had started none for a quarter of an hour and then two a pass

The starter of held batches asks this gate,
and the ceiling bounds what the writer pool admits,
while the launcher the pass starts a batch through keeps its own machine-wide question.
That record also says `neither it nor the starter of held batches goes past twenty rounds running`,
of its own tools
(`doc/handover/cli-git-rust-implementation.md`,
the entry of 2026-12-02T21:23:30-05:00),
and no record of this repository measures the count:
a session sets it from the unit's command line rather than this package inventing one.
The two texts a cut is counted by are the producers' own:
`no eligible writer-pool member`,
which is how a virtual writer whose every member is held ends a run (`doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md`),
and `concurrent flex request limit`,
which is a flex pool's own refusal in the provider's 429 body.
`--window-seconds` is 900,
the resume loop's own window,
`--line-age-seconds` is 420,
which is a pass of the resume loop plus the room a loaded host adds,
and `--ceiling-rounds` is 20,
the count the record of 2026-12-02 states.

A log it cannot read is silence,
not a refusal and not a permission:
the answer is then `no` unless the unit and the window say otherwise,
and the line says the loop wrote no line about a cut round.
A count of the rounds running it cannot read is no `yes` either:
the line says what the service manager answered,
and the manager's silence is never read as no rounds running.

### `how-many-cut-rounds-to-resume-this-pass`

`--runs-folder`,
`--window-seconds`,
`--ceiling-rounds`,
`--step`,
and `--batch-file`.

It prints how many of the cut rounds one pass of the loop that starts cut rounds again may start,
then one line that says why,
and,
given a batch list,
a third line about what the list holds now:

```text
1
the pool cut 0 run(s) in the last 5 minutes; 19 round(s) are running against a ceiling of 20 and a step of 6; this pass starts at most 1
```

A run the pool cut inside the window is the five minutes after a cut,
and those must pass before any cut round starts again,
so a cut inside the window answers `0`.
Otherwise the answer is the smaller of the step and the room the ceiling leaves,
which is the ceiling minus the rounds running,
and never below zero.

The cuts are the ones the gate counts,
by the same two texts and over the same summaries:
`CUT_TEXTS` and `summariesInWindow` in `whether-a-held-batch-may-start-this-pass.ts`.
The rounds running are counted by `roundsGoingOf` from the listing the service manager gives,
so neither question is read a second way here.
A count of the rounds running this command cannot read is no answer at all:
its one line says what the manager answered,
it prints no number,
and it exits non-zero.

Each number is an option,
and each is the one the record of 2026-12-02 states:

- `--window-seconds` is 300,
  which is one pass of the loop and longer than the two-minute hold the provider gave that day.
  The record:
  "In 23 runs the window that ended first was two minutes off,
  against the 60,000 ms Pi's retry waits,
  so the request was not waited for at all"
  (`doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md`,
  section "What a day of rounds showed on 2026-12-02,
  measured at 2026-12-02T21:23:30-05:00").
- `--ceiling-rounds` is 20,
  which this command reads from the gate's own constant (`CEILING_ROUNDS`),
  so one number in this package owns it rather than two.
  The handover entry of 2026-12-02T21:23:30-05:00
  (`doc/handover/cli-git-rust-implementation.md`) states it with the step:

  > the resume loop starts none in the five minutes after a cut,
  > then up to six a pass,
  > and neither it nor the starter of held batches goes past twenty rounds running

- `--step` is 6.
  The record of the same section states both the step and the ceiling:

  > its loop that starts cut rounds again now starts none in the five minutes after a cut,
  > then up to six a pass,
  > and never past twenty rounds running,
  > where it had started none for a quarter of an hour and then two a pass

The six and the ceiling await a measurement under the plugin's wait.
Commit `afcd6680dc` (2026-12-02T23:21:06-05:00) changed the premise:
a request now waits out a short window instead of ending its run,
so a cut inside the window means something other than what it meant on 2026-12-02,
and the six and the ceiling were read under the older behaviour
(that record's section "What changed on 2026-12-02T23:21:06-05:00:
the waiting is a budget,
and it is waited again").
A session measures them again under the plugin's wait;
this package does not,
because a measurement of the pool takes many rounds and provider requests.

Given `--batch-file`,
the command keeps the list to the answer:
those of its rounds that have waited longest,
where a round's wait is the moment of its newest finished run,
and a round with no finished run has waited since the beginning.
The file is written whole under a dotted name and renamed into place,
so a launcher never reads half a list.
A pass that may start none keeps the whole list:
the list is the queue the pass after it starts,
and the answer alone tells a launcher to start none.
A list that cannot be read,
or that is no list of entries,
is one line naming the file and why,
and a non-zero status with no number:
nothing of the file is written before the whole of it is known.

### `name-held-batches-the-pool-refuses-past-one-pass`

`--waiting-folder`,
`--gate`,
`--runs-folder`,
`--held-seconds`,
`--bound-seconds`,
`--period-seconds`,
`--resume-log`,
and `--resume-unit`.

The owner set this on 2026-12-01:
a held batch is a candidate to be handed to a writer the Pi pools do not answer for only when Pi's pool refuses it,
never because a pass was full,
so a batch the gate would allow starts on Pi at the starter's next pass.
It waits,
bounded,
and names every held batch that has waited more than one pass and that the gate refuses:

```text
OVERFLOW CANDIDATE: 98-a-round has waited 620 seconds, and the pool refuses it: the pool cut 2 run(s) in the last 15 minutes; the resume loop is active
```

`--held-seconds` is 400,
which is one pass of the starter and the time a pass of four starts took on 2026-12-01 (21:02:14 to 21:06:26,
a little over four minutes for four batches),
rounded to 400.
`--bound-seconds` is 3,600,
and `--period-seconds` is 20,
the session's own pause.
A gate that cannot answer stops this command with a line:
naming a batch a candidate on a gate's silence is how a batch is handed to another writer for no reason.

### `next-free-machine-prefix`

`--series`,
`--runs-folder`,
`--checkout-folder`,
and `--also-used`,
which a caller repeats for each prefix it names.

A machine a wrapper round rents carries the prefix the session gave the round,
and the project's rule for its name is the one every brief carries
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`):

> Give every machine a name no round has used before:
> a label that is gone when a branch is merged can stand again,
> if a round gives a machine a name another round used before,
> and six whole listings reached `main` on 2026-11-30 that way,
> each passing a scan whose listing of live machines was empty at that moment.

The sentence above is copied from that file,
where it stands in the rule about a branch that rented a machine being scanned,
and about the order a machine's label is written in.
The session handed its prefixes out from a function of its own scratch folder until this command,
and on 2026-12-02 it gave a round `xb`,
which `main` printed as its own example label,
so the branch scan read `main`'s example as a standing machine's name
(`doc/handover/cli-git-rust-implementation.md`,
the entry beginning "A machine prefix the session handed out").

It prints the prefix alone on the first line,
so a caller reads it with `head --lines=1`,
and on the second one line naming how many prompts it read,
how many prefixes it skipped and how many labels of `main`'s tree it skipped:

```text
uq
504 prompt(s) read; 16 prefix(es) skipped; 39 label(s) of main's tree skipped
```

The three places a prefix is read from,
and the shape each one is read by:

- A prompt under the runs folder:
  every file whose name ends `-prompt.md`,
  read for the three ways a prompt names a prefix,
  "begins `<two letters>-`",
  "begin `<two letters>-`",
  and "prefix `<two letters>-`".
  A run folder of that name holds no prompt and is not read,
  and a prompt that is gone by the time it is opened names nothing.
- A label of `main`'s tree:
  `git grep --extended-regexp '\b[a-z]{2}-r[0-9]+\b|--prefix [a-z]{2}-' origin/main`,
  over the whole tree of `origin/main` and with no pathspec,
  because a label stands in `AGENTS.md` or under `.agents/` as easily as under `package/`.
  The session's own helper read `package` and `doc`,
  which is narrower than the rule it serves.
- `--also-used`,
  which is how a machine whose prompt is gone is kept out of the walk,
  and how a caller names a machine that still stands.
  The three prefixes the session's helper carried by hand,
  `uq`,
  `uy` and `yi`,
  were machines standing on 2026-12-02:
  no prefix is written into this command as a list,
  and a caller names each such machine instead.

A place that could not be read is one line naming what was read and what could not be,
and a nonzero status:
a tree nobody read is never "no label of that prefix".
`git grep` answers `0` for a tree with labels and `1` for a tree without one,
and `1` is also what it answers for a pathspec it cannot use,
so the read gives no pathspec,
and checks that the branch is there first:
`git rev-parse --verify --quiet origin/main`.
Any other status,
and anything on either stream,
is a stop.
The checkout the read runs in is the seam this package already reads
(`checkoutFolderOf`,
`src/checkout-of-a-command.ts`),
and the prompts folder is the runs folder the other commands of this package take.

The order of the walk is the caller's,
and no record of this repository decides it,
so `--series` names the first letters in the order to walk them,
each with the second half `a` to `z`.
Its default,
`uvwxyzabcdefghijklmnopqrst`,
is the session's own habit and not a project decision:
it is the order the helper the session hands its prefixes out from walked on 2026-12-03,
`u` to `z` and then `a` to `t`,
and the handover's line that the next free machine prefix is `up`
is that walk's answer for the prefixes it had handed out by then
(`doc/handover/cli-git-rust-implementation.md`,
whose state entry of 2026-12-03 names it).
A caller that wants another series names it,
and a walk with no free prefix left is a refusal naming the series and the places that took every prefix,
never a guess.

### `hold-a-batch-until-every-named-round-has-merged`

`--order`,
`--batch`,
`--round`,
`--waiting-folder`,
`--runs-folder`,
`--bound-seconds`,
and `--period-seconds`.

Rounds that change the same files run one after another:
this waits until the branch of every named round is merged on `origin/main`,
then puts the batch into the waiting folder at the order it is given,
where the starter takes it in that order.
It starts nothing.
The branch is read from the round's own prompt file under the runs folder,
which is the file the launcher hands the run,
so the wait names the branch the run actually works on:

```text
2026-12-02T09:00:00-05:00 the batch a-batch waits for the merges of 2 rounds
2026-12-02T09:04:00-05:00 MERGED: a-round as abc1234
2026-12-02T09:06:00-05:00 MERGED: b-round as def5678
2026-12-02T09:06:00-05:00 the batch a-batch is held at order 98
```

A merge is read from the merge commits on `origin/main` whose message holds `Merge branch '<branch>'`,
which is the shape this repository's merges have.
A round that ended without merging does not release the hold,
because nothing is merged for it:
at the bound,
the command prints the rounds that did not merge,
holds nothing,
and exits non-zero.
A round whose prompt names no branch is refused in one line rather than waited on for ever.
`--bound-seconds` is 86,400 and `--period-seconds` is 120,
the session's own pause.
Every git call it makes is bounded by what remains of its own bound and runs in a process group of its own,
which the bound ends,
as `wait-for-the-rounds-a-session-acts-on` does.

### `wait-for-the-rounds-a-session-acts-on`

`--bound-seconds`,
`--item`,
`--runs-folder`,
and `--period-seconds`.

Agent messages do not wake a session after a turn has ended,
so what it must act on is waited for by one bounded command that ends at a terminal state.
An item is one of:

```text
--item=merged:<the start of a round's name>          its branch is merged on origin/main
--item=ended:<the start of a round's name>           a run folder of that round holds a summary.json
--item=ended-count:<n>:<the start of a name>         at least n of its run folders hold one
--item=end-reason:<the start of a round's name>      its newest run ended on its own terms, or without finishing
--item=merged-after:<a merge>:<the start of a name>  its branch is merged again after that merge
```

It prints one line for each item that came true,
each naming the round it fired for,
so a wait that named several rounds says which one fired:

```text
MERGED: a-round as abc1234 2026-12-02T07:00:00-05:00
```

An `end-reason` item is answered for the newest run folder of the round,
and its answer is one of three.
The first is a run that ended on its own terms:
its reason is one the package counts a clean end,
which the section "How a run ends" lists and `CLEAN_END_REASONS` in `src/end-reasons.ts` holds.
Such a run is announced as a round that finished.
A run the writer pool cut,
which is a `model-error` whose error holds one of the two texts the gate counts a cut by
(`CUT_TEXTS` in `src/whether-a-held-batch-may-start-this-pass.ts`),
is not announced at all:
the loop that starts cut rounds again owns that round,
and a line for it would be the line a round that finished prints.
Every other reason,
a `model-error` outside those two texts included,
is announced as a round that did not finish,
with the reason it gave on the line:

```text
FINISHED: a-round (its newest run ended idle)
DID NOT FINISH: b-round (its newest run ended wall-clock)
DID NOT FINISH: c-round (its newest run ended empty-answer: such a run is not finished, no loop resumes it, and the session's wait names it so that it is resumed with a note.)
```

A round that ended without finishing reads apart from a round that finished by its first words,
and `finished` here is a run's own terms and nothing else:
a run the pool cut leaves a summary too,
and the `ENDED:` line of the `ended` item above is the line all three of them print.
The words after a reason are the record's own for `empty-answer`,
the one reason whose line tells a session what to do about it,
and no other line carries them.
The reason is the whole test for the first two answers,
so a summary written with its fields withheld still answers,
because it always carries `endReason`.
A round whose newest run has not ended yet says nothing,
even when an earlier run of the same name finished,
because the round resumed keeps its name and a second run folder.
The summary's error is read as the gate reads it,
and no reader of this command prints a message's text:
it reads kinds,
counts,
reasons and error text only.
A run folder whose summary is not whole is refused,
in the way an item kind this command does not read is refused:
the line names that file and says its reason could not be read,
because silence about it would read as a cut and an announcement of it as a round to act on,
and a run's driver writes a whole summary or none.

It ends at the first pass in which something came true,
or at its bound,
when it prints `none of 2 items came true before the bound of 600 seconds` and exits non-zero.
Every git call a wait makes is bounded by what remains of the wait's own bound and runs in a process group of its own,
which the bound ends;
the sleep between two looks takes no more than what remains of the bound as well.
So a wait ends at its own bound and leaves neither the command it started nor a child of that command behind.
An item kind it does not read is refused rather than read as a merge,
which is how the session's own script read every unknown kind.
`--period-seconds` is 60,
the session's own pause.
It starts,
stops and merges nothing.

### `resume-every-round-a-provider-error-ended`

`--runs-folder`
and `--checkout-folder`.

It names every round whose newest run a model provider's error ended,
writes one resume prompt for each,
and writes the one batch list that starts them all:

```text
resumes: a-round | ended 17:50 | run 1 | uncommitted 2
left for a person, ended 4 times: fourth-end
BATCH rounds-resumed-at-175045-after-a-members-server-errors
```

A pass that names no round prints one line of its own,
so that the session's loop can tell such a pass from one that failed:

```text
nothing to resume
```

The beginnings of those lines are what the loop reads:
`BATCH ` names the list it hands to the launcher,
and one line per round begins `resumes:`,
`left for a person`,
`no batch entry`
or `no worktree`.
The list is `batch-of-<the day it was written>-<that name>.json`,
and the launcher finds it by the batch name whatever day its own name holds.
It starts nothing:
the loop starts that list through `start-a-batch-in-its-own-unit`,
and the driver masks the session a resumed entry names into a copy before Pi reads it.
It fetches nothing either:
the loop fetches `origin` before each of its passes,
and this reads `origin/main` as that fetch left it.
`--runs-folder` is the coordinator's own `~/temp/agent/pi-runs` unless the caller names one,
and `--checkout-folder` is the checkout the command is run in.

The rule it applies is the package's own now.
It was the session's scratch helper's,
`resume-every-round-a-provider-error-ended-four-kinds.py`,
which the day-old cleaner would have taken with the two it took on 2026-12-02,
and it stood in no other file (`gh issue view 6893`).
What it names,
and what it leaves for somebody else:

- Only a round's newest run counts,
  and a run folder holding neither a summary nor a feed with a byte in it is no run:
  on 2026-11-30 thirty-two starts left such a folder,
  and one of them hid the round it belonged to.
- The newest run's summary must have been written inside six hours
  (`PROVIDER_ERROR_WINDOW_SECONDS`).
- The run's `endReason` is `model-error`,
  and its error is one of five:
  a status beginning `5`;
  `There is no eligible <pool> member:`;
  a status beginning `429`;
  the sentence `Completion request failed. Please try again.`;
  and the sentence `The model did not begin responding in time. Please retry.`
  Each of the two sentences counts only inside an error shorter than 80 characters
  (`ERROR_TEXT_CHARACTERS`):
  an error that quotes one and says something else as well is a round a person reads.
  Every one of the five was seen on a live run:
  the pool's own refusal on 2026-11-30 at 08:51,
  a member's `429` at 09:15,
  the first sentence at 13:34,
  at 19:02,
  and at 19:05,
  and the second on 2026-12-04 at 05:37:13 and 05:37:14.
- A round whose unit the service manager says is active is named by nobody,
  and so is one the manager cannot say anything about,
  which gets one line of its own.
  On 2026-12-02 the session's own helper read a failed `systemctl` call as "not running",
  and a live round would have got a second writer on one branch.
- A round whose branch a merge on `origin/main` names,
  which holds no commit that merge lacks and nothing uncommitted in its worktree,
  is named by nobody:
  on 2026-12-01 a round merged at 11:55:56 was started again after its merge.
- A round whose ends that were no pool cut reach four is left for a person with one line,
  and an end the writer pool cut is not counted (`ENDS_LEFT_FOR_A_PERSON`):
  such an end says only that too many rounds asked at once,
  and on 2026-12-01,
  with one of four members answering,
  rounds reached their fourth run on pool cuts alone.
  A round is therefore resumed at most three times.
- A round no batch list names,
  and a round left with neither a worktree nor a branch,
  each get one line and are not named.

### `resume-one-ended-round-with-a-note-from-the-session`

`--round`,
`--note`,
`--slug`,
`--runs-folder`,
and `--batch-file`.

A round that ended idle and whose merge owner holds it for one named thing is resumed once with a note.
This writes the resume prompt,
which carries the note and the branch,
and the batch list of one entry that resumes the round's own session:

```text
resumes: a-round | run 2 | note of 10 words | prompt ~/temp/agent/pi-runs/a-round-resume-2-the-guards-list-prompt.md
BATCH one-round-resumed-with-a-note-the-guards-list
```

The list is `batch-of-<the day of the resume>-<that name>.json`,
and the launcher finds it by the batch name whatever day the list's own name holds.
It starts nothing:
the session starts that batch through `start-a-batch-in-its-own-unit`,
and the driver masks the session it resumes into a copy before Pi reads it.
It refuses a round whose newest run wrote no summary,
a round no batch list names or more than one names,
and a round the service manager says runs now or cannot answer about:
a round gets one writer at a time,
and a manager that did not answer is no evidence that the round ended (the session's own helper read a failed call as one,
and a live round would have got a second writer).

### `resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes`

`--resume`,
`--pace`,
`--launcher`,
`--silent-rounds-file`,
`--runs-folder`,
`--checkout-folder`,
`--ceiling-rounds`,
`--pass-seconds`,
`--passes`,
`--launcher-seconds`,
and `--deadline-seconds`.

This is the loop the session's unit ran as a bash file under `~/temp/agent`,
`resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes.sh.txt`,
which the day-old cleaner removes (`gh issue view 6893`).
One pass,
every five minutes until its own bound:

- it fetches `origin` once,
  which is what the resume command reads `origin/main` from;
- it asks `resume-every-round-a-provider-error-ended` which rounds a provider error ended,
  and prints every line that command wrote;
- it asks `how-many-cut-rounds-to-resume-this-pass` how many of them this pass may start,
  which cuts the batch list to that many and keeps the rounds left out in the list for a later pass;
- it starts that list through `start-batches-in-turn-and-say-which-rounds-did-not-start`;
- and it names each running round whose feed has not been written for more than forty-five minutes
  in the file `--silent-rounds-file` names,
  one line per round and never the same round twice.

The batch list is found by the batch name the resume command printed after `BATCH `,
whatever day the list's own name holds.
A name no list carries,
and a name two lists carry,
each keep the pass from starting anything,
which is one pass's wait rather than a round started from the wrong list.

Every command it starts is named by an option,
as the starter of held batches names its gate and its launcher,
so a test stands a program in for each.
Each is named by its built file,
because a unit inherits a `PATH` and nothing else of the session's shell:
`dist/final/node/<the command>.mjs` in the checkout that was built.

```text
2026-12-07T19:00:00-05:00 resumes: a-round | ended 17:50 | run 1 | uncommitted 2
2026-12-07T19:00:00-05:00 BATCH rounds-resumed-at-175045
2026-12-07T19:00:03-05:00 the pool cut 0 run(s) in the last 5 minutes; 18 round(s) are running against a ceiling of 20 and a step of 6; this pass starts at most 2; the batch list ~/temp/agent/pi-runs/batch-of-2026-12-01-rounds-resumed-at-175045.json keeps 2 of 3 round(s)
2026-12-07T19:00:40-05:00 starting rounds-resumed-at-175045 (2 rounds; 18 running)
2026-12-07T19:00:40-05:00 rounds-resumed-at-175045: 0 of 2 rounds not yet started, 0 failed to start; 20 rounds running
2026-12-07T19:00:41-05:00 A RUNNING ROUND HAS BEEN SILENT FOR 46 MINUTES: a-silent-round
```

#### Nothing of what a command prints is filtered

The script piped its launcher through `grep --extended-regexp 'FAILED TO START|rounds not yet started'`,
so a launcher that was not there answered `No such file or directory`,
the filter dropped that line,
and the pipeline's status was the grep's.
Between 05:20:55 and 05:25:55 on 2026-12-02 the batch launcher was taken away under running work,
the unit logged "starting the held batch" for eleven batches,
and started nothing;
the session found it at 05:56 by counting run folders against the log.

Every line of every command reaches the log now,
on the one stream the unit appends to its own log file:
the launcher's `FAILED TO START:` line,
its `rounds not yet started` line,
and anything else it printed.
A launcher that started nothing gets one line of this command's own beside them,
naming the batch and what the launcher met:

```text
2026-12-07T19:00:05-05:00 NOT STARTED: rounds-resumed-at-175045 (Error: Cannot find module '~/package/pi-shared/subagent-driver/dist/final/node/start-batches-in-turn-and-say-which-rounds-did-not-start.mjs'); nothing was started for it, and the next pass resumes its rounds again
```

The reason is the launcher's own `FAILED TO START:` line when it printed one,
then the first line that names an error,
then the last line that stands on its own,
which is `reasonInAFailedLauncher` and no second reading of a launcher's output.
The launcher's own status is what says whether its batch started:
no line of its output is read as that answer,
and its file is what the launcher itself keeps or moves.

#### The gate reads this command's line, so its shape is fixed

The starter of held batches reads this loop's log to answer whether it may start a held batch:
`say-whether-a-held-batch-may-start-this-pass` takes `--resume-log`,
and `waitingRoundsOf` reads the log from its newest line back for a line holding ` the pool cut `,
then ` keeps `,
a count,
` of `,
a count and ` round`.
A log whose newest line is of another shape is read as "wrote no line about a cut round",
which is no round waiting,
which lets a held batch start.

So this command prints those words itself and never the pace command's line about the list it kept,
whose words for a pass that may start none are `the batch list <file> is left whole with N round(s),
because this pass may start none of them`:
no ` keeps ` stands in that line,
and a pass that kept every cut round waiting would read as a pass that found nothing waiting.
A pass that may start none therefore writes `keeps 0 of N`:

```text
2026-12-07T19:00:03-05:00 the pool cut 0 run(s) in the last 5 minutes; 20 round(s) are running against a ceiling of 20 and a step of 6; this pass starts at most 0; the batch list ~/temp/agent/pi-runs/batch-of-2026-12-01-rounds-resumed-at-175045.json keeps 0 of 3 round(s)
```

A pass that could not count the rounds at all,
because the pace command failed or its answer was no number,
writes the same shape with no round kept and what it met in the line,
because a loop that cannot count is no loop that found nothing waiting.
The line is written before the launcher runs,
so a launcher that waits forty minutes for its rounds still leaves the gate its answer.

#### What it leaves alone

It names no round whose branch conflicts with `main` and starts none of them.
The session's answer of 2026-12-07T11:20:03-05:00 keeps that helper absent until a session records its rule,
and its placeholder starts nothing.
A round whose newest run ended idle is therefore not this command's to start,
and its silence about one is no lost duty:
a round the pool cut stays with this loop,
so no branch ever has two writers,
and a round the pool cuts still ends and is started again here.

It starts no round of its own making,
stops nothing and merges nothing.
A pass that finds nothing to resume prints the resume command's own `nothing to resume`,
and a pass that may start none says so in words beside the line the gate reads.
A resume command that answered nothing at all gets one line of this command's own,
so a log is never silent about a pass it ran:

```text
2026-12-07T19:00:02-05:00 the resume command printed no line at all, so this pass found nothing to resume and starts nothing
```

That line carries no count,
which is the point of it:
a pass that resumed nothing leaves the gate the loop's silence,
and never a count of nothing that reads as a count of rounds waiting.

#### The numbers, and where each comes from

- `--pass-seconds` is 300,
  which is the session's unit's own five-minute timetable and the interval the script slept.
  It is `PASS_SECONDS` in `a-pass-of-the-resume-loop.ts` rather than a second copy of
  `start-held-batches-at-the-writers-pace`'s own.
- `--passes` is `0`,
  which is as many passes as `--deadline-seconds` allows;
  a caller that names a count ends with its last pass and waits for nothing after it,
  which is how a test makes one pass.
- `--deadline-seconds` is 86,400,
  the longest a batch's own unit may last,
  so the loop is never the thing that ends before the work it started.
  The session's unit bounds it again by its own `RuntimeMaxUSec`.
- `--ceiling-rounds` is given to the pace command only when the caller names one,
  so the gate of held batches and this loop name one number once,
  on the line of the session's unit.
  The session's own lines name 40 today,
  which `start-held-batches-at-the-writers-pace.service` carries as `--ceiling-rounds=40`,
  so the unit that runs this command names 40 as well:
  a run given none leaves the pace command's own `CEILING_ROUNDS`,
  which is 20,
  and the two units then hold different ceilings.
- `SILENT_ROUND_SECONDS` is 2,700,
  which is the forty-five minutes the session's own record of this loop states.
  It stands in `doc/handover/cli-git-rust-implementation.md`,
  section "How the work is run now",
  where the loop's own paragraphs say it writes one line to `silent-rounds.txt`
  "for a running round whose feed has been silent for 45 minutes".
- `--launcher-seconds` is `LAUNCHER_SECONDS`,
  the launcher's own wait for its rounds and a share beside it,
  which is the bound the starter of held batches gives the same launcher.

The file the silent rounds are written to is the caller's and is named by `--silent-rounds-file`:
the path the session's unit uses,
`~/temp/agent/watches-that-outlive-a-claude-code-restart-2026-11-30/keep/silent-rounds.txt`,
is that unit's business and no path this package ships.

#### The session's resume loop is this command, and no scratch file

No round switches it (`AGENTS.md`,
rules `PX2` and `SGO`).
The command is built by a merge to this package's `src` and does not replace a unit by itself.
The session switched its unit off the scratch file to
`dist/final/node/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes.mjs`,
and the stopgap unit is stopped and no longer installed:
on 2026-12-15 the stopgap unit,
the old pass unit,
the old resume-loop unit and the queue unit all read inactive with `systemctl --user is-active` and not-found with `is-enabled`.
The command line the switch used is kept as the record,
with its log appended where the old unit wrote it:

```sh
cd "$HOME/Monochromatic" && systemd-run --user --unit=resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes --slice=agent-work.slice --collect --expand-environment=no --property=RuntimeMaxUSec=3d --property=MemoryMax=1G --property=CPUQuota=50% --property=TasksMax=256 --property=IOWeight=1 "--property=StandardOutput=append:$HOME/temp/agent/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01.log" "--property=StandardError=append:$HOME/temp/agent/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01.log" "--setenv=HOME=$HOME" "--setenv=PATH=$HOME/Monochromatic/.cache/chromapm-bin:/usr/bin" "--working-directory=$HOME/Monochromatic" "$HOME/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes.mjs" "--resume=$HOME/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/resume-every-round-a-provider-error-ended.mjs" "--pace=$HOME/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/how-many-cut-rounds-to-resume-this-pass.mjs" "--launcher=$HOME/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/start-batches-in-turn-and-say-which-rounds-did-not-start.mjs" "--silent-rounds-file=$HOME/temp/agent/watches-that-outlive-a-claude-code-restart-2026-11-30/keep/silent-rounds.txt" "--runs-folder=$HOME/temp/agent/pi-runs" "--checkout-folder=$HOME/Monochromatic" --ceiling-rounds=40
```

The gate of held batches keeps its own command line unchanged:
`--resume-log` names the same log,
and `--resume-unit` names the same unit name,
because the unit this command runs keeps the name the old one had.
That is the one line of the switch that is a choice rather than a consequence:
a unit named otherwise makes the gate answer "the resume loop is not answering",
which holds every held batch,
so the session either keeps the unit's name or moves `--resume-unit` with it.

### `write-a-prompt-and-its-batch-entry-from-a-frame`

`--frame`,
`--title`,
`--name`,
`--branch`,
`--body`,
`--report`,
`--runs-folder`,
`--batch-file`,
`--cpu-percent` (a percentage of one processor,
so `200` is two processors),
`--memory`,
`--tasks`,
`--wall`,
`--provider`,
and `--model`.

A `--cpu` is refused before the prompt or the batch list is written,
naming `--cpu-percent` and `cpuPercent`,
the unit,
and the value the caller gave.
A `--cpu-percent` below `25` is refused before the prompt or the batch list is written,
with the refusal naming the option,
its unit,
the value it got,
the smallest accepted value,
and the measured start cost that smallest value rests on.

A round's brief was framed by a chain of scripts in the session's scratch folder,
and the day-old cleaner removed the file that chain read (`gh issue view 6893`).
The three frames now live in this package as words:

```text
wrapper-round-on-a-rented-machine     a round that changes the Git wrapper's crate on a rented machine
read-only-round                       a round that reads this checkout and writes nothing into it, on no machine
round-on-a-package-of-this-repository a round that changes a package here and needs no machine of its own
```

Each frame holds the title,
the worktree and scratch lines,
the rules file,
the main checkout's read-only rule,
the workstation section,
the rules of a round,
and the lines that close the brief.
`--body` names the file holding the round's own sections,
which are put where the round's task goes,
and `--report` names the file holding its own report items,
which are put after the rules of a round and before the closing lines,
which is the order every prompt the session wrote on 2026-12-02 has.
The words are the session's own:
each frame rebuilds the prompt it was taken from,
character for character,
when the round's own parts are put back into it.

A prompt is checked on the way out rather than trusted:
a frame that does not carry the ban on synthetic host load,
the rule that Git is run as the plain word,
or the scratch folder's two lines refuses to write a prompt at all.

It writes `<name>-prompt.md` under a dotted name renamed into place,
and the batch list of one entry that names it,
whose provider and model are the virtual writer's unless `--provider` names another.
The list is `batch-of-<the day the command runs on>-<the round's name>.json`,
and the launcher finds it by the round's name whatever day the list's own name holds.
It starts nothing:

```text
wrote ~/temp/agent/pi-runs/a-round-prompt.md (628 words) and ~/temp/agent/pi-runs/batch-of-2026-12-02-a-round.json, a batch of one entry
```

A limit the caller leaves out is the shared default in `src/run-settings-of-one-run.ts`,
never a number this command invented.

### `write-the-prompts-and-batches-of-a-file-of-briefs`

`--briefs`,
`--first-order`,
`--waiting-folder`,
`--frame-for-a-driver-host-round`,
`--already-handled`,
`--runs-folder`,
`--provider`,
and `--model`.

A session that writes briefs writes them as one file,
and this command is what turns that file into what starts each round:
a prompt in the runs folder,
a batch list of one entry,
and,
for a brief that waits on nothing,
a held file in the queue of held batches at the next order.
It starts nothing and merges nothing.

A brief is one JSON object whose keys are exactly `kind`,
`name`,
`branch_type`,
`title`,
`body`,
`report`,
`files`,
`waits_for`
and `sized_as`.
`kind` is `wrapper-rented` or `driver-host`,
`branch_type` is one of `fix`,
`feat`,
`test`,
`refactor`
and `docs`,
`body` begins `## What this is` and holds `## Your task` and `One thing:`,
and `sized_as` is `fix with a control` or `cheapest safe change and one control`.
The round's branch is its `branch_type` and its name,
as `feat/a-round`.

The frame follows the brief's kind.
A `wrapper-rented` brief takes `wrapper-round-on-a-rented-machine`.
Every `driver-host` brief takes the frame `--frame-for-a-driver-host-round` names,
and that option is required as soon as the file holds one such brief:
a read-only round and a round that changes a package are both on this workstation,
and the brief's kind names neither,
so a default would hand a read-only round a frame that lets it write.
A frame name outside the three this package ships is refused.
No machine prefix is inserted:
a wrapper round's prefix stands in the brief's own `body`,
and `next-free-machine-prefix` is how the session chooses one.

Every brief of the file is checked before anything is written,
so a file whose fourth brief is wrong writes no prompt for its first.
A brief that fails a check gets one line naming the brief and the key or rule it failed,
and the command exits nonzero with nothing written for it and nothing queued:

```text
~/temp/agent/briefs-of-2026-12-04-a-key.json: brief 1 (a-round) names a key this command does not read: sized_at. It reads kind, name, branch_type, title, body, report, files, waits_for, sized_as, so a key it would drop is refused.
```

That line is one run's own of 2026-12-04,
with the round's scratch folder written as `~/temp/agent`,
as the sections above write it.

The checks are the brief's shape,
the values each key reads,
the three sentences its body carries,
two briefs of one name,
and the one rule that keeps two rounds off one file:
no two briefs name one file unless the later one waits for the earlier,
which is read from `files` and `waits_for`.
A file whose later brief names a file its earlier brief names and does not wait for it writes nothing at all,
and its line names both briefs:

```text
~/temp/agent/briefs-of-2026-12-04-one-file.json: brief 2 (b-round) names package/pi-shared/subagent-driver/README.md, which brief 1 (a-round) also names, and it does not wait for a-round. The later round must wait for the earlier one, so two rounds stay off one file.
```

A brief whose `waits_for` is empty is held at the next order:
`--first-order` is the order the first of them takes,
and the command prints the next free order as its last line.
A brief that waits is written and not held,
and its line names the rounds it waits for,
because a hold is what releases it,
and `hold-a-batch-until-every-named-round-has-merged` is the command the session runs once they have merged.
`--already-handled` names a round whose brief the session has already written and held:
nothing is written for it and it takes no order,
so a session that adds a brief to the file runs the command again without writing the others twice.
No day is typed into either a batch list's name or the search for it:
the list is `batch-of-<the day the command runs on>-<the round's name>.json`,
the held file's content is the round's name,
and the launcher finds the list by that name whatever day the list's own name holds.
The provider and the model are the virtual writer's unless `--provider` names another.

```text
a-round: prompt ~/temp/agent/pi-runs/a-round-prompt.md, batch list ~/temp/agent/pi-runs/batch-of-2026-12-04-a-round.json, held at order 98 as 98-a-round
b-round: prompt ~/temp/agent/pi-runs/b-round-prompt.md, batch list ~/temp/agent/pi-runs/batch-of-2026-12-04-b-round.json, written and not held: it waits for a-round
c-round: prompt ~/temp/agent/pi-runs/c-round-prompt.md, batch list ~/temp/agent/pi-runs/batch-of-2026-12-04-c-round.json, held at order 99 as 99-c-round
the next free order is 100
```

Those four lines are one run's own of 2026-12-04,
with the round's scratch folder written as `~/temp/agent`.

A prompt and a batch list are written under a dotted name and renamed into place,
as `write-a-prompt-and-its-batch-entry-from-a-frame` writes them,
and a held file is written the same way by `holdBatch`.
The session's further policies about a brief's wording stay the session's own:
they are a judgement about prose,
and this command is not their owner.

## Moving the session's queue from its scratch scripts to these commands

The session's queue moved from its scratch scripts to these commands after those commands merged,
and the stopgap unit `keep-the-coordinating-sessions-scratch-tools-from-the-day-old-cleaner-2026-12-02` is stopped
and no longer installed.
No unit runs a scratch copy of the pass,
the launcher,
the resume loop or a wait:
on 2026-12-15 the stopgap unit and the old pass,
resume-loop and queue units all read inactive with `systemctl --user is-active` and not-found with `is-enabled`,
and the scratch folders those scripts read are gone.
The numbered steps of this section are the record of the move;
nothing here is switched by a round (`AGENTS.md`,
rule `PX2`).

At the first real batch of 2026-12-04,
in the log last written at 2026-12-04T18:00:43-05:00,
the pass printed `NOT STARTED` for a batch whose launcher had already started it,
kept the batch's file in the waiting folder and counted a failed start,
because its bound on the launcher was the thirty seconds a question of the machine gets
and the launcher was still waiting for the batch's round.
The session stopped the pass before its next round,
moved the file to the started folder by hand,
and went back to its scratch pass,
which it ran until that fix merged as `3d6774d9fc`.

The session moved again at 2026-12-04T19:30:03-05:00.
The pass started the first real batch it met,
moved the batch's file to the started folder with the round's unit running,
gave a check entry that named no batch list its one `NOT STARTED` line,
and kept that entry's file.

1.
   Build the package in the main checkout (`pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:build`):
   the pass starts its gate and its launcher from built files,
   and a merge does not rebuild them at once.
   At the session's second move both were from 2026-12-04T17:55:41-05:00,
   while the fix they needed had merged at 2026-12-04T19:26:50-05:00.
   Note of 2026-12-06:
   this step is no longer owed once the branch that builds them at each start has merged,
   which the section "The driver's own built files,
   rebuilt before a batch starts" describes,
   and the paragraph above is kept as the record of what the session did at its second move.
   The stopgap unit that kept the scratch tools alive
   (`keep-the-coordinating-sessions-scratch-tools-from-the-day-old-cleaner-2026-12-02`)
   was left running until steps 5 and 6 were done,
   and was stopped then.
2.
   Stop the unit that runs the pass (`start-held-batches-at-the-writers-pace-several-a-pass-2026-12-01`).
   Its queue folder,
   its started folder and its log keep their paths:
   the commands read the same files the scripts wrote.
3.
   Start the pass again,
   from the main checkout at `origin/main`,
   as the unit that replaces it.
   Its command line is the one the old unit ran,
   with the command in place of the script:

   ```sh
   cd ~/Monochromatic &&
   systemd-run --user --unit=start-held-batches-at-the-writers-pace \
     --slice=agent-work.slice --collect --expand-environment=no \
     --property=RuntimeMaxSec=259200 --property=MemoryMax=2G \
     --property=CPUQuota=100% --property=TasksMax=512 --property=IOWeight=1 \
     --property=StandardOutput=append:~/temp/agent/start-held-batches-at-the-writers-pace-several-a-pass-2026-12-01.log \
     --property=StandardError=append:~/temp/agent/start-held-batches-at-the-writers-pace-several-a-pass-2026-12-01.log \
     --setenv=HOME=~ --setenv=PATH=~/Monochromatic/.cache/chromapm-bin:/usr/bin \
     --working-directory=~/Monochromatic \
     node ~/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/start-held-batches-at-the-writers-pace.mjs -- \
       --waiting-folder=~/temp/agent/held-batches-started-at-the-writers-pace-2026-12-01/waiting \
       --started-folder=~/temp/agent/held-batches-started-at-the-writers-pace-2026-12-01/started \
       --runs-folder=~/temp/agent/pi-runs \
       --checkout-folder=~/Monochromatic \
       --gate=~/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/say-whether-a-held-batch-may-start-this-pass.mjs \
       --launcher=~/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/start-batches-in-turn-and-say-which-rounds-did-not-start.mjs \
       --resume-log=~/temp/agent/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01.log \
       --resume-unit=resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01.service
   ```

The two commands the pass starts are named by their built files,
because a unit inherits a `PATH` and nothing else of the session's shell.
Each is named by its file alone:
the pass starts both with its own Node (`src/a-pass-of-held-batches.ts`),
so a gate written as a Node path and a file is read as one file name that is not there.
The session's first start of this unit,
at 2026-12-04T17:21:46-05:00,
was written that way:
its pass held the whole queue and said "the gate could not answer (Error:
Cannot find module",
and the start at 2026-12-04T17:22:29-05:00 with the file alone answered.
`--checkout-folder` is the main checkout:
the launcher is started there,
so its own commands read the repository the rounds belong to.

4.
   Watch the first pass:
   it prints `holding ...` while the gate says no,
   and `starting the held batch ...` with the batch's own lines when it says yes.
   To see that a held batch still starts after a failed start,
   put a file in the waiting folder whose content names a batch list that is not there:
   the pass prints one `NOT STARTED:` line naming it and why,
   the file is still in the waiting folder,
   and the pass after it takes the same batch again.
5.
   Replace the hold scripts of the rounds still held with `hold-a-batch-until-every-named-round-has-merged` and the wait scripts with `wait-for-the-rounds-a-session-acts-on`,
   and use `write-a-prompt-and-its-batch-entry-from-a-frame` for the next brief.
6.
   Steer a round with `send-a-note-to-each-run-named` instead of writing into its `inbox/` by hand,
   which is the write that stopped a start on 2026-11-27,
   and read whether Pi took the note with `list-the-notes-a-run-was-sent-and-whether-pi-took-each`.
   Read a round's whole report with `print-the-whole-final-message-of-a-run`,
   and read which finished rounds are still unmerged with `list-unmerged-branches-of-finished-rounds`
   instead of the listing script.
   The scratch copies are no longer what runs,
   and the session deleted them once the switch was done,
   never a round (`AGENTS.md`,
rules `PX2` and `SGO`).
   The stopgap unit named in step 1 was stopped then,
   and not before.

## The write-and-sync probe of the search for the drive's ceiling

The search for how many agents this machine carries fails a level when a 4 KiB write-and-sync on either
dataset takes over five seconds twice in a row
(`doc/handover/agents-at-once-on-this-machine.md`,
"What counts as the ceiling").
Nothing here took that reading:
the level of 2026-11-18 ended at its first one,
because this host's Node refuses every form of syncing under the permission model every user unit inherits.
So the reading is a Rust program with no dependencies,
built by `build-write-four-kibibytes-and-sync-it` into
`target/write-four-kibibytes-and-sync-it/write-four-kibibytes-and-sync-it`,
and a command of this package that holds it.
The page that records the probe,
its controls and what its readings cannot show is
`doc/the-write-and-sync-probe-of-the-search-for-how-many-agents-the-new-drive-carries-2026-12-07.md`.

`hold-the-write-and-sync-probe` takes five arguments,
each written as `--name=value`:

- `--level`:
  the level's name,
  which the readings and the hold unit's name carry.
- `--hold-seconds`:
  how long the hold lasts.
- `--bound-milliseconds`:
  the bound a level fails on,
  which defaults to the criterion's own five seconds.
- `--period-seconds`:
  how often a reading is taken,
  which defaults to a minute.
- `--readings-file`:
  the file one line a round is written to,
  which the caller names and owns:

  it is never a path this package keeps.

- `--program`:
  the built probe.
- `--home-folder`:
  the folder on the home dataset the probe writes its file in,
  which defaults to the readings file's own folder.
- `--print-the-start-line`:
  print the command a session holds the probe with,
  instead of taking readings.

```sh
pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:build-write-four-kibibytes-and-sync-it && pants --no-pantsd run //:node -- package/pi-shared/subagent-driver/src/hold-the-write-and-sync-probe.ts --level=20 --hold-seconds=28800 --period-seconds=60 "--readings-file=<the session's folder>/probe-readings.jsonl" "--program=<the checkout>/package/pi-shared/subagent-driver/target/write-four-kibibytes-and-sync-it/write-four-kibibytes-and-sync-it" --print-the-start-line
```

That second line prints the one command a session runs to hold the probe,
a transient user unit in `agent-work.slice`:

```sh
systemd-run --user --unit='disk-ceiling-probe-<level>-<time>' --collect --slice=agent-work.slice --expand-environment=no --property=MemoryMax=512M --property=MemorySwapMax=512M --property=CPUQuota=100% --property=TasksMax=64 --property=IOWeight=1 --property='RuntimeMaxSec=<hold plus 900>' -- node '<the checkout>/package/pi-shared/subagent-driver/src/hold-the-write-and-sync-probe.ts' --level='<level>' --hold-seconds='<seconds>' --bound-milliseconds='<milliseconds>' --period-seconds='<seconds>' --readings-file='<file>' --program='<the built probe>' --home-folder='<folder>'
```

The command writes one line a minute holding the round,
its start,
both arms of both datasets with their milliseconds,
`/proc/pressure/io`,
the load average and the count of `pi-*` units going,
and keeps each round's hyperfine JSON beside the readings file.
It ends `3` when a dataset's sync takes over the bound twice in a row,
and `0` when the hold it was given ran out.
The arms are timed one call each per round and never interleaved,
because hyperfine 2.0.0 has no interleave option,
and the two datasets are found with `findmnt` at start rather than trusted from the page.

The probe's unit carries `MemorySwapMax` at its own `MemoryMax` value,
because a probe that runs away must not page this machine out,
and it keeps the default `OOMPolicy=stop`,
because a level read beside an arm the kernel killed is a number nobody should read:
a kill ends the probe loudly instead of writing that number.

## Reviewing a change

A review belongs to a gate or an audit,
so the change it reads is an integration branch,
a release's range of commits or a design.
A single change gets no review
([the owner's answer](../../../doc/decision/sonnet-writes-and-deepseek-reviews.md)).

A review of the change `x` is the run `review-x`,
on branch `test/review-x`,
with everything it writes in `<reviews folder>/x`:
the diff it read (`change.diff`),
its brief (`brief.md`),
its reproduction scripts (`reproductions/`),
and its findings (`review.md`).
The reviews folder is `$HOME/temp/agent/change-reviews` unless a command is given another,
and that name says what the folder holds and no model's name.

A review runs on Claude Sonnet,
as a native Claude Code subagent outside this driver
([the owner's decision](../../../doc/decision/deepseek-writes-and-sonnet-reviews.md)).
A review started through this driver runs on Pi's virtual reviewer,
which asks DeepSeek's members in the order of the one record of the pools' models,
`package/pi-shared/model-pool`.
The pair is written in `src/run-settings-of-one-run.ts` and read through `src/reviewer-of-a-change.ts`.
No command,
option,
run,
branch or folder carries a model's name,
so a review of another model is one edit there and no new names.

A review's worktree starts at the commit the review reads,
which the launcher's `--base` takes.
A branch of that name that already exists is added as it is,
so a second review of the same change needs the old branch removed first;
the launcher's own line says which of the two it did.

### `write-a-brief-for-a-review`

`--review`,
the change's name;
`--commit`,
the commit under review;
`--range`,
what changed,
repeatable because a branch the integration merged more than once is read over each merge's own range;
`--source`,
the folder whose changes are reviewed;
`--focus`,
what the reviewer looks hardest at,
which defaults to data loss,
a failed or doubled commit or merge,
an unbounded wait,
and a race with commands running at the same time or a process killed at any instruction;
`--reviews-folder`;
`--runs-folder`,
the folder every run of this package writes into,
which the brief lists among the folders a reviewer must not read;
and `--rules-file`,
which defaults to this package's `doc/rules-every-pi-brief-carries.md` in the checkout.

Each range names two ends,
`<from>..<to>` or `<from>...<to>`;
a single commit is refused,
because git would compare it with the working tree.
The brief names each range with the commit its diff starts from,
the commit it ends at,
the count of commits and of changed files,
and the path of `change.diff`,
and says that the whole of that file is the change,
also when the last commit is a merge.
It asks the review to end with the heading `## Files of the diff read`
and one line `- <path>` for each file of the diff the reviewer read,
so the list can be compared with the diff's own.

It writes the diff of the ranges under the source folder,
the brief that names the code files among them,
an empty `reproductions/` folder,
and `what-the-review-read.json`,
which records the commit,
the ranges and the source folder a fix that answers this review starts from,
and prints one line:

```text
# --review=rewrite-the-gate --commit=abc1234 --range=main...fix/rewrite-the-gate --source=package/git-policy/cli/src/native
review-rewrite-the-gate: 12 files to read, brief at <reviews>/rewrite-the-gate/brief.md; its worktree starts at abc1234. Its folder is <reviews>/rewrite-the-gate
```

The files are the `.rs` and `.ts` code the ranges touched,
and the manifests and tool configurations that decide how that code is built,
checked or run,
such as `Cargo.toml`,
`BUILD`,
`package.json`,
`tsconfig.json` and its variants,
`nextest.toml`,
and `Containerfile`,
without their tests and test stand-ins,
without a lockfile or another file a tool writes and nobody reads whole,
and without a file the reviewed commit does not hold.

A change that leaves no such file under the source folder,
which is a change of tests alone,
is reviewed as a change of tests:
its brief names each changed test that the commit still holds,
and asks the reviewer to copy the checkout under its scratch folder,
plant one break under each changed test there,
run that test by name,
and say whether it fails,
because a test that still passes with a break under it has stopped proving anything.
The line counts those tests as the files to read,
and the command exits `0`.
A change that touches neither code nor a test,
which is a change of notes or of the stand-in programs the tests use,
writes nothing,
prints `nothing to review under <source> in <ranges>`,
and exits `1`:
a reviewer given no file reports nothing,
which reads as a clean review although nothing was reviewed.

### `start-reviews-of-finished-branches`

`--branch`,
repeatable;
`--integration`,
the branch a branch's change is read against;
`--source`;
`--reviews-folder`;
and `--runs-folder`.

For each branch it writes the brief through the command above,
then starts its review through the retrying start.
The virtual reviewer holds no slot in any pool,
so no pool's room makes a review wait.
The run's words are fixed here,
with the reasons beside them in `src/run-settings-of-one-run.ts`:
its worktree starts at the branch's tip;
its wall is the time one task has to fit in (`TASK_TIME_LIMIT_SECONDS`);
its turn cap is a quarter above the longest review measured on 2026-11-11,
156 turns of the 172 reviews that ended on their own terms (median 51),
so the cap is 195;
and it names the reviewer's provider and model.
The cap that cut two reviews off mid-reading that day was 47,
taken from 28 reviews that had ended at 16 to 37 turns and were not the long ones.
Starts go twenty seconds apart,
and the command waits for every review it started before it answers.
A start that failed prints its reason,
and the whole of what it printed is kept beside the runs in `<run name>-start-failure.log`.

A branch already reviewed,
one whose change leaves nothing to review,
and one whose brief could not be written are each one line,
and the rest go on:
the scratch starter stopped at the first of them,
and two reviews of round 231 were lost that way with no line anyone read.

When a review ends,
the command saves its last assistant message as its `review.md` when the review wrote none,
through `save-the-final-message-of-a-review-that-wrote-no-review-file`.
It ends with `reviews ended with statuses <status>...`,
one status per review,
`none` for a start that could not be run at all,
and exits `0` only when every start ended `0`.

### `write-a-fix-brief-for-each-review`

`--review`,
repeatable;
`--name`,
the name the fix run of that review gets,
given once per `--review` and in the same order;
`--branch-prefix`,
the namespace a fix's branch lives under,
such as `fix/git-policy-cli-`;
`--package`,
the package the fix changes;
`--reviews-folder`;
`--runs-folder`;
`--wall-seconds`,
the time one task has to fit in by default (`TASK_TIME_LIMIT_SECONDS`);
and `--batch-file`,
which,
when given,
is written as the list that starts those agents.

No commit is an option:
each review writes `what-the-review-read.json` beside its brief,
which names the commit,
the ranges and the source folder it read,
and a fix starts at that commit.
A branch moves on as soon as anyone commits to it,
so a fix that started at the branch would answer a change nobody reviewed.
A review that recorded nothing gets no brief,
and the line says which file is missing.

The name is the caller's,
never the review's:
on 2026-11-12 five reviews named after the runs that made the branches they read
sent the fix briefs to those runs' own brief paths,
which replaced five of them without a word,
and a fix named after a run that exists restarts inside that run's worktree,
on that run's branch.
So `--name` is required once per review,
a name a review already has is refused,
and a name the runs folder already holds is refused too:
nothing of that name may be there,
neither a run folder,
nor a brief,
nor a start's failure log.
The command writes nothing at all when it refuses,
and it never replaces a brief whose text is not the one it would write:
a brief that holds exactly that text is left alone and reported,
and one that holds anything else refuses the run and names the file.
Every refusal goes to standard error and exits `1`,
and the batch list is not written,
because a list holding no entry would replace the one the caller named.

The branch is the prefix and that name,
and a name that begins with the prefix's own last words is refused:
`--branch-prefix=fix/git-policy-cli-review-findings-` with the name `review-findings-a-late-runtime` reads
`fix/git-policy-cli-review-findings-review-findings-a-late-runtime`,
which says the same thing twice.
Name the fix run for what it fixes instead.

A fix run is `fix-of-<the review's own name>`,
so it shares neither a name,
a worktree nor a unit with the review it answers,
and its branch is the prefix and that name.
Its brief names what the review read,
as the review's own ranges and commit,
so no fix is told it answers `main` whatever was reviewed.
Each brief is written to `<runs folder>/<fix name>-prompt.md`,
names the rules file first,
quotes the ban on synthetic host load,
states the requirements as the project's own,
and names no owner,
no hurry and no due date.
A review whose `review.md`,
`change.diff` or record is not there gets no brief:
the line names the missing file and the rest go on,
and the command exits `1` when any review was left without one.

## Removing finished worktrees

### `remove-finished-worktrees`

`--checkout-folder`,
the checkout whose worktrees the launcher makes (this folder by default);
`--runs-folder`;
`--review-folder`;
`--paused-file`,
a list of names paused earlier,
one per line after its first word;
`--process-folder`;
`--apply`,
which does the removals rather than listing them;
and `--clean-folder` with `--clean-word`,
a command run in that folder inside each worktree before it is removed.
The two clean options must be given together,
and a clean folder that resolves outside the worktree is refused before any worktree is touched.

The owner:
"You're the coordinator and you're supposed to remove finished worktrees automatically."
A worktree added on btrfs is a snapshot,
so finished worktrees left in place filled the disk.

A run's worktree is removed only when all of these hold,
and each line says which one did not:

- its unit has ended;
- the run finished its work,
  which is its summary saying `idle`,
  or,
  for a review,
  its `review.md` existing;
- it is not on the pause list,
  or its latest run finished its turn since;
- no brief for its name was written after its latest run ended,
  which is a resume or a re-merge waiting for a slot;
- nothing of the run works in it:
  not in the worktree,
  not in any of its run folders,
  and not in its review folder;
- `git status` holds nothing uncommitted.

A worktree some process still works in is the check that matters most:
before 2026-11-11 this step ran `cargo clean` in,
and removed,
the worktree of a run that had ended idle while a build or a reproduction that run started was still working there,
so the wake had nothing to return to.
Every branch is kept.

A run's scratch folder is not this command's to remove or to make:
the launcher makes it before the run starts and clears it when the run ends,
as the section "The scratch folder of a run" says.

### A worktree no run folder claims

One worktree of a run's name is not a finished run's:
a start killed between its `git worktree add` and the making of its run folder leaves `<checkout>/.claude/worktrees/pi-<name>`
with no `<runs folder>/<name>-<number>` at all,
so no summary can say its run ended and the conditions above skip it for ever.
The owner's direction was "Remove after a bound"
(`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md`),
and the owner chose the bound on 2026-12-02,
in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Issue 6425:
a worktree no run claims is removed 24 hours after it is first seen".

A worktree no run folder claims is one git lists as a worktree while the runs folder holds no entry of its name:
`<checkout>/.claude/worktrees/pi-<name>` stands,
and `<runs folder>` holds no `<name>-<number>`.
The pass writes when it first saw it,
in one record per such worktree,
`<checkout>/.claude/unclaimed-worktree-sightings/<name>.json`,
which holds `{"firstSeenAtMilliseconds": <the instant>}`.
The record is written whole into a name of that pass's own and renamed onto the record's name,
so a pass ended at any instant leaves either the record that stood or the new one.
It outlives the pass and a restart of the machine,
and it goes when the worktree goes:
a pass drops it once a run folder of that name claims the worktree,
or once no worktree of that name stands.

Twenty-four hours after that first sighting the pass removes the worktree with `git worktree remove --force`,
and its line names the run name,
the instant of the first sighting,
and that no run folder of that name claimed it.
The force is the one difference from a finished run's removal:
a start killed while git filled its worktree left a checkout that never finished,
and git refuses to remove that by its own rule,
while the conditions a finished run's worktree must meet include that it holds nothing uncommitted.
The branch is kept,
as it is for every removal here.
Uncommitted entries are lost:
the pass reads no `git status` before this removal,
so a changed file and an untracked file go with the folder.
The owner decided that on 2026-12-02,
after a count that evening found uncommitted entries in 6 of the 23 worktrees that no run folder claimed
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Issue 6425:
the removal of a worktree no run claims is forced,
and uncommitted entries go with it").
Two states are left for a later pass and said in the line:

- a process whose working folder is inside the worktree,
  which is left alone rather than removed under it;
- a record the pass cannot read,
  which keeps its worktree,
  because a bound counted from a time nobody can read is no bound.

A folder at a run's name that git does not list as a worktree at all is not this command's to read:
git knows no worktree there,
so the pass never sees it,
and the removal above never names it.

The bound is `UNCLAIMED_WORKTREE_BOUND_MILLISECONDS` in `src/driver-constants.ts`,
with the owner's answer cited beside it.

## Reading what is going on

Three commands read a machine rather than start anything,
and each is safe to run while runs are going.

### `list-processes-whose-command-line-holds-text`

`--text`,
which every matching command line must hold,
and `--command-characters`,
how much of each command line to print (200 by default).

```text
# --text=start-pi-run-in-a-worktree
4300 parent 4242 age 12m node /runs/start-pi-run-in-a-worktree.ts --name=copy-route --branch=feat/copy-route
```

It prints the process number,
the parent's number,
the age in minutes,
and the head of the command line,
one line per process,
and `no process whose command line holds <text>` when nothing matches.
It reads command lines and never an environment,
and it never names its own process.

### `list-launchers-whose-unit-has-ended`

`--launcher-entry`,
repeatable,
the basename a launcher is run as
(this package's launcher and the scratch one it replaced by default);
`--minimum-age-seconds`,
one hour by default;
`--runs-folder`,
`~/temp/agent/pi-runs` by default;
and `--stop`,
which ends each launcher it names.

```text
# --minimum-age-seconds=3600
copy-route: unit inactive, launcher 12 started 120 min ago, children 20:systemd-run
a-stay: its run ended 10 min ago (run folder a-stay-1, whose summary was written then), and no unit of it is active (unit inactive), launcher 13 started 45 min ago, children none
```

A launcher that outlived its unit makes the pool gate answer `ALREADY RUNNING` for that run's name
and holds that run's slot,
and it waits on a waiter that never heard the unit end.
The age matters because a launcher makes a worktree before its unit exists,
so one younger than the minimum may simply not have got there yet.
Below that age the run's own record decides instead:
the newest run folder of the launcher's name holds a summary,
that summary was written after the launcher started,
it is older than `RUN_ENDED_GRACE_SECONDS` (seven minutes of the launcher's own last steps),
no unit of that run is active,
and the launcher is one whose run is over while it holds the round's name,
so the line says `its run ended` and `--stop` ends it beside the other case.
On 2026-12-08 three runs of one round met that second case:
a test of that round left a process in its worktree,
and that process held each launcher for the run's whole wall clock,
which was hours after the run's summary was written,
and the command a coordinator acts on is this one:
`pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:list-launchers-whose-unit-has-ended`.

`--stop` sends `SIGTERM` to each child before the launcher itself,
because ending the launcher alone can leave its waiter holding the unit's name.
A launcher whose unit's state could not be read is never ended:
a manager that could not be asked says nothing about the unit,
and it is printed only when it is listed,
not acted on.

### `list-rented-machines-by-prefix-against-running-rounds`

`--mvm`,
the program the listing is read from,
which must be named;
`--backend`,
the backend that program is asked for,
which must be named;
and `--runs-folder`,
`~/temp/agent/pi-runs` by default.

The command reads the listing the way a session does,
`<mvm> --backend <backend> list`,
through the package's own seam for running a program,
so a stand-in program answers in a test,
and it asks no provider anything by itself.

```text
# a stand-in listing program, a fixture runs folder, and this machine's real service manager
listing exit 0 | machines standing: 3 | by two-letter prefix: vv:1 zz:2 | lines of another shape: 1 | lines on its error stream: 0
rounds running: 23
prefixes of running rounds: none
machines whose prefix no running round names: vv zz
  vv belongs to: cargo-shadow-cli-issue-6856-a-file-system-unmounted-between-a-trees-last-look-and-its-rename-is-no-longer-removed-or-what-is-left-is-stated
  zz belongs to: no prompt names it
rounds whose prompt names no machine prefix: 1
```

A rented machine bills by the second until it is destroyed,
so a session counts what stands.
The first line is the listing's own:
its exit status,
how many machines stand,
how many rows carry each two-letter prefix,
how many rows are of another shape,
and how many lines the program wrote on its error stream.
A row of another shape is a row this count does not know,
such as a machine whose name carries no two-letter prefix,
and it is said rather than read as a machine.
A machine's prefix is the two letters its name begins with after the program's own `mvm-`.

Then come the rounds going now,
read from the service manager,
and the prefixes those rounds' prompts name.
A round's prefix is read out of the prompt its launcher handed it,
from the words a brief writes it in:
"a name that begins `yg-`",
"its machines begin `xh-`" or "prefix `xh-`".
A round whose prompt names no prefix rents no machine,
and the last line counts those rounds as such.

Then every prefix that stands while no running round names it,
which is the state this command exists for:
a round was killed,
or its machine's round ended without a destroy that confirmed,
and the listing is the only place that machine appears.
Each such prefix carries the round whose prompt names it,
or the words `no prompt names it`.

A rented machine can outlive its round:
a Beam machine whose name began `fg-` stood paused from 2026-12-18
until it was destroyed on 2026-12-19 at 23:13:02,
and no record that is left names its maker.
Its name and size are not what `run-commit` makes,
so a direct `mvm create` made it,
and a round's end deletes only the machines under the round's own prefix.
Run this command at the end of any round that rents.

The command prints no machine's name,
no address and no identifier,
no project,
no account and no key:
a count,
the two letters of a prefix and a round's own name are all its lines carry.
A listing kept as a file is what a branch scan reads as a place to mend,
so `pants --no-pantsd run //:node -- package/mvm/cli/src/cli.ts --backend ovh list --prefix <yours>`
remains the way the session sees one round's own machines,
and this command counts the rows of every round without naming one.
A round asks for no listing of its own on that backend:
the rule about a scanned branch says no command a round may call makes the provider's listing
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`).

A listing that ended nonzero is no count at all,
and the command says so rather than printing a count of nothing:

```text
LISTING FAILED, NO COUNT | listing exit 1 | mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error: no machine was touched, nothing was created, deleted, started or copied, and the same command can be run again.
```

It carries the program's own line with the provider's project identifier masked as `/project/<project>`,
prints no number of machines and no `0`,
and exits nonzero.
Reading the standard output alone and taking it for "no machine" is the defect this command must not repeat:
on 2026-12-01 the wrapper's rented-machine driver read a listing that answered `500` that way,
tried to make the machine it already had,
and ended with `guest '<the round's machine>' already exists`
(`package/git-policy/cli/doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md`,
"Symptom").
Issue 6829 is closed and carries the same state as its "Done means".

Two more reads can fail,
and each is said with no count rather than guessed at:

```text
ROUNDS FAILED, NO COUNT | systemctl could not list the Pi units: Failed to connect to bus: No such file or directory
PROMPTS FAILED, NO COUNT | <the prompt's path> is not an ordinary file, so reading it would wait for a writer that may never come.
```

A manager that could not be asked says nothing about any round,
so no prefix is read as claimed by a round that is running.
A prompt that could not be read says nothing about the machine of its round either,
so it is never read as a round that rents no machine.
The command exits nonzero in each of these states.

### `count-standing-machines-names-across-every-remote-ref`

`--mvm`,
the program the listing is read from,
which must be named;
`--backend`,
the backend that program is asked for,
which must be named;
and `--checkout-folder`,
the checkout every git call is made in,
which is the one the command was run in by default.

The rule it serves is the project's:
the label of a machine that is alive goes into no committed file,
no record and no issue,
and a public branch is where that rule is tested,
because a pushed branch is public at once
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"A destroyed machine's label may stay in evidence").
A count kept in a session's scratch folder expires a day after it is written,
so the count is a command of this package and can be taken again.

The command reads the listing the way a session does,
`<mvm> --backend <backend> list`,
through the package's own seam for running a program,
so a stand-in program answers in a test,
and it asks no provider anything by itself.
It reads every remote ref of the checkout once,
with `git for-each-ref --format=%(refname)%09%(symref)%09%(objectname) refs/remotes`,
and then counts,
for each machine the listing names,
the refs and the files that hold its name as a whole word,
in one `git grep --name-only --null --word-regexp --fixed-strings` call per machine over every ref,
each ref given to the grep as the object id that read answered for it,
so a branch a merge deletes while the count runs still reads.

```text
# a stand-in listing program naming two machines, and the real remote refs of a checkout
listing exit 0 | machines standing: 2 | by two-letter prefix: yg:1 yq:1 | lines of another shape: 0 | lines on its error stream: 0
remote refs read: 1096 | refs pointing at another ref, not read: 1
prefix yq: refs holding its name: 15 | files holding it: 140
prefix yg: refs holding its name: 1 | files holding it: 1
```

The first line is the listing's own,
which is the line `list-rented-machines-by-prefix-against-running-rounds` prints:
its exit status,
how many machines stand,
how many rows carry each two-letter prefix,
how many rows are of another shape,
and how many lines the program wrote on its error stream.
The second says how many refs of the remote the count read,
and how many refs it left unread because they point at another ref:
a checkout's `refs/remotes/origin/HEAD` is one ref in git's own answer and no branch of the remote,
and counting it too would count the same tree twice.
A reader comparing two counts needs that number,
because the remote grows and a count over more refs finds more places for a name.
A checkout that holds no ref under `refs/remotes` is no place to count a name at all,
and is said rather than counted:
a `0` there would answer that no branch holds a live machine's name,
from a checkout that was never fetched.

```text
NO REMOTE REFS, NO COUNT | <the checkout's folder> holds no ref under refs/remotes, so no branch could be counted: fetch the remote with plain git, then run this command again
```

Then one line per machine the listing names,
carrying the two letters of its prefix,
how many refs hold its name as a whole word,
and how many files in all hold it,
a file of two refs counting once for each ref it was found in.
The name is the label the listing prints,
the one a round gave its machine,
and a file holding `mvm-` in front of it holds the name too,
because a hyphen beside a name leaves it a whole word.
A spelling with a letter or a digit beside the name is another machine's name and is counted by none,
which is the rule `package/mvm/cli/README.md` gives its own scan of a branch.

A machine is never named,
and neither is a ref:
a numeral,
the two letters of a prefix and the words of a read that failed are all these lines carry.
The count names nothing else on purpose,
because a count is what a page may hold and a listing is not:
a listing kept as a file is what a branch scan reads as a place to mend.
The command reads refs and never writes one,
and it starts nothing and destroys nothing.

A listing that ended nonzero is no count at all,
and the command says so rather than counting nothing:

```text
LISTING FAILED, NO COUNT | listing exit 1 | mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error: no machine was touched, nothing was created, deleted, started or copied, and the same command can be run again.
```

It carries the program's own line with the provider's project identifier masked as `/project/<project>`,
prints no number of machines and no `0`,
and exits nonzero.
Reading the standard output alone and taking it for "no machine" is the defect this command must not repeat
(issue 6829).

Two more reads can fail,
and each is said with no count rather than guessed at:

```text
REFS FAILED, NO COUNT | fatal: not a git repository (or any of the parent directories): .git
COUNT FAILED, NO COUNT | prefix yg | the answer git grep gave is not the ref:path rows this count reads, so no ref and no file is counted from it.
```

The first stops the whole count,
because no machine's name can be counted over refs that were not read.
The second is about one machine:
the other machines' lines still stand,
because each of those rests on a read that answered,
and the command exits nonzero so no reader takes the lines that answered for the whole count.
Both mask every ref the program named,
and every object id the count passed,
because a count's record holds no ref and no object id.

A ref whose object the checkout no longer holds stops that machine's count as a gone ref did,
and the other machines' lines stand:
git answers `fatal: unable to parse object: <the object id>`,
and the line carries that answer with the object id masked as `<a remote object>`.

The command exits nonzero when a read failed,
and `0` only when every count rests on a read that answered.

### `list-running-pi-runs-with-their-turns`

`--runs-folder`,
`~/temp/agent/pi-runs` by default.

```text
# a run that is working, one that has just started, and the count
qwen-review-lfs-push-uploads-every-object-the-remote-lacks: turns 97, feed written 0m 11s ago, up 35m 17s; pi-qwen-review-lfs-push-uploads-every-object-the-remote-lacks.service
optique-scaling-and-attribution-1: up 14m 56s, no run folder yet; pi-optique-scaling-and-attribution-1.service
25 Pi runs going now
```

The turns are the driver's own:
every `turn_start` record a run's feed holds.
The quiet is how long ago the feed was last written,
so a run that started and never took a turn shows beside one that is working,
and a feed nobody has written to for an hour shows as that hour.
It reads systemd's list of running units and the feeds under the runs folder,
and it ends and signals nothing.

### `list-runs-that-ended-since`

`--since`,
a time `Date.parse` reads,
such as `2026-11-12T10:00:00-05:00`,
and `--runs-folder`,
`~/temp/agent/pi-runs` by default.

```text
# --since=2026-11-12T14:27:15Z
2026-11-12T15:35:45.211Z	pi-driver-wait-check-1	idle	pi 0	First line of `README.md`: ...
19 runs ended since 2026-11-12T14:27:15.000Z
```

A run is one whose `summary.json` was written since that time,
oldest first,
and the line carries the reason the summary gives,
the status Pi left with,
and the head of the run's report,
which is its longest assistant message when a later short message replaced it as the last,
with its line endings made spaces.
A run folder with no summary is a run that has not ended,
and a name in the runs folder that is a batch list or a unit's output file is not a run:
neither is a failure of the read.

### `the-first-answer-of-every-run-started-since-a-time`

`--since`,
a time `Date.parse` reads,
such as `2026-11-12T10:00:00-05:00`;
`--runs-folder`,
`~/temp/agent/pi-runs` by default;
`--bound-milliseconds`,
which is `120000` unless the caller names another;
and `--print-every-left-out-name`,
which prints every name the read left out,
one to a line,
before the lines that count them;
without it the command prints those counts alone.

```text
# --since=2026-12-08T01:18:47.379Z --runs-folder=<a folder the round's fixtures make>
2026-12-08T01:18:47.379Z	inside-1	first answer 12956 ms, within the bound of 120000 ms
2026-12-08T01:18:47.379Z	over-1	first answer 142745 ms, over the bound of 120000 ms
2 Pi runs started since 2026-12-08T01:18:47.379Z: 2 answered, slowest 142745 ms, 1 over the bound of 120000 ms
the other half of the criterion, whether a run ended on a disk error, is list-runs-that-ended-since's reading of each run's summary.json
```

A run is one whose feed was made since that time,
oldest first,
two runs whose feeds were made in the same millisecond being ordered by their names,
and the line names when it started,
its time to its first answer,
and whether that answer is over the bound.
The run's start is the creation time of its `feed.jsonl`,
which is how the record counts the runs of an hour
(`doc/handover/agents-at-once-on-this-machine.md`,
line 838),
and its first answer is the `t` of the first `assistant` line of that feed,
the milliseconds from the run's start that every feed line carries.
The bound is the criterion's own:
"a Pi run gets no answer to its first prompt in 120 s" (`doc/handover/agents-at-once-on-this-machine.md`,
line 305).

A run that gave no answer is said in its own line:
one still going names how long it has been up,
and one that ended says so and leaves when and how it ended to `list-runs-that-ended-since`.
The other half of the criterion,
whether a run ended on a disk error,
is that command's reading of `summary.json`:
a level is judged on both,
and a reader who wants the two reads both commands with the same `--since`.
A name in the runs folder that is a batch list or a unit's output file is not a run,
and neither is a run folder whose feed is not written yet:
the line after the runs says how many of them the read left out,
one count per reason it was left out for,
and `--print-every-left-out-name` prints every one of those names as well,
one to a line with the reason beside it,
before those counts.
Neither is a failure of the read.
The command writes no file:
the readings a level's verdict rests on are the session's to write into the record it keeps.

### `report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer`

A Claude Code subagent that lives long reads its whole context again with every answer,
so a session replaces a merge owner once the context read with an answer passes a mark.
The owner set that mark on 2026-12-01 at 250,000 tokens,
with a brief of at most 1,500 words for the successor:

> So each merge owner writes a brief of at most 1,500 words for a successor,
> the session starts a fresh Sonnet agent from it,
> and the session replaces that agent again whenever the context it reads with an answer passes 250,000 tokens,
> which a script reads from the agent's transcript.

(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The owner's word of 2026-12-01T21:49:17-05:00 on which runtime is preferred,
and the answer on who merges",
lines 6245 to 6248.)
The page's own measurement of what the mark buys is at lines 6225 and 6226:
"Had no answer read more than 250,000 tokens,
the context read would have been 45% to 47% of what it was".
This command is the reader that quote calls a script:
it lived under `~/temp/agent/` until issue 6876 gave it a place in this package,
where the day-old cleaner no longer takes it.

The mark is the caller's:
the command holds no figure of its own,
because the number is the owner's answer to the session,
and the unit that runs the command carries it.

Without `--mark-tokens` it reports one line per transcript,
and exits 0.

```text
# a-merge-owner.jsonl a-session-with-no-usage.jsonl an-owner-below-the-mark.jsonl
a-merge-owner.jsonl | answers 2 | read in all 0.6 M | newest answer read 311 k | lines not json 0
a-session-with-no-usage. | answers 0 | read in all 0.0 M | newest answer read 0 k | lines not json 0
an-owner-below-the-mark. | answers 1 | read in all 0.1 M | newest answer read 121 k | lines not json 0
```

A line names the transcript by its file name cut to 24 characters,
the answers it holds,
the whole read in millions to one decimal,
the newest answer's read in whole thousands,
and the lines that are not JSON.
An answer is one row per `message.id`,
whose `type` is `assistant` and whose `message` holds a `usage`,
and its read is `input_tokens` plus `cache_creation_input_tokens` plus `cache_read_input_tokens`:
the tokens the answer wrote are not the context it read.
A message id repeats because a resumed or forked session writes the rows it inherited again,
and a line that is not JSON is a write the transcript has not finished.

With `--mark-tokens`,
`--bound-seconds`,
`--period-seconds`
(120 by default,
the session's own pause) and the transcripts,
it waits until one transcript's newest answer has read more than the mark,
naming that transcript and its counts,
and exits 0;
at the bound it says that none passed it and exits 1.

```text
# --mark-tokens=250000 --bound-seconds=3600 /sessions/a-merge-owner.jsonl
PAST THE MARK: a-merge-owner.jsonl read 311 k tokens with its newest answer, of 2 answers, 0.6 M in all, mark 250000
```

```text
# --mark-tokens=250000 --bound-seconds=3 --period-seconds=1 /sessions/an-owner-below-the-mark.jsonl
no transcript passed 250000 tokens before the bound of 3 seconds
```

A transcript that cannot be read stops the command with one line naming the file and the operating system's reason,
and exits 2 with no count reported at all,
because a count of zero answers reads as an agent that has answered nothing:

```text
# /sessions/no-such-transcript.jsonl
/sessions/no-such-transcript.jsonl: the transcript could not be read (ENOENT: no such file or directory, open '/sessions/no-such-transcript.jsonl')
```

It reads token counts alone.
No message's text is read out,
kept or printed,
and a line the parser refused is counted without the parser's own message,
which quotes the text it could not read.
A transcript holds every word a subagent read and wrote,
which is why no saved session is opened for any purpose,
and why the tests hold rows written by hand.

### `wait-for-a-unit-to-become-active`

`--unit`,
the unit as systemd names it,
with or without `.service`;
`--deadline-seconds`,
which is required;
and `--period-seconds`,
five by default.

```text
# --unit=launch-agents-batch-round-290 --deadline-seconds=5
launch-agents-batch-round-290.service: active after 0s, 1 look
```

It exits `0` when the unit came up and `1` when the deadline passed without it,
saying what the unit was doing then,
which is the state a coordinator needs before watching a batch it has just asked for.
Every wait is the shorter of the period and what the deadline leaves,
so the command ends on its own,
and it asks the manager only for the unit's state:
it ends nothing.

### `list-running-units-whose-worktree-is-gone`

`--checkout-folder`,
the checkout whose worktrees the launcher makes (this folder by default),
and `--unit-pattern`,
the units to look at (`pi-*` by default).

```text
# --checkout-folder=/repo
GONE /repo/.claude/worktrees/pi-gone
3 running units, 1 without their worktree
```

A unit without its worktree cannot commit where a reader looks for its work,
and it holds its pool slot until its own bound ends it,
so this is the line a coordinator acts on.
The worktree's name comes from `worktreeFolderOf`,
the one place that names worktrees.

### `print-the-final-report-of-the-newest-run-of-each-agent`

`--agent`,
repeatable,
one block per agent;
`--runs-folder`;
`--lines`,
how many lines of each final message (30 by default);
and `--width`,
how much of each line (420 by default).

```text
# --agent=copy-route --agent=never-run
=== copy-route-1: idle, 40 turns
the work is done
and pushed
=== never-run: no finished run
```

The newest attempt of an agent's name that wrote a summary is the run it reads,
so an attempt still going is not mistaken for one that finished,
and the report is the head of the longest message the summary kept,
which is `longestAssistantText` when a later short message replaced it as `lastAssistantText`,
else `lastAssistantText`.
`lastAssistantText` holds the whole last assistant message the driver heard,
so a report a run wrote to its own file is still read from that file,
and a run whose report a later notice's answer replaced is read whole by `print-the-whole-final-message-of-a-run`,
below.

### `print-the-whole-final-message-of-a-run`

`--run-folder`,
repeatable,
one block per run folder;
`--agent`,
repeatable,
the newest finished run of each agent named;
and `--runs-folder`,
`~/temp/agent/pi-runs` by default.

```text
# --agent=copy-route --agent=a-round-that-wrote-no-file
=== ~/temp/agent/pi-runs/copy-route-1: idle, 40 turns, 4,812 characters
the work is done,
the branch is pushed,
and these lines are of the report the run ended with.
```

The summary keeps `lastAssistantText` as the last assistant message the driver heard,
whole,
and `longestAssistantText` as the longest message the run said since its last prompt
when a later short message replaced it,
so the report survives an answer to a later notice.
This reads the longest assistant message since the last prompt the driver delivered,
out of the Pi session file the summary names:
a run that answered a notice after its report still prints the report,
and a resumed session does not print an earlier run's longer report.
The session file is the one a review's last message is saved from
(`src/last-message-of-a-review.ts`).
A run whose summary names no session,
whose session file is not there,
or whose session holds no assistant message is answered with one line naming the run and why,
on standard error,
and the command exits `1`,
which still leaves the other runs named printing.
Nothing here starts,
signals or writes a run.

### `list-unmerged-branches-of-finished-rounds`

`--runs-folder`,
`~/temp/agent/pi-runs` by default,
and `--checkout-folder`,
the checkout the `git` calls are made in (this folder by default).

```text
# nothing else
UNMERGED: a-round (feat/a-round, 2 runs ended)
UNMERGED: another-round (feat/another-round, 1 run ended)
2 of 7 finished rounds have a branch no merge on origin/main names
```

A round is finished once one of its run folders holds a `summary.json`,
and its branch is the one its own prompt names between backticks,
which is the line the launcher's prompt carries and the reading a hold already makes
(`src/rounds-that-merged.ts`).
A merge is the merge commit on `origin/main` whose message holds `Merge branch '<branch>'`,
so a cherry-pick or a squash is not a merge here,
which is the same reading `hold-a-batch-until-every-named-round-has-merged` and
`wait-for-the-rounds-a-session-acts-on` make.
The command fetches `origin` first;
a fetch that failed is one line on standard error and the merges are read as the last fetch left them.
A finished round whose prompt names no branch cannot be checked at all:
it is named on standard error and the command exits `1`,
because a round silently left out of a merge list is the state this command exists to end.
It starts,
ends and merges nothing.

### `send-a-note-to-each-run-named`

`--name`,
one entry's name in the inbox;
`--text`,
a file holding the note;
and `--run-folder`,
repeatable,
one per run.

```text
# --name=a-correction.txt --text=~/temp/agent/note.txt --run-folder=~/temp/agent/pi-runs/a-round-1
PUBLISHED: ~/temp/agent/pi-runs/a-round-1 a-correction.txt (312 characters)
```

The note is written under a dot name and then renamed,
which is the order the section "Files a run writes" promises every sender of a message,
so a note is never read half written.
A run folder that holds no `feed.jsonl` is refused:
the driver refuses a run folder that already holds anything,
so a note published between the launcher making the folder and the driver starting stops the start,
which is what issue 6566 met on 2026-11-27.
A run that refuses the note is one line on standard error and the other runs named still take it,
and the command exits `1` when any refused.
A name with a leading dot,
a name holding `/`,
and a name already standing in the inbox are each refused rather than written over.
When the rename onto the note's own name fails,
the dotted file it wrote is removed,
so the inbox keeps no entry that would block the next note of that name,
and the command names the run that did not get its note and exits `1`.
The note's own words are kept exactly as the file holds them:
a note is a prompt.

### `list-the-notes-a-run-was-sent-and-whether-pi-took-each`

`--run-folder`,
repeatable.

```text
# --run-folder=~/temp/agent/pi-runs/a-round-1
=== ~/temp/agent/pi-runs/a-round-1
TAKEN: a-correction.txt as steer after 312 s
KEPT: a-second-note.txt is not taken after 640 s: the agent is already processing
WAITING: a-third-note.txt stands in the inbox and the feed holds no line for it yet
```

The driver writes one `inbox` line in the run's feed for each note it looked at
(`src/watch-pi-run.ts`):
the entry's name,
the form it was sent in,
whether Pi took it,
and why not when it did not.
A note Pi kept aside is a note the round never acted on,
and a note that stands in the inbox with no line yet is one the driver has not looked at,
so a session that steered a round reads this rather than assuming the round took the correction.
Its branch is not steered by the check:
nothing here starts,
ends or steers a run.

## The functions issue 6370 lists, and who owns each

Issue 6370 asks one of two things of each scratch function a coordinating session uses to launch and to watch and clean up,
and each of its seven is answered here beside the commands above.
Four are a tested command of this package,
which is a section above.
Three are dropped,
and each of those gives the package that owns it instead.

- The whole final report from a session file:
  `print-the-whole-final-message-of-a-run`,
  above.
- Finished branches an integration lacks:
  `list-unmerged-branches-of-finished-rounds`,
  above.
- Inbox-note delivery and its check:
  `list-the-notes-a-run-was-sent-and-whether-pi-took-each`,
  above.
- Sending one note to runs:
  `send-a-note-to-each-run-named`,
  above.
- Worktrees holding local-only work:
  `remove-finished-worktrees` answers it and is not built again here.
  A run's worktree is removed only when `git status` holds nothing uncommitted,
  and the line says the worktree is kept for the entries it holds
  (`src/finished-worktrees.ts`,
  `decideWorktree`).
  A worktree no run folder claims is the one exception,
  with the owner's own answer of 2026-12-02 for it,
  and every branch is kept in both.
- Cleaning build trees of ended runs:
  not built here.
  The build trees of this repository's worktrees are `package/cargo-shadow/cli`'s,
  which walks the cargo build base and removes the tree of every workspace that is gone,
  under the bar it keeps for its own removals
  (`package/cargo-shadow/cli/README.md`,
  section "Keeping the build folders lean");
  a second cleaner here would delete directories that tool cannot prove gone and would have no bar of its own.
  What this package does own is the one clean that belongs to a removal:
  `remove-finished-worktrees --clean-folder=target --clean-word=cargo --clean-word=clean`
  runs the command in that folder inside each worktree before it removes it,
  so an ended run's build tree goes with the worktree that held it.
- Rescue snapshots:
  not built here.
  A rescue snapshot is the Git wrapper's,
  `package/git-policy/cli`,
  and its removal takes one for every linked worktree whose records the removal would take with it,
  before `git worktree remove` runs,
  settling it later into the notices a person must see
  (`package/git-policy/cli/src/native/worktree/worktree_removal_rescue.rs`,
  the module's own "What" note);
  a snapshot taken by this package would be a second copy of a record that package settles.
  The removal here runs `git worktree remove` as the `git` the session has,
  which the launcher has already asked to be that package's wrapper
  (the section "The git a session would run"),
  so the snapshot is taken by the program that owns it and not by a second copy of the rule.

## Command line

`drive-pi-subagent` takes these options,
each written as `--name=value`:

- `--run-folder`:
  the folder this run writes to.
  Use a new one for each run.
- `--working-folder`:
  the folder Pi starts in.
- `--prompt-file`:
  the first prompt.
- `--scratch-folder`:
  the folder this run's launcher made for the work it writes outside the worktree.
  The driver puts one line naming it above the brief's own text,
  and says the same folder on the feed as a `scratch-folder` line,
  so the folder a run writes in is the folder its launcher clears.
  A launcher always hands it,
  and a driver started by hand is handed none:
  then the first prompt is the brief's text as it stands,
  and a brief names the folder as every brief did before.
  A path that is not absolute is refused,
  because the run writes there whatever folder it starts in.
- `--provider` and `--model`:
  what Pi runs on.
  A pool that takes no new run accepts neither of them,
  so a run naming such a pair is refused before Pi starts and before anything reaches the run folder,
  and the driver exits `5`.
  The refusal names the pool,
  the reason its `closed` field gives,
  and the open pools a run that names no model of its own may take instead,
  in the table's order,
  and `PI_RUNS_POOL_LIMITS` gives a closed pool room again for one command.
  A provider and model that belong to no pool are not refused:
  a stand-in and an audit's account are outside every pool.
- `--wall-seconds`:
  how long the run may last.
  A value above the time one task has to fit in is refused before anything is made,
  and the refusal names the limit
  (`TASK_TIME_LIMIT_SECONDS` in `src/run-settings-of-one-run.ts`,
  rules `A1T` and `1HR` of the `pi-as-subagent` skill):
  split the brief into one run for each result.
  It bounds Pi's start-up,
  every answer the driver waits for,
  and the watch,
  so a Pi that never answers still ends at this limit.
  A value whose milliseconds would be infinite is refused,
  because a deadline of `Infinity` is no deadline.
- `--no-enforce-task-time-limit`:
  lets this one run last longer.
  It is for one task that cannot be split.
  The worktree launcher takes the same option,
  and an entry of a batch list says `"noEnforceTaskTimeLimit": true`.
  A run a slower pool gave more time than its caller asked for carries it by itself.
- `--idle-seconds`:
  how long the driver stays up for a new steering message after Pi comes to rest.
  It is optional and defaults to `0`,
  so a settled run ends without waiting for a new message.
  A message already in `inbox/` still goes first,
  and work the run left running or a pending retry still keeps it up.
  A failure Pi settled on still determines the ending if it is not recovered.
  Use a positive value to leave time for a new message.
- `--last-stretch-seconds`:
  seconds before the wall clock ends at which the run is sent the last-stretch steering message,
  naming the minutes left and asking it to commit,
  start nothing long,
  end its rented machines and write its report as the last message.
  It is optional and defaults to one fifth of the run's wall clock,
  never more than `LAST_STRETCH_CEILING_SECONDS` in `src/last-stretch-constants.ts`,
  901 s,
  the measured 95th percentile of the longest tool call of a finished run
  (the longest was 1,260.2 s).
  So a 10,
  30 or 60 minute run gets 120,
  360 or 720 s,
  and a run of several hours gets 901 s.
- `--report-reserve-seconds`:
  seconds before the wall clock ends that the driver keeps for the report.
  From that moment until the report comes or the wall clock ends,
  a tool call still open is aborted over RPC and a prompt asks for the report,
  saying which call was cut and what it was,
  at most `REPORT_RESERVE_CUT_ROUNDS` rounds so a run that starts one call after another is not sent a message for each.
  It is optional and defaults to one fifteenth of the run's wall clock,
  a third of the last stretch's share,
  never more than `REPORT_RESERVE_CEILING_SECONDS` in the same file,
  300 s,
  above the longest last message of a measured finished run plus its exit time,
  186.7 s and 29.4 s.
  So 10,
  30 and 60 minute runs get 40,
  120 and 240 s,
  and a run of several hours gets 300 s.
  It must be below `--last-stretch-seconds`.
  A run whose wall clock is no longer than its last stretch,
  or not finite,
  notices neither.
- `--turn-cap`:
  how many model turns the run may start.
  An attempt of Pi's own automatic retry is a turn too,
  so a cap that leaves no room for Pi's retry budget ends a run as `turn-cap`.
  When a quarter of the cap is left (one quarter derived from measured runs in `TURN_STRETCH_SHARE_DIVISOR`),
  the run is sent one steering message naming the turns left,
  counted on turns other than Pi's own automatic retry attempts so retries alone never draw it.
  A run that has settled gets none,
  and neither does one whose cap is so small that the answer to the message would be its last turn
  (`TURNS_THE_TURN_STRETCH_NEEDS`).
  When the cap is reached,
  the driver cuts any call still open,
  asks for the report,
  takes one answer bounded by the wall clock or the report reserve ceiling,
  and ends the run `turn-cap` with the report in its summary.
- `--session`:
  a session file to resume.
  Resume it under the name and branch of the run it comes from:
  the session keeps its shell in the worktree it was started in,
  so a run that resumes it under another name edits and commits in the old worktree and leaves its own empty
  (met twice on 2026-12-15).
  It stays one argument,
  so a path holding spaces is safe.
- `--retry-cap`:
  how many attempts follow a model error another attempt may fix,
  three by default,
  which is the `retry.maxRetries` default Pi's own automatic retry uses.
  It is a whole number,
  and zero is allowed:
  a run with no attempts ends on its first error,
  as the driver did before it retried anything.
  It bounds no 429 at all:
  a rate limit,
  a concurrency limit and a quota are Pi's own retry's to answer.
- `--retry-base-seconds`:
  the wait before the first attempt after a model error,
  two seconds by default,
  which is the `retry.baseDelayMs` default Pi's own automatic retry uses.
  The wait doubles with each attempt and never passes a minute.
  It shapes only the errors the driver owns,
  which a 429 is not.
- `--start-pause-seconds`:
  the wait before Pi is started again after a start ended before its Pi took the prompt,
  ten seconds by default.
  It bounds only that pause:
  how many starts a run makes,
  and the time they share,
  are the driver's own constants,
  and the section "A Pi that exits before it takes the prompt" names both with their reasons.
- `--pi-argument`:
  one more word for Pi's command line.
  Repeat it for more words.

`--run-folder`,
`--working-folder`,
`--prompt-file`,
`--provider`,
`--model`,
`--wall-seconds` and `--turn-cap` are required,
so a run is always bounded.
A run that ends on its own terms exits `0`,
a run refused because its pool takes no new run exits `5`,
and any other failure exits `1`.
Putting the run away has its own bound after the wall limit:
the last two answers,
Pi's stages of leaving,
and the feed's last write,
each with a limit of its own,
so a run ends even when Pi answers nothing at the end.

`pi` must be on `PATH`,
and the `git` this session would run must be this repository's policy wrapper.
The driver does not ask that itself:
the launcher that builds the session's environment asks it,
once,
before it makes anything
(see the section "The git a session would run").

### `keep-the-list-of-github-runs` and `wait-for-a-github-run`

One program asks GitHub for this repository's newest runs and writes them into one shared list,
so every session and agent reads that list instead of spending the account's 5,000 calls an hour.
The list lives under the user's state folder and never in a scratch folder:
`$XDG_STATE_HOME/pi-github-runs/runs.txt`,
or `$HOME/.local/state/pi-github-runs/runs.txt` when `XDG_STATE_HOME` is unset or empty.
Its first line is `# asked <ISO time>; id status conclusion | workflow | branch | commit | event | created | updated | attempt`,
then one line per run newest first,
at most 1,000 runs.
The last field is the run's `run_attempt`,
which grows when the run is started again;
a line written before this field was added counts as attempt one.
A run that is not over is followed until it is over,
also when newer runs push it off GitHub's first page.
The file is replaced whole by a rename,
so a reader never sees half of a list.

`keep-the-list-of-github-runs` takes:

- `--repository=<owner/name>`:
  the repository whose runs are listed,
  `Aquaticats/Monochromatic` by default.
- `--file=<file>`:
  the shared list's file,
  the one under the user's state folder by default.
- `--seconds-between-asks=<n>`:
  seconds between two asks of GitHub,
  30 by default.

It asks at once and then every `--seconds-between-asks`.
An ask that fails is logged on standard error and the next ask goes on,
so a refusal or an outage delays the list rather than ending its writer.

An ask for one run that fails leaves its line as it is,
and the next ask tries again;
only a run GitHub no longer has is marked `completed unknown`,
since nobody can wait for it.

Start it as a user unit with these caps:

```sh
# run from anywhere
systemd-run --user --unit=keep-the-list-of-github-runs --slice=agent-work.slice --collect --expand-environment=no --property=MemoryMax=600M --property=CPUQuota=50% --property=TasksMax=80 --property=IOWeight=1 --setenv=HOME="$HOME" --setenv=PATH="$HOME/Monochromatic/.cache/chromapm-bin:/usr/bin" --working-directory="$HOME/Monochromatic" node "$HOME/Monochromatic/package/pi-shared/subagent-driver/src/keep-the-list-of-github-runs.ts"
```

`wait-for-a-github-run` takes one of `--run=<id>` or `--commit=<hash>`:

- `--run=<id>`:
  the run's number,
  for a run whose number is known.
- `--commit=<hash>`:
  a full or short commit hash,
  for the run of a workflow and branch whose commit is,
  or contains,
  that commit.
- `--workflow=<name>`:
  the workflow a `--commit` wait follows,
  `push-checks` by default.
- `--branch=<name>`:
  the branch a `--commit` wait follows,
  `main` by default.
- `--deadline-seconds=<n>`:
  how long the wait may take,
  required.
- `--file=<file>`:
  the shared list's file,
  the one under the user's state folder by default.
- `--period-seconds=<n>`:
  seconds between two looks at the list,
  5 by default.
- `--seconds-between-asks=<n>`:
  seconds between two asks of the writer,
  shared with `keep-the-list-of-github-runs` so a wait matches a custom ask interval,
  30 by default.

Give one of `--run` and `--commit`;
giving both or neither is refused.
Use `--commit=<hash>` for the push run a change on `main` starts:
pushes to `main` share one concurrency group,
so a newer push replaces the waiting run before any job starts,
and the run of the change's own commit can end `cancelled`.
For an exact run whose number is known,
use `--run=<id>`.

While the list says a run is not over,
the wait asks GitHub nothing.
When the list says the run is completed,
the wait asks GitHub once for that run's `run_attempt` and `status`.
It believes the list only when the list's entry is no older than GitHub's answer:
its attempt is at least the answered attempt and GitHub answers `completed`.
When GitHub says the run has started again,
with a newer `run_attempt` or a status other than `completed`,
the wait goes on without asking GitHub again,
until the list carries that attempt completed;
the run's line it prints then names the attempt in its last field.
When GitHub does not answer that one request,
the wait says so on standard error and goes on by the list as before.
A run the list calls completed is believed only after that one check,
so even a successful run asks GitHub once;
it asks nothing more while waiting and reads no jobs of a successful run.
When the list's completed entry is believed it prints the run's line on standard output,
and ends `0` when the run succeeded and `1` when it completed with another conclusion.

A `--commit` wait looks at the runs a push started for its workflow and branch in the shared list,
in ascending run-number order.
A run somebody started by hand is passed over,
because it can hold a single check.
It checks in the local repository whether a run's commit is,
or contains,
the asked commit,
by plain `git` from `PATH`.
When the local repository does not know the asked commit yet,
it says so plainly and ends `4`.
When the local repository does not know a run's commit yet,
it names that absence once and passes that run over.
The first covering run that is not `cancelled` is the one waited for.
A covering run that ended `cancelled` is passed over,
and one line on standard error says which run replaced it by the next covering run;
two cancelled covering runs in a row say both replacements.
When no covering run is listed yet,
the wait goes on looking at the list,
since GitHub lists a run some seconds after the push.
A run whose commit does not contain the asked commit is passed over.
A red covering run prints the same line,
the same named red checks and the same status `1` as a wait for its run number,
and a completed covering run gets the same one check with GitHub before it is believed.
When the deadline passes while no later run covers the commit,
the deadline line names the last cancelled run,
so a run somebody cancelled by hand with no later run is not waited for silently.
A `--run` wait whose run ended `cancelled` as a push run of a branch prints one line saying how to wait for its commit with `--commit` instead.

When the run ended with a conclusion other than `success`,
after the run's line it asks GitHub once for the run's jobs
and reads the logs of the jobs that say what is red.
For a `push-checks` run,
whose last job `one status for this commit` names every red check,
it prints every red check by name with its job's number and a few lines that say what is red:
a Rust test's name and panic line,
a Clippy error and its place,
or a package task's `red` summary and its error.
The status job's record steps map each check to its job,
so a job that ended `success` because a Namespace leg's red was hidden behind `continue-on-error` is still read.
A unit test that prints sample `##[error]` output is not taken for a cause.
For a run of another workflow without that last job,
it lists the failed jobs and their failed steps,
says when a step failed inside a job that ended `success`,
and prints the first lines of the failed job's log that say what is red.
Beside each job the red answer names by its number,
it prints the command that repeats that job:
`gh run rerun --job <number> --repo <owner/name>`.
That command names one job because `gh run rerun <id> --failed` misses a job that was red inside a step but carried on after an error and ended `success`.
When GitHub does not answer,
it says so on standard error and still ends `1`,
as before.
Only the end of a red run asks GitHub for its jobs and logs;
a successful run asks only the one completed-run check.
When the list is absent,
or its first line is older than `STALE_ASKS_IN_A_ROW` asks in a row should take,
three asks by default,
it starts `keep-the-list-of-github-runs` once as the `keep-the-list-of-github-runs` user unit through `systemd-run`,
with the command it prints on standard error in one line.
That command is built once beside the list's own module from the caller's `HOME`,
the writer entry,
the list file,
and a `PATH` of the checkout's `.cache/chromapm-bin` then `/usr/bin`,
so the unit finds `node` and `gh`.
The unit name is the owner:
a refused start counts as the start that succeeded when `systemctl --user is-active` answers `active` or `activating` for the unit,
so several waits that find the list stale together lead to one writer,
and a refusal whose unit is not active ends as refused.
A started writer gets the same time a stale list has today,
`STALE_ASKS_IN_A_ROW` asks,
before the list counts as stale again.
After that grace it asks whether the writer's unit runs.
While it does,
the wait goes on until its deadline and says once why:
GitHub refuses every ask for up to an hour when the account's asks are used up,
and the writer goes on asking.
Only when the unit is gone does the wait end `2` and say since when nobody has written the list and how to start the writer.
A fresh list starts nothing.
A refusal of `systemd-run` is shown with its words and the command to type;
a run inside a guarded Pi subagent whose stand-in refuses `systemd-run` ends `2` as before,
with what was refused.
The deadline counts on while the writer is started,
and when it passes before the run is over the command ends `3` and says so.

```sh
# run from anywhere
node "$HOME/Monochromatic/package/pi-shared/subagent-driver/src/wait-for-a-github-run.ts" --run='<id>' --deadline-seconds=3600
node "$HOME/Monochromatic/package/pi-shared/subagent-driver/src/wait-for-a-github-run.ts" --commit='<hash>' --deadline-seconds=3600
```

The two commands' unit tests are `src/github-runs-list.unit.test.ts`,
which runs both with a stand-in `gh` and a stand-in `systemd-run` on `PATH`,
covering a new run,
a run that ends,
a run pushed off the first page,
an ask that fails,
a list that stands still,
the writer started for an absent or stale list,
two waits leading to one writer,
a refused start,
a stale list still stale after the start,
a stale list whose writer still runs,
a fresh list that starts nothing,
and the deadline.
`src/wait-for-a-github-run-shows-what-is-red.unit.test.ts` covers the red-run report with saved excerpts of two real
runs under `src/github-run-failure-fixtures/`,
including a check on a job that ended `success`,
the Rust test panic of another workflow,
a step that failed inside a job that ended `success`,
a GitHub ask that failed,
a GitHub completed-run check that failed,
a successful run
that asks GitHub once and reads no jobs,
and the command repeating each named job.
`src/github-runs-list.unit.test.ts` also covers a run the list calls completed after GitHub says it started again:
the wait goes on,
names the attempt,
asks GitHub once,
and asks no more while the stale completed line stands.
`src/wait-for-a-github-run-shows-what-is-red.unit.test.ts` also covers `--commit` against a real throwaway repository and the shared list:
the run of the very commit,
a covering run whose list entry says completed after GitHub says it started again,
a replaced run followed by one that contains the commit,
two replaced runs in a row,
a run listed after the wait starts,
another branch or workflow passed over and the workflow and branch options,
a run that does not contain the commit,
a run started by hand,
a red covering run with its named checks,
the deadline naming the last cancelled run,
an unknown commit,
both `--run` and `--commit` given,
and neither given.
No test reaches GitHub,
no test reaches a real user manager,
and no test waits longer than the options make it wait.


## Files a run writes

- `feed.jsonl`:
  one line per event worth watching,
  as it happens.
  A `scratch-folder` line names the folder the run's launcher made,
  which is where everything the run writes outside its worktree goes,
  and it is there only for a run a launcher named one.
  A `tool_end` line keeps only a preview of what the tool answered,
  and an answer of the run's own `process` tool that names processes also gets a `processes` line holding it whole,
  because the driver reads those answers to tell whether work of the run's still runs,
  and text cut inside a JSON string cannot be read back.
  A `tool_start` line of an `edit` or `write` call also carries the `path` the call named,
  whole,
  because the args preview is cut at `FEED_PREVIEW_CHARACTERS.toolArguments`,
  and a `write` that names its text before its path loses the path there
  (`src/whole-path-of-a-call.ts`).
  A `main-checkout-guard` line says which folders the run's guard holds,
  or that it holds none and why
  (the section "The main checkout is read-only for a run").
- `ended-commands.jsonl`:
  one line per shell command the driver ended for writing no byte past the idle limit
  (the section "A command that writes no byte is ended").
  Each line holds the tool,
  the call's identifier,
  the command,
  the root process number,
  and the open,
  idle and limit times.
  The driver appends the line before it kills the process,
  so the extension that rewrites the call's result finds it.
  Absent while the run ended no command.
- `overdue-call.txt`:
  one line per tool call this run held open past the limit the finished runs give,
  as the watch names a stuck call
  (the section "What names a run with no watch running").
  Absent while every call stays inside that limit.
  The driver appends to it while the run goes,
  so a reader takes whole lines only,
  and it is never written to the feed,
  which keeps the quiet a reader of the feed sees truthful.
  The driver says each of those lines on its own standard error as well,
  with the run's folder name in front of it,
  so the run's unit journal names a stuck run without anyone opening the folder
  (the section "What names a run with no watch running").
- `pi-plugins-refresh.txt`:
  every line the refresh of the built Pi plugins owed a reader,
  from both checks a start makes
  (the section "The built files Pi loads"),
  because a batch entry that succeeded keeps nothing of what it printed;
  absent when the refresh owed none.
  The launcher writes it before the driver starts,
  so the driver's check for an earlier attempt's records leaves it out
  (`isARecordOfAnEarlierAttempt` in `src/write-summary.ts`).
  From the merge `8a5b19f582` on 2026-11-30 until `ff81032163` the check counted it,
  and every start whose refresh owed a line was refused before Pi started
  (issue 6746).
- `bin/`:
  the folder holding the run's own `podman`,
  a link named `podman` to the package's `hand-a-podman-command-to-the-manager` entry
  (`src/podman-for-a-run.ts`),
  and `account-podman.json`,
  which names the account's own `podman` the launcher or driver resolved from the session's path,
  with the `bin` folder put first on the `PATH` of every unit of the run and on Pi's `PATH`;
  that entry hands the command to the account's manager and refuses one that would reach a container another run owns
  (the section "The unit is started with the checkout read-only" states what it refuses and the status a refusal ends
  with).
  The link's mode is left alone,
  because `chmod` on its path would change the entry file's mode in the checkout,
  and a symbolic link's own permission bits do not decide whether it runs.
  The launcher makes it just before it asks for the unit and the driver makes it too when a run starts without one,
  so the driver's check for an earlier attempt's records leaves it out
  (`isARecordOfAnEarlierAttempt` in `src/write-summary.ts`).
- `session.json`:
  the record of the Pi session file this run keeps,
  written as soon as Pi's own `get_state` answer names it,
  which is before the prompt and before any work a kill could take.
  It is a small JSON object.
  Its one field is the path of that session file:
  `{"sessionFile": "<path>"}`.
  It is written under a random name and created rather than opened,
  then renamed into place,
  so a reader sees a whole record or none.
  A run whose unit was killed wrote no `summary.json`,
  and this is what a later start reads to continue that run's conversation
  (the section "Continuing a run whose unit was killed").
  A run's second Pi start makes a session file of its own and the record takes that one's place,
  because the run folder belongs to that run alone.
- `summary.json`:
  appears whole and last,
  so its presence means the driver has finished.
  A folder holds one summary and no run writes over one:
  the file takes its name by a link of a file already written whole,
  so a name that is taken makes the run refuse instead of replacing the record there.
  That file is written under a name of its own made from random bytes
  and created rather than opened,
  so a writer killed between two of its steps leaves a name no later write can derive or truncate.
  `piExit` is there only when Pi's exit was seen,
  and the driver looks once more at the process before it writes the summary,
  so a run whose Pi left after the ending's own bounds still carries its exit
  and is never recorded as `pi-not-stopped`.
  `lastAssistantText` holds the whole last assistant message that held words,
  and `longestAssistantText` is there only when a later message replaced a longer one as the last,
  so a report that a one-paragraph answer to a notice replaced is still in the summary
  (issue 6337).
  `feedProblem` names why the feed is incomplete when it is,
  `workProblem` says what the driver could not read when it asked what the run left running,
  `modelError` carries what the model said when the run ended on it,
  `piRetryGaveUp` carries what Pi's own automatic retry reported when it gave up on that error,
  `asksToGoOn` names each refusal for size the driver answered by asking the session to go on,
  with the compaction Pi finished after it,
  `askToGoOnProblem` says why a run that asked ended on that refusal anyway,
  `compactionProblem` carries what Pi reported of a compaction that kept the prompt waiting,
  `piStartAttempts` says how many times Pi was started,
  `piStartFailures` holds every start that ended before its Pi took the prompt,
  each with its exit,
  the pause that followed it and the last lines Pi printed,
  `piStartStoppedBy` names the bound that stopped the starts when none of them took the prompt,
  `startThatEndedWithoutARun` holds the waits that ended a start before the prompt was taken,
  each with its bound,
  how long it had waited,
  why no run happened,
  and what to do next,
  `endedUnits` names every scope and unit the driver ended through its control group's `cgroup.kill` or `systemctl --user kill --signal=SIGKILL`
  when the run ended,
  and is absent when it ended none,
  `lastStretch` is present once the last-stretch steering message went,
  with `beganMilliseconds` and,
  when a call was still open at the report reserve and was cut,
  `cutCalls` listing each call's tool,
  call identifier,
  command or arguments preview and how long it had been open,
  `reportAfterCallCut` is present when a call was cut and is true only if an assistant message that said words came after it,
  so a reader tells a report the run wrote from a rescued one,
  `turnStretch` is present once the turn-cap steering message went,
  with `beganMilliseconds` and `turnsLeft`,
  `turnCapCutCalls` lists the calls cut when the turn cap was reached,
  and `reportAfterTurnCap` is present when the cap was reached and is true only if an assistant message that said words came after
  the report was asked for,
  and `endReason` keeps its meaning for a run that reported in time,
  plus `cpuThrottling` with the unit's quota,
  throttled periods of total periods and seconds throttled when the unit was throttled
  (the section "A start that ended without a run"),
  and `retries` and `rateLimitErrors` count what the driver retried and what the run met of the failures the
  coordinator measures apart.
  `markdownLineBreaks` is the one line the launcher's Markdown step reported after the unit ended,
  written into the summary by replacing it whole and atomically;
  it is absent for a run without a worktree of its own and for a run whose branch changed no Markdown
  (the section "The Markdown line breaks a run left").
  `packageLock` is the one line the launcher's package-lock step reported after the unit ended,
  written the same way;
  it is absent for a branch whose manifests and lock agree or for a run without a worktree of its own
  (the section "The package lock a run's branch owes").
- `start-ended-without-a-run.txt`:
  the line a start that ended without a run leaves,
  which is the same line the driver prints and the launcher prints,
  and the only record a start that ended before the driver could write a summary leaves.
  It names the wait that ended the start,
  the bound that wait is given,
  how long it had waited,
  why no run happened,
  and what to do next.
  It is written under its own name and never over one an earlier attempt left.
- `stderr.log`:
  Pi's standard error.
  A run whose Pi is started more than once adds each start's output to this one file,
  in the order the starts were made,
  and the summary's `piStartFailures` reads the lines of the start each one is about.
- `temporary-files-pi-wrote/`:
  where Pi's tools keep what is too long for a tool result.
  Pi writes those files under `os.tmpdir()`
  (`dist/utils/output-files.js` in Pi 1.5.2),
  which is `/tmp` unless a variable names another folder,
  and rule `ATH` keeps scratch out of `/tmp`.
  The driver makes this folder after it has checked that the run folder holds nothing of an earlier attempt,
  gives it mode `0700`,
  and starts Pi with `TMPDIR`,
  `TMP` and `TEMP` naming a short path that stands for it,
  so no caller passes `TMPDIR` by hand
  and a program that binds a unix socket under its temporary folder has a path short enough for the socket
  ("Why a run is handed a short path to its temporary folder").
  A run folder that is not there yet is made by this `mkdir` too,
  at `0700` for the same reason,
  because `mkdir` applies its mode to every folder it creates;
  a launcher makes the run folder first at the default mode,
  so this reaches a driver started by hand.
  A link planted under the folder's name is refused rather than followed:
  the driver makes the folder,
  reads the name without following anything,
  and refuses a link or anything else that is not a folder before it sets any mode through that name.
  An entry traded for a link between that reading and the mode set is not covered:
  the call that would set the mode on an opened folder,
  `FileHandle.chmod`,
  is refused by this machine's Node,
  which runs with the permission model,
  so a folder outside the run folder can become Pi's only if somebody swaps the entry in that moment.
  A run that cannot make the folder stops before it starts Pi,
  with `TemporaryFolderNotMadeError` naming the folder and what the operating system answered.
  The folder is kept once the run ends:
  the run's session transcript names the files in it,
  so a reader follows those paths to what Pi kept.
  The folder is one entry of the run folder like any other,
  so a run given the folder of an earlier attempt is refused,
  and its name says what it holds to whoever lists the folder.
  The short path the variables name is a link of its own,
  and it is made the same way:
  through it a program's files land in this folder,
  so the run keeps them and a reader who lists the run folder finds them.
- `inbox/`:
  drop a message here to steer the run.
  Write it under a name starting with a dot,
  then rename it to one without the dot,
  because any other name is read at once.
  Pi gets it as a steer while it works and as a new prompt while it rests.
  Every message is sent as a prompt that names `streamingBehavior: 'steer'`,
  whichever state the driver's own read of the feed gave:
  a turn Pi is in queues it there,
  and a turn Pi starts between that read and the delivery takes it too,
  because Pi reads the field only while its agent run is active
  (`prompt()` in `dist/core/agent-session.js` of Pi 1.5.2).
  A resting agent ignores the field and starts a turn as before,
  and a `steer` command is never sent:
  a steer command starts nothing,
  so a resting Pi reads it only when another run comes.
  The feed's `sentAs` says which of the two the driver's own read expected.
  Because every message is a prompt,
  a message that starts with `/` is run as an extension or skill command
  whether Pi works or rests (`prompt()` in `dist/core/agent-session.js`);
  before this,
  a `steer` sent while Pi worked refused such a message and kept it aside.
  A message is read only while the driver is up:
  with the default idle window of `0` a settled run ends within one look of the folder,
  so a run that must be steered after it settles needs a positive `--idle-seconds`.
  An entry must be an ordinary file:
  a named pipe is set aside instead of waited on.
  A message Pi refused stays as `.failed-<name>`,
  and a later message of the same name that is also refused gets `.failed-<name>.<n>`,
  so no kept message replaces another.
  A runs folder on a file system that keeps no hard links holds the same promise:
  the kept name is made by a copy written into a name this pass creates exclusively,
  so a taken name sends the next message to the next number rather than over the earlier message.
  A pass ended between that create and its write leaves a kept name holding nothing,
  and the inbox's next look removes it.
  Pi's answer that its agent is already processing is busy,
  never a refusal,
  and so is its answer that a manual compaction or a branch summary is running,
  which it gives before it even prepares a prompt:
  the message goes back to the inbox and the next look sends it again.
  The claim that look makes replaces the one the look before it left,
  so a busy answer on every look adds no entry to the folder per look.
  A newer message that takes the name is the one delivered,
  and an older one whose name a newer message took stays readable under its dot name,
  never sent again.
  While a message is being delivered it is held under a dot name of its own,
  so a newer message published under the same name is neither deleted nor kept in its place.
  A message Pi reports it took is Pi's from then on:
  one queued into a running turn is lost if Pi is aborted or exits before that turn drains its queue,
  which a `steer` command risked too.
- `stop`:
  create this file to end the run early.

## What Pi's environment holds

Pi hands every command of its `bash` tool the whole of its own environment,
so one `env` dump prints whatever the driver inherited,
and everything a command prints reaches a model provider.
The driver therefore hands Pi its own environment with every variable whose name holds `TOKEN`,
`SECRET`,
`KEY`,
`PASSWORD`,
`CREDENTIAL` or `AUTH` removed,
and notes the names it removed as the feed's `environment` line,
which carries names and never a value.

The same driver takes `DISPLAY`,
`WAYLAND_DISPLAY` and `XAUTHORITY` out of what Pi inherits,
the variables that name the owner's desktop display,
so no program an agent starts can open a window there.
The feed's `environment` line names them among the variables taken out.
`DBUS_SESSION_BUS_ADDRESS` stays:
the desktop notification the settled-agent plugin sends
(`package/pi-plugin/agent-settled-notification`) goes over the session bus.
`~/Monochromatic/.cache/chromapm-bin/monochromatic-nested-wayland-session --headless` makes its own display,
so a GUI check runs there,
never on the owner's desktop.

The credential rule fails closed:
a credential nobody listed yet is removed too,
and the only way back is the allow list in `src/environment-without-credentials.ts`,
where each entry states what breaks without it.
The list holds no name today.

The rule costs the names whose own tools were shown to manage without them:
`SSH_AUTH_SOCK`,
`ICEAUTHORITY`,
`GIT_AUTHOR_NAME` and `STARSHIP_SESSION_KEY` all match and all go.
`gh` reads its token from the keyring;
inside an enclosed run that needs the host profile widened
(`doc/troubleshooting/gh-has-no-login-in-a-private-mount-namespace-under-apparmor.md`);
Git's configured `gh auth git-credential` helper answers `git credential fill` with a password
under the stripped environment,
commit signing here signs with the key file (a throwaway commit signed with and without `SSH_AUTH_SOCK`),
and a checkout command runs.

The filter limits what a child inherits through the environment.
It leaves the files and keyrings in place,
including `auth.json` and the keyring used by `gh`.
An ancestor process still holds the driver's own environment,
and a command can still read a secret out of a file.
A plugin that adds a variable to a command after Pi starts is outside the rule too.

Before the migration,
a check of the retired Mise session variables compared their contents to 38 credential values.
Neither contained any of those values.

A few variables Pi's environment gains are the driver's own,
never inherited:
`TMPDIR`,
`TMP` and `TEMP` name a short path that stands for the folder this run's temporary files go in,
`temporary-files-pi-wrote/` under the run folder,
so what Pi's tools spill lands there rather than in `/tmp`,
and a program that binds a unix socket under its temporary folder has a path short enough for the socket.
All three are set because `os.tmpdir()` reads them in that order on this platform
(measured on 2026-11-19 with this machine's Node 26.13.1:
with none of them set it answered `/tmp`,
with all three set it answered the `TMPDIR` value,
with `TMPDIR` unset the `TMP` value,
and with only `TEMP` set that),
and a command Pi's `bash` tool starts may read any of them.
A `TMPDIR` the caller's own environment holds does not survive:
rule `ATH` wants one run's files in one folder,
and every launcher used to pass one by hand.

`CARGO_SHADOW_PRIVATE_CARGO_STATE` names `cargo-shadow-private-cargo-state` under the run folder,
the state folder `cargo-shadow` uses for a build-like Cargo command's private package-cache lock and
copy-on-write Cargo registry view
(`package/cargo-shadow/cli/README.md`,
section "A private package-cache lock for a run's build commands").
The folder is the run's own;
a command started without the variable or with `cargo-shadow` not first on `PATH` keeps the shared Cargo home.

## What a tool's `bash` command gets as its standard input

A program that a command of Pi's `bash` tool starts finds the null device at its standard input,
which is an input already at its end.
Pi spawns the shell with this entry as the shell's standard input:
`stdio: [commandFromStdin ? "pipe" : "ignore", "pipe", "pipe"]`,
from `dist/core/tools/bash.js:82` of the installed `@earendil-works/pi-coding-agent` 1.8.0.
The command goes in the shell's words on Linux,
so `commandFromStdin` is false and the first entry is `"ignore"`
(`getBashShellConfig` at `dist/utils/shell.js:35`).
The pipe is for a legacy WSL `bash.exe`,
which takes the command on its standard input,
and has it closed at once (`dist/utils/shell.js:31`).

Why the null device rather than Pi's own input:
nothing a command starts can ever be answered by a person.
A run's Pi reads its protocol on its own standard input,
which the driver keeps open for the whole run,
so a child that inherited it would wait for a line only the driver writes,
and a program that reads its standard input to its end would never find that end.
Here is what a shell of a call held while it ran on 2026-12-08T20:22:04-05:00,
read from `/proc/<pid>/fd` of the shell itself:
`0 -> /dev/null`,
`1 -> socket:[...]`,
`2 -> socket:[...]`.
A command's standard output and standard error show up as sockets in `/proc`,
because Node hands a child a socket for each stream it pipes:
a child started with three pipes reads as three sockets there.
A pipe at a program's standard output is the command's own doing,
such as a command substitution.
`src/a-shell-command-a-tool-starts-finds-its-input-at-its-end.unit.test.ts` reads the first entry,
from a command that reads its own descriptor,
for Pi's own tool and for the stand-in Pi this package's tests start.

A command that feeds its own program keeps working,
because the command's redirection runs after the shell has that input:
a pipe (`printf x | cat`),
a redirect (`cat < a-file`),
a here-document,
a command that prints after a wait,
and a command that starts a program in the background and returns.
Each of those is a named control in `src/a-shell-command-a-tool-starts-finds-its-input-at-its-end.unit.test.ts`.

A program that finds that end and fails says so in its own words,
and Pi keeps the standard error of a command with its standard output,
so the call's result carries the reason to read,
instead of sending the same command again.

This package's stand-in Pi plays the same call,
and `src/stand-in-pi-runs-a-shell-command-plays-fixture.ts` gives its shell the null device for that reason.
Until 2026-12-08 it ran the command with an awaited `execFile`,
whose standard input is a pipe that nothing writes to and nothing closes:
a test that played a command reading that input never ended,
so the stand-in showed a state Pi's own tool never makes.

What the null device does not mend is a program that reads its standard error once its input has ended.
That is what held one tool call for 7 hours and 36 minutes on 2026-12-08:
the shell ran an editor,
the editor read the null device to its end,
put its standard error in the place of its standard input,
and waited on a socket that nothing writes to.
Vim does this by design
(`fill_input_buf` in its `src/ui.c`,
whose comment reads `If reading stdin results in an error, continue reading stderr.`).
Measured through Pi's own tool on 2026-12-08,
with an editor started by a command:
its descriptors 0 and 2 were one socket,
its standard output was a pipe under a command substitution,
and the call did not end by itself.
Nothing in this package ends such a call.

Nor does the shell's input mend a command that opens an unending input of its own,
such as a pipeline whose producer never finishes:
that call holds its run as long as it runs,
and nothing in this package ends a call.
The `process` tool a round starts long work with is another matter again:
it keeps a running job's standard input open on purpose,
because the tool writes to it
(`src/utils/command-executor.ts:64`,
`src/manager/process-runtime-controller.ts:371`,
both of the installed `@aliou/pi-processes`),
so a job that reads its input waits until the agent writes to it or stops it.

## Why a run is handed a short path to its temporary folder

A unix socket's path holds about a hundred and eight bytes,
and a program that binds its socket under the temporary folder it is given fails
when the path reaches that length
(`chrome/browser/process_singleton_posix.cc`,
`SetupSockAddr`).
Chrome is such a program:
it keeps `SingletonSocket` inside a folder of six random characters under its temporary folder,
so the path it binds is the temporary folder's own path plus 45 bytes,
and a path past 62 bytes makes every `agent-browser` a round starts exit before it opens a page
(issue 6696;
`doc/troubleshooting/a-socket-path-under-a-runs-temporary-folder-is-too-long-for-a-browser.md`).
A run folder is named for its round,
and a round's name is long on purpose,
so `temporary-files-pi-wrote/` inside it has no room for that socket:
the longest run folder path measured on 2026-11-28 was 178 bytes,
over 3081 run folders.

So the variables name a link instead of the folder,
and the files still land in the folder:

- the folder itself stays `<run folder>/temporary-files-pi-wrote/`,
  at mode `0700`,
  which is where the files are kept with the run,
  what a reader who lists the run folder finds,
  and what the run's session transcript leads back to;
- the link is `<the folder every run's scratch lives in>/temporary-folder-links/<key>`,
  which is 57 bytes with `${HOME}` at `~`,
  under Chrome's 62;
- the key is the first twelve hexadecimal characters of a SHA-256 of the folder's path,
  so the same run folder asks for the same link every time
  and two runs cannot share one;
- the link is made before Pi starts,
  kept after the run ends,
  and never removed by this package:
  a reader following an old transcript finds the kept files through it.

What the link changes,
and what it does not:

- A program's default temporary folder is short enough for its socket,
  and a round that needs a socket of its own under `$TMPDIR` has the room
  (the run folder itself is too long for one:
  a private `dbus-daemon` goes under `$TMPDIR`).
- The masking extension still rewrites what Pi wrote,
  because it asks Pi's own process for `os.tmpdir()`
  and Pi built its output file's path from that same answer.
- The folder of links lives under `~/temp`,
  so the daily expiry of that tree can take an old link:
  the files stay in the run folder,
  and a reader who lists the run folder finds them there.
- A run whose link is too long for a socket still starts,
  which is a `HOME` deep enough that the 57 bytes are already too many,
  and the feed notes what a program will meet there
  (`temporaryFolder`,
  with the folder,
  the short path and the problem).
  It is not refused:
  everything but a program keeping a socket under its temporary folder works there,
  and refusing would stop runs that work today.
- `PI_RUNS_SCRATCH_ROOT` names the folder the links are made in,
  and only a test sets it,
  so a test's links stand beside the test's files rather than among the links of the runs this machine keeps.

## What is masked before it reaches the model

The environment rule above bounds what a command inherits.
It does not bound what a command can print,
and a tool result is sent to the model whole:
on 2026-11-14 at 09:11:15 a run dumped the Mise environment
and the answer held a credential of `.env.local.json`.
So every value of this machine's secret environment is masked before it reaches the model,
and the run's own files are read back for a value a tool printed.

Four sources,
and why these:
the checkout's `.env.local.json`,
read through `@monochromatic-dev/env-local-json-core`,
because the rules file bans printing it and it declares the repository's secret environment;
Pi's own `~/.pi/agent/auth.json` and `~/.pi/agent/models.json`,
because they hold provider keys in clear and the rules file names both;
the shell start-up files
(`~/.bashrc`,
`~/.bash_profile`,
`~/.profile`,
zsh's `.zshrc`,
`.zshenv` and `.zprofile` under `ZDOTDIR` or the home folder,
fish's `config.fish`,
`conf.d/*.fish` and `fish_variables` under `XDG_CONFIG_HOME` or `~/.config`,
and PowerShell 7's `profile.ps1` and `Microsoft.PowerShell_profile.ps1` there too),
because a token exported for a terminal lives there and `sed -n '40,70p' ~/.bashrc` was one leak;
the reader gives each shell's exported assignment its own quoting and escapes
or stops the run when it cannot read a credential line exactly,
and a file that is not there is no source while one that cannot be read stops the run;
and the driver's own environment's credential-named variables,
because `environment-without-credentials.ts` takes them out of Pi's environment
while an ancestor process still holds them,
which is what `tr '\0' '\n' < /proc/$pid/environ` reads.
The age identity that decrypts the store is read too,
because it is the one key that opens every other value.
It is read from `SOPS_AGE_KEY_FILE` or `SOPS_AGE_KEY` when set,
otherwise from `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/age.txt`,
falling back to the legacy mise directory's `age.txt`
when the new file is missing.
The retired mise-prefixed identity environment variable fallbacks are no longer read.

The values are read once in the driver's own process.
Nothing writes them to disk,
logs them,
summarises them,
or puts them in an error message,
and they are never in Pi's environment (a command would inherit it)
nor on Pi's command line (every process could read it).
They travel on a descriptor the driver opens for Pi and names in `MONOCHROMATIC_SECRET_VALUE_DESCRIPTOR`,
and the extension reads it once while it loads and closes it
(`src/secret-value-masking-extension.ts`).

The extension the driver loads with `--extension` masks them in three places:
`tool_result`,
which fires after a tool ran and before Pi ends the call and keeps the tool result message
(`dist/core/agent-session.js:403` in Pi 1.5.2),
so a value never reaches the model,
Pi's session file,
or the run's feed;
and `context_with_system`,
which fires before every model request with the whole transcript,
so a value an earlier session already held is masked on its way out when a run resumes one;
and `message_end`,
which fires before Pi keeps a message in its session,
so the first prompt,
a steer,
an inbox note,
an assistant message with its tool calls and every other message are masked
before the session file holds them.
That last hook is also what keeps Pi's compaction and branch-summary requests free of values:
both build their own text from the session and run no context hook.

The driver masks what it writes as well:
one boundary for every line of `feed.jsonl`,
one for `summary.json`,
and one on the way into `stderr.log`.
The session file Pi wrote is masked once the run is over,
which is the one boundary the entry kinds no hook reaches pass,
an entry an extension wrote among them.
`doc/troubleshooting/secret-values-reaching-a-model.md` lists every place a value could be written or sent
and the point before it that masks.

What the mask is applied to is the data Pi serialises,
not the object it came in:
the value goes through Pi's own serialisation once,
the text is masked,
and Pi gets plain data back.
That is one answer for a key,
a `toJSON` method,
a getter and a cycle,
and a value that cannot be serialised,
whose masking throws,
or whose masked form is not the same shape of data is not handed on at all:
the result is withheld whole,
says it has no details,
and the reader is told why.

An agent reads a marker that names where the value came from,
`[masked secret value of EXAMPLE_GITHUB_TOKEN]`,
and goes on without it.
The masking covers the value itself,
the value as JSON escapes it,
as a URL percent-encodes it,
and as base64 encodes it (both alphabets,
padded and unpadded).
It does not cover a container the value was encoded inside
(base64 of a whole file,
hex,
gzip,
base64 wrapped at column 76) nor a value shorter than eight characters,
and Pi's compaction and branch summarization build their request from the session without running `context_with_system`
(`dist/core/compaction/compaction.js:524`),
so a value that an old session already held could travel inside one.

A file a run replaces is replaced only when the caller can say the file's writer is gone:
a session a run resumes is never replaced at all,
but masked into a copy Pi resumes,
and a session at rest is replaced only after Pi's leaving was confirmed.
Every place a value is kept has three answers:
covered,
not there,
and could not.
A store,
Pi's own credential file,
a shell start-up file,
an age identity the machine declares,
or a session a run resumes that is there and cannot be read stops the run before Pi starts;
a session that still holds a value when the run is over ends it as `session-unmasked`,
with the summary saying where the value is.

A store that is there and cannot be read stops the run before Pi starts,
with a `SecretEnvironmentUnreadableError` naming the cause and no value,
because a run whose values this code does not know would show them to a model.
When sops gives no answer inside `SOPS_TIMEOUT_MS`,
the driver prints that timeout on its standard error and reads the store once more
after the start pause,
so a moment of disk pressure does not end the start;
a failure that is no timeout stops at once,
and a store still unread after the retry stops the run without starting Pi.
A checkout with no store is not that case:
it declares no secret environment,
and the other sources are read as usual.
Pi's command list is the readiness check:
the extension registers a command whose description holds how many values it armed with,
and a Pi that answers a list without it is sent no prompt,
ending the run as `masking-not-armed`.

Pi keeps the whole text of a truncated tool output in a file under its temporary folder,
which for a run is the short path its `TMPDIR` names,
standing for `temporary-files-pi-wrote/` in the run folder,
and the extension rewrites that file too,
so a value masked in what the model reads is not left in what Pi wrote.
The extension asks the file's own process for `os.tmpdir()`,
which answers the short path,
and the path Pi names for its output file was built from that same answer.

A provider credential still reaches Pi,
which is why no provider key is on the allow list:
a stored credential owns the provider,
so pi-ai reads an environment variable only when `auth.json` holds nothing
(`dist/auth/resolve.js` in Pi 1.5.0),
and the neuralwatt plugin reads its encrypted store before the environment
(`package/pi-plugin/neuralwatt/src/credential.ts`).
That holds for this machine's configuration,
not for providers in general:
a provider whose key exists only in the environment now fails to authenticate,
so store it with `/login`,
which writes `auth.json`,
or in the provider's own store.

## How a run ends

`endReason` in the summary says how.
`idle` and `stop-file` exit 0.
`empty-answer`,
`prompt-rejected`,
`compaction-failed`,
`pi-exited`,
`pi-exited-before-prompt`,
`turn-cap`,
`wall-clock`,
`driver-failed`,
`model-error` and `pi-not-stopped` exit non-zero after writing the summary.

A Pi that leaves by a signal in the middle of a run ends it as `pi-exited`,
with the signal in the summary's `piExit.signal` and no `code`,
because a killed process has no exit code.
The watch is what reads it:
`connection.hasExited()` in `progressAgainstLimits` (`src/watch-pi-run.ts`) ends the run as `pi-exited`,
and `src/what-a-run-leaves-behind-when-it-ends.ts` carries `connection.exitDetails()` into the summary.
The kernel ends one process that way when the unit is at both caps,
and it picks the one holding the most memory,
resident and swapped,
which is the command that ran away rather than the driver or Pi.
No test kills a real Pi by a signal:
the package's own stand-in host has the scenario `ends-by-a-signal`,
whose Pi starts its turn and then ends itself by `SIGKILL`,
and `drive-pi-subagent.unit.test.ts` reads the summary it leaves.

`empty-answer` is that same turn with a last assistant message that held no words,
or that ends in a tool call written out as text,
except that a run whose call was cut is not ended by the empty message the abort settles Pi on:
it waits for the report the cut asked for.
a model that answers with no text,
as a turn cut by the provider leaves it,
has said nothing about its task,
so the run is no run that came back,
and a coordinator that acts on the summary is told so rather than told `idle`.
A message that ends in a call written out as text,
with a sentence of prose before the call or with none,
has done nothing about the task either:
no call was made,
so nothing ran,
and Pi settled.

Some models,
now and then,
write the call they mean to make as the characters of their own call markup:
an `invoke` element that names the call and holds one `parameter` element for each argument,
a marker (`｜DSML｜` in all the messages the package has kept) before each element's name,
and a closing `calls` element that no opening one stands in front of.
Pi sees a message with words and no call,
so the turn ends,
and before 2026-12-08 the driver ended such a run as `idle`:
four runs lost the rest of their work to it,
and each cost one resume by hand
(`doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md` names the four runs,
issue 7008 quotes the fifth message,
and `src/a-call-written-as-text-fixture.ts` copies all five messages for the tests;
the second of the four runs of the round that mended this ended after one sentence of prose and then the call).
The driver now reads every assistant message for this,
with `endsInACallWrittenAsText` in `src/an-answer-that-ends-in-a-call-written-as-text.ts`,
and keeps the reading of the last message beside `lastAnswerWasEmpty`.
The rule is short:
a message holds no tool call of its own,
and its text ends,
apart from white space,
in a closing tag of the call markup.
A closing tag of that markup is an `invoke`,
`calls` or `function_calls` element's closing tag behind a marker made of two full-width bars around a word
(the marker is `｜DSML｜` in all five kept messages).
What stands before that tag does not matter,
and the opening and middle of the markup are not read,
so a garbled call that is not well formed still counts as one:
the fifth kept message is the garbled `runtime` call quoted in issue 7008,
which ended a run `idle` after 180 turns on 2026-12-16.
A report that quotes a call and goes on with words ends in no such closing tag,
so it ends as it always did.
The price is one sentence long:
a true report that ends by quoting a call is sent the one line once,
answers it with words,
and ends `idle` one turn later,
and the line gives that run its way out in words:
a run whose work is finished and which only quoted the call makes no call,
and answers in words that it is finished.
The reading scans the text once from its end for white space and for the `<` of the closing tag,
then reads only the tag,
so the time does not grow faster than the text's length and the space is constant.
Another model's way of writing a call as text is not read.

At the look where such a settled run would end,
the driver sends one line instead:
that no call was made and nothing ran,
asking for the call again as a call if the agent meant to make it,
and giving a run whose work is finished and whose call was only quoted its way out,
to make no call and answer in words that it is finished.
The line names no markup of its own.
It is sent with `streamingBehavior: 'steer'`,
as the wake is,
and the feed gains one `call_written_as_text` line:
Pi's answer to it stands in `success`,
`disposition` and `error`,
and `counted` says whether the line was counted.
The run stays up for the reply the way a woken run does:
the settle count the line went at is what `mayEndIdle` waits to pass,
so no look sends the line twice and no look ends the run before the agent answers.
A real answer to the line ends the run `idle` as any answer does,
so the line cannot hold a run to its wall clock,
and a second answer that ends in a call written as text ends it `empty-answer`.
A run whose Pi answers nothing after the line ends `empty-answer` at the next look.
A run whose deadline passes while the line's turn has not settled ends `wall-clock`.
A run whose agent program exits after the line ends `pi-exited`.
A line Pi handled without starting a turn is never answered by one,
so nothing is owed and the next look ends the run `empty-answer`;
a line Pi refused ends it `prompt-rejected`,
because the agent was never asked;
and Pi's answer that its agent is already processing is no refusal,
so the line is not counted,
the run stays up until that turn settles,
and what stands then is read afresh.

The bound is `CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT` in `src/driver-constants.ts`:
one line for a run,
where none was sent before.
It is a count of its own and not `MODEL_ERROR_RETRY_CAP`,
which `--retry-cap` sets and a run may set to 0,
and whose count the model-error attempts of earlier turns spend.
The count is the run's,
so a run that was sent the line,
went on,
and later ends the same way again ends `empty-answer` at that second end.
The idle window,
`--idle-seconds` and the other bounds keep their values.

`idle` means the agent ended its turn with nothing of its own still running.
An agent that ends its turn while a build it started still compiles has not finished its task,
and before 2026-11-12 the driver closed such a session as `idle`:
two runs that night lost the work of an hour
because their agent waited for a build and nobody brought them back.
So the driver asks what the run left running before it ends as `idle`,
and keeps the session open while any of it runs.
The feed holds one `waiting` line when the wait begins,
which names every process it waits for;
when the work is gone the driver sends the agent a message naming what ended and asking it to read the result with the `process` tool,
notes a `wake` line with Pi's answer,
and goes on.

The message is sent with `streamingBehavior: 'steer'`,
because Pi's agent may already be in a turn of its own when the work ends:
Pi starts a turn by itself when a tool it ran in the background reports,
which is the same moment the driver stops waiting.
Pi refuses a prompt that meets a running agent when the prompt names no streaming behaviour,
and queues it into that turn when one is named
(`prompt()` in `dist/core/agent-session.js` of Pi 1.5.2):
that answer is about the agent being busy,
not about the message,
and a driver that read it as a refusal ended the run of 2026-11-19 `prompt-rejected`
while the agent was in a turn of its own,
cutting that turn off.
With the behaviour named,
the wake is delivered after the running turn and before the next request,
so it is read inside the same agent run;
the agent may answer in a further turn of that run,
and the run ends when that turn settles.
Pi ignores the behaviour while its agent rests,
so a wake sent to a resting Pi starts a turn as it always did.
Pi's answer that its agent is already processing is not read as a refusal of the message either:
it says only that the agent is in a turn,
so the run stays up until that turn settles;
the message is then not delivered,
and the feed gains a `problem` line saying both.
`doc/troubleshooting/pi-refuses-a-prompt-while-its-agent-is-already-processing.md` walks Pi's own source for that answer
and lists the driver's other prompts that can meet it.

A run the driver woke does not end as `idle` until the reply to that message settles:
the silence spent waiting for the work is not the silence of an agent with nothing left,
so a driver that ended the run one look after sending the message cut off the agent it had just woken.
A message Pi handled without starting a turn is never answered by one,
so nothing is owed and the run ends as it did before;
one Pi refuses for a reason of its own ends the run `prompt-rejected`,
and the `wake` line carries the refusal,
because the agent was never told its work ended and that run must not read as one that came back.
The run's own wall clock bounds that wait:
a run whose work outlasts it ends `wall-clock`,
and its feed gains a `problem` line naming the work it waited for,
so the two ends are never one word.

What the driver asks is in `work-the-run-left-running.ts`:
the run's own `process` tool,
whose every answer that names processes is a `processes` line of the feed,
carrying the process number,
the folder it started in and the command it runs;
the machine's process table,
for a process working in the run's worktree or run folder,
whose control group is not the run's own unit,
and which descends from the run's own process;
and the unit a recorded command names with `--unit=`,
asked of the manager while the tool's last answer still calls that command running,
for work whose process that answer holds but whose number has gone.
Descent is how the driver tells the work the run started from the work of everyone else:
a command the run's own `process` tool starts is a child of the run's Pi,
and a `systemd-run --scope` the agent runs in the foreground keeps the parent that started it,
while a process another session,
another run or the person started descends from that and never from this run.
A process whose folder or parent chain cannot be read counts for nothing.
A process that ended while one of its records was being read counts as one whose record is already gone:
Linux answers a read inside `/proc/<pid>` with `ESRCH` once the task is released,
so the folder is still listed while the record is no longer there.
That is the answer of the `comm` of a listed process,
of the `cgroup` that tells the run's own unit from a scope the agent made,
and of the `stat` a chain of parents is read from.
Each answers what a missing record already answers:
the program of a process whose `comm` is gone is unknown,
while a process whose `cgroup` or `stat` is gone is not counted as the run's work.
The `cwd` link a process works through is no such read:
the kernel answers `ENOENT` for a task it released,
which the scan already counts as gone.
The scan also leaves out an entry whose link read answers `ESRCH`,
so a kernel answering the link that way would end no run.
On 2026-11-19 the driver read `comm` for a run's process,
got `ESRCH`,
and ended the run `idle` instead of waiting for the work that process still ran;
the unit then stopped and killed the run's own watcher with it.
Every other failure is unchanged on the driver's own watch:
`src/kept-while-work-runs.ts` puts a read that truly fails in `workProblem`,
beside the end reason the run earned,
and a failure that clears on a later look leaves the run ending as it would have;
only reads that keep failing for `UNREADABLE_WORK_MILLISECONDS` end the run,
as `driver-failed`.
The launcher's wake read through `finishTheRun` has no such guard:
`src/finish-a-run.ts` reads the process folder for it with no `try`,
so a read that truly fails there ends the launcher as an uncaught error
and no `workProblem` is written.

Each answer keeps the run for what it can see,
and nothing more:
a process the run's own process tree holds,
in one of the run's folders and outside the run's own unit;
a process the `process` tool recorded,
while its number is a process;
and a unit a recorded command names with `--unit=`,
only while that answer still calls the command itself running,
because a record the tool has called ended is not asked about.
Work that leaves the run's own process tree is the price of the descent rule:
a `systemd-run --scope` an agent puts in the background,
a `setsid`,
or a double fork hands its process to the service manager when its parent exits,
so the chain ends at the manager instead of at the run,
and the process table names nothing even though the work still runs in the run's folder.
A `systemd-run --unit=` service leaves that tree the moment the manager starts it,
so it is waited for only as long as the tool's last answer still shows its client running.
What an agent does instead:
start long or background work through the `process` tool,
and when the work needs limits of its own,
wrap it in `systemd-run --user --scope ...`,
which runs the work in place and keeps it in the run's process tree,
so the record and the tree both hold it.
A command started with `--unit=` is the one route no table keeps once its client has ended,
and nothing else asks the manager about it.
Before 2026-11-19 the folder and the control group were the whole test,
which counted every other session's process in the main checkout as the run's work:
two runs started with `--working-folder` there waited out their whole wall clock
on another session's `codex` and `claude`,
on other runs' `pi`,
and on the scopes of both.
The process table is replaceable for a test of the whole driver:
`PI_RUNS_PROCESS_FOLDER` names the folder it is read from,
so no test that starts the driver reads this machine's process table.
A caller starting real runs does not set it.

What none of them can show is not guessed at,
and a run with nothing running ends `idle` as it always did.

An answer that names processes is on the feed twice,
because the `tool_end` line beside the `processes` line keeps only a preview of it,
cut at `FEED_PREVIEW_CHARACTERS.toolResult`.
A preview cut inside a JSON string is not a JSON document,
and reading one back fails with `Unterminated string in JSON`,
at the position the cut landed.
That is what turned runs of 2026-11-12 and 2026-11-13 into `driver-failed`
after their work was whole and Pi had exited 0,
each summary naming the position the cut landed at (issue 6299).
The feed is read as it is written,
so a line its writer has not finished is no record yet and is left alone:
that is what `src/whole-lines-of-a-feed.ts` does for every reader of a feed.
A driver waiting for the work a run left running asks the feed on every watch tick,
so `src/feed-text-kept-while-the-file-is-unchanged.ts` keeps the text it last read
and answers it again while the feed's metadata is unchanged;
a tick that re-read a 90,068 byte feed 20 times read 1,801,652 characters in 43 read calls,
and the same wait with the kept text read 90,363 characters in 24 read calls
(measured on 2026-12-27 in alternating runs).

A read that fails after the agent ended its turn does not end the run at once.
The driver asks again on every look while that failure stands,
and a read that answers again clears it:
the run then ends as the run it was,
with the failure still in `workProblem`
and its `work-unreadable` line on the feed.
That is what a reader sees when the process table,
the feed or the manager cannot be read while the driver asks what the run left running:
the agent finished its turn and Pi exited 0,
so the run did its work,
and only the driver's knowledge of the work left behind is missing.

A failure that does not clear is a different matter.
`UNREADABLE_WORK_MILLISECONDS` is 30 seconds in `src/kept-while-work-runs.ts`,
and the reads of the work a run left running may fail for that long.
After it the run ends `driver-failed`:
nothing says whether the work the run left running ended,
so it is no run that finished.
`driverError` names the work the driver knew of,
and the last read that failed.
`workProblem` keeps that failure,
and the feed keeps its `work-unreadable` line.
The worktree is kept,
because a run that did not end `idle` keeps it.
The span is counted by the clock,
so the rest the run has had never stretches it,
and each look asks the read again whatever `--idle-seconds` the run was given.

`driver-failed` means the driver itself hit an error before it knew how the run ended,
that the feed could not be written,
or that the reads of the work a run left running failed for `UNREADABLE_WORK_MILLISECONDS`:
`driverError` names the error,
or `feedProblem` does.
A run that settled is never reported that way for a single read that failed and answered again:
that failure is `workProblem`,
and the end reason stays the one the run earned.

`model-error` means Pi settled on a last assistant message that ended in an error nothing recovered from,
and `modelError` holds what the model said.
`modelErrorAttempts` says how many attempts the run made at it,
which is the turn Pi made plus each attempt the driver sent after it,
and the driver's own message names that count too.
An ask to go on after a refusal for size counts as one of those attempts,
and `asksToGoOn` names each such refusal and the compaction that finished after it
(the section "The driver's ask after a refusal for size").
`piRetryGaveUp` is there when Pi's own automatic retry reported giving up on that error,
which is how a 429 reads:
it says how many attempts Pi's retry made and what Pi said when it stopped.
An error an automatic retry recovers from is not one:
the run still ends `idle`,
because the reply after it succeeded.

`pi-exited-before-prompt` means Pi left every start the driver made before any of them took the prompt:
nothing of the run's work happened,
and the start is made again within the bounds the section "A Pi that exits before it takes the prompt" states.
The feed holds a `start_exited` line for each of those starts,
naming the attempt and Pi's own reason among its last lines,
and a `start_again` line naming the attempt it prompted and the pause before it.

`compaction-failed` means Pi reported a compaction that failed and then answered nothing,
so the run ended on the session Pi could not put in order rather than on a prompt Pi refused.
`compactionProblem` holds what Pi said of such a compaction,
or names the compaction that was still running when the run ended,
and it is there however the run ended:
a run that ended at its wall clock or on a model error after a compaction Pi could not finish carries it too.

### A start that ended without a run

Every ending before the prompt is taken names what ended it,
because an ending that does not is a start nobody can act on.
Three places carry the same facts:

- `start-ended-without-a-run.txt` in the run folder,
  written for every such ending,
  including the ones that end before a summary can be written;
- the line the driver prints as it ends,
  which appends the same sentence to the end reason when a summary exists;
- the launcher's own output,
  which prints the file's line after a unit that failed,
  because a start that wrote no summary has nothing else to tell a caller how it ended.

The facts are the wait in words a reader can follow (`get_state`,
`get_commands`,
the run's first prompt,
the sops decrypt of the checkout's store,
the bound that refuses another start),
the bound that wait is given,
how long it had waited,
and what to do next.
A wait Pi left or a run's deadline ended has no bound of its own to name,
and the line says which of the two ended it instead.
When the start's unit was throttled,
the driver reads its own unit's `cpu.max` and `cpu.stat`,
and the line and `startThatEndedWithoutARun` add its CPU quota,
how many periods of how many were throttled,
the seconds throttled,
and advice to raise `--cpu-percent` (in a batch list,
the entry's `cpuPercent` field).
A start whose unit was not throttled keeps the advice it had.

The ways a start can end this way,
each with its own test:

- the sops read of the checkout's store reaches `SOPS_TIMEOUT_MS` on both its tries,
  the retry following the start pause after the first timeout is printed on standard error,
  so no value of this machine's secret environment can be masked
  and Pi is never started;
- the folder a run gives Pi for its temporary files cannot be made;
- the session a run was told to resume cannot be masked into this run's copy of it;
- Pi never answers `get_state`,
  the first of the three answers;
- Pi answers its state and never answers `get_commands`,
  so the masking cannot be confirmed and no prompt is sent;
- Pi answers both and never takes the first prompt;
- Pi answers its command list without the command that arms the masking;
- Pi leaves before it takes the prompt,
  on every start the driver makes.

### A Pi that exits before it takes the prompt

Pi writes why it will not start to its standard error and nowhere else,
and it exits there before the prompt is read,
so such a run did no work at all.
Of the 1,936 finished runs in `${HOME}/temp/agent/pi-runs` read on 2026-11-14,
18 ended that way:
13 on an extension that could not load a module,
each start failing in 2,096 to 20,491 ms,
one on a logger with no space left on the device (6,097 ms),
and four on Pi's own retry of a model-store lock another process held,
each start spending 127,176 to 247,556 ms.

So a start whose Pi leaves before the prompt is taken is made again:
`START_ATTEMPTS` (three) starts at most,
each after a pause of `--start-pause-seconds`,
because the conditions behind such a failure pass as often as they stand.
The whole sequence of starts is bounded by `START_SEQUENCE_MILLISECONDS`,
one start-up answer's bound,
so a start that already spent it,
as Pi's own model-store retry did in those four runs,
is not made three times over:
the run ends saying what stood.
A Pi that took its prompt is never started again,
whatever it does afterwards,
because the prompt is where work may begin.

When the starts are used up the run ends as `pi-exited-before-prompt`,
which is a different reason from `pi-exited`,
the ending of a run that had taken its prompt.
`piStartFailures` holds every start that failed,
each with its exit,
the pause that followed it,
and the last lines Pi wrote to its standard error,
and the line the driver prints carries the reason among those lines in words,
so nobody has to open a log to learn why the run did nothing.
`piStartStoppedBy` says which bound stopped the starts:
`tries-spent`,
`start-sequence-spent`,
or `wall-clock-too-near`.

Every run carries `piStartAttempts`,
which is 1 for a run Pi went on with,
so a reader counts over a runs folder how often a start fails this way.
A run that a later start carried reports the start it rode out in `piStartFailures` and keeps the end reason it earned,
so `pi-exited-before-prompt` alone marks a condition that stood:
a caller that fills a queue reads it and stops starting runs into that condition,
and starts them again once the condition has been answered.

## When Pi compacts before it takes the prompt

A resumed session larger than its model's window makes Pi compact before the turn the prompt asked for exists,
and the prompt's answer waits for that compaction:
`_prepareRun` runs `_checkCompaction` before Pi writes the answer
(`src/core/agent-session.ts` in Pi 1.5.0).
A resumed run of 905 483 tokens on a model with a 524 288-token window reported `compaction_start` four seconds in,
and a driver that gave every prompt thirty seconds recorded `prompt-rejected` with `no answer in 30000 ms`
while Pi was still compacting.

So the bound measures Pi's silence,
not the clock.
`compaction_start` stops the count and `compaction_end` starts it again,
which means a compaction Pi is running never spends the silence a prompt is allowed.
The run's own deadline is the outer bound of every wait,
so a compaction that never ends ends the run as `wall-clock` with `compactionProblem` naming it,
and a wait can never be held past the run.
A compaction Pi reports failing is kept in the answer of the wait that spanned it,
so silence after one ends the run as `compaction-failed`.

A Pi that reports no compaction and answers nothing is unchanged:
the wait ends after its silence bound and the run ends as `prompt-rejected`.

### `save-the-final-message-of-a-review-that-wrote-no-review-file`

`--review` (repeatable),
`--runs-folder`,
and `--review-folder`.
A review that ends without writing `review.md` leaves its findings only in its last message,
and a review's worktree is kept until that file exists.
This reads the last assistant message whole from the Pi session file the newest finished
`review-<review>-<n>` run names,
and writes it as `<review-folder>/<review>/review.md` with a note saying which run it came from.
The review folder is `$HOME/temp/agent/change-reviews` unless the caller names another.
The summary keeps `lastAssistantText` whole,
but this reads the session file the summary names through the one parser that reads a session file,
which `print-the-whole-final-message-of-a-run` reads as well.
A review that wrote its own file is left alone,
and the command exits non-zero when any review it was asked for was not saved.

## The three answers a run waits for while Pi starts

A run's first three commands are `get_state`,
`get_commands`,
and the prompt,
and Pi is loading its session and its extensions while they wait.
A run whose start ended before the prompt was taken asks them again for each start it makes,
under the same bound each time.
Their silence is bounded by a measured figure of its own,
not by the bound an answer owes mid-run.
That figure is `START_UP_ANSWER_MILLISECONDS`,
two minutes,
and `src/driver-constants.ts` states it with the measurement it came from:
over 1,214 runs in a runs folder,
the longest answer Pi gave took 76 322 ms,
and four runs were still waiting 90 to 91 seconds after Pi started when the old thirty-second bound cut them off as
`prompt-rejected`.
Each of the three still stops counting silence while Pi reports a compaction,
and the run's wall clock still ends them.
A start that ends on one of them says which one,
at what bound,
and for how long it had waited,
in the run folder and in what the launcher prints (the section "A start that ended without a run").

## Which layer retries what

The run has two retry layers for a model error,
and a 429 is Pi's.
A start that ended before its Pi took the prompt is a third kind of retry,
and it answers no model error at all:
the section "A Pi that exits before it takes the prompt" states its bounds.
The owner,
2026-11-11:
"It's Pi's native retry's responsibility to deal with 429s."

### Pi's own automatic retry, inside one turn

Pi retries a failed turn before it settles on it,
so the driver meets a 429 only after Pi's own attempts have finished.
What Pi retries is `isRetryableAssistantError`,
and how long it waits is `retryDelayMs`,
both in `@earendil-works/pi-ai/dist/utils/retry.js` in Pi 1.5.2:

- a `429` is retried,
  with the rate-limit,
  "rate.?limit" and "too many requests" wording that carries it:
  a rate limit,
  a concurrency or flex-request limit,
  and a provider asking for a slower caller all count.
  Those words and statuses are the retried pattern's own:
  `RETRYABLE_PROVIDER_ERROR_PATTERN` in `retry.js`,
  `"rate.?limit"` at line 36,
  `"too many requests"` at line 37,
  and `429|500|502|503|504|520|524` at line 39,
  each status counted only where no letter or digit touches it;
  this list therefore rests on Pi's source,
  not on one captured refusal;
- the overload,
  `5xx`,
  timeout,
  dropped-connection and interrupted-stream texts are retried beside it;
- a quota,
  a plan and a billing limit are not,
  even when a provider sends one as a `429`:
  nothing refills those inside a turn,
  so Pi leaves them to the run;
- a context overflow is not,
  because Pi compacts the session instead.
  For a wording its own list does not know,
  it compacts the session and asks the turn again never,
  which is why the driver has an ask of its own
  (the section "The driver's ask after a refusal for size").

The settings that bound Pi's retry are Pi's own,
and the driver reads none of them:
`retry.enabled` (true by default),
`retry.maxRetries` (3),
`retry.baseDelayMs` (2000) and `retry.maxAgentDelayMs` (60000),
with each delay doubling from the base and never passing the largest delay
(`docs/settings.md` in Pi 1.5.2).
What a machine's runs really do is what its own settings say:
the run of 2026-11-11 reported `maxAttempts` 3 and delays of 1 s,
2 s and 4 s,
which is a base of one second,
and the same file held `retry.maxRetries` 8 and `retry.baseDelayMs` 1000 when it was read that evening.
So Pi's budget here is wider than its defaults,
and wider than it was for that run,
and the driver neither reads it nor keeps a copy of it.

The provider-level `retry.provider.*` group is a third layer,
off by default (`retry.provider.maxRetries` 0),
and this machine disables its delay limit;
nothing in the driver depends on it either.

Pi reports that retry to an RPC client:
`auto_retry_start` before each wait,
`auto_retry_end` with `success: true` when a later reply worked,
and `auto_retry_end` with `success: false` and a `finalError` when it gave up
(`docs/json.md` in Pi 1.5.2).
Only after that does Pi settle on the failed message,
which is the state the driver reads.

Each attempt is a turn of its own,
so Pi's retry budget is spent from `--turn-cap` as well as from the run's wall clock:
the feed of a run on 2026-11-11 shows Pi's three retries as turns 34 to 37 of one driver prompt.
A cap that leaves no room for Pi's retry budget therefore ends a 429 run as `turn-cap`,
before the error Pi's retry gave up on can settle.
The turn-cap steering notice counts the turns other than those retry attempts,
so retries alone never draw it;
the cap itself still counts every turn Pi starts.

### A 429, in any form, is left to Pi

The driver neither re-prompts a 429 nor waits one out,
whether the provider sent a rate limit,
a concurrency limit or a quota.
A 429 counts wherever the text names it whole,
not only where the text starts with it:
the prefix Pi's own composer writes leaves the digits whole
(`OpenAI API error (429): ...`,
built by `formatProviderError` in `@earendil-works/pi-ai/dist/utils/error-body.js:139-146`),
while the same digits inside a longer number are a count,
a request number or a stated limit,
and no status.
Once Pi settles on one,
the run ends `model-error` on the next look,
with that error's own text standing:

- `modelError` in `summary.json` carries what the 429 said,
  word for word and cut to no length;
- `piRetryGaveUp` carries what Pi itself reported when it stopped retrying:
  how many attempts it made,
  and its `finalError` text;
- `rateLimitErrors` counts every failed attempt Pi made at it,
  because the coordinator measures those apart from other failures;
- `feed.jsonl` holds Pi's `auto_retry_end` line,
  and a `problem` line naming the hand-off;
- the driver's own message names the layers:
  `The Pi run ended with "model-error" after 1 attempt, and Pi's own automatic retry gave up on it after 3 attempts.`

The 429 stands rather than being retried inside the run
because the limit it names resets outside the run:
a concurrency limit at another caller leaving,
a quota at the start of a day or a week.
A run left standing is what the coordinator resumes later,
which no attempt made seconds later would do.

A run whose 429 Pi's own retry recovered ends as it did before:
`idle`,
with the reply that worked,
no `retry` line,
and `rateLimitErrors` counting the failed attempts it took.

`fix/pi-shared-subagent-driver-runs-survive-a-concurrency-429` and
`feat/pi-shared-subagent-driver-run-management` are kept on `origin` as records,
and the owner's rule is that 429 retries are Pi's native retry's to make,
so the first branch's approach is not to be merged.

### The driver's own retry, for what Pi leaves alone

A model error that is not a 429 is the driver's,
and it reads it from the error Pi reports,
in the shape the providers write it:

- another attempt is made for a provider server error (a `5xx` status or overload wording),
  a request timeout,
  a dropped connection,
  or a stream that broke part way;
- the run ends on the first error for everything else,
  because another attempt reaches the same answer:
  a missing key or credential,
  an unknown provider or model,
  and an abort the coordinator asked for.

A refusal for size is the one failure whose answer another attempt may change,
and only because Pi compacts the transcript after one:
the driver asks the session to go on when that compaction finished,
and asks nothing when it did not
(the section "The driver's ask after a refusal for size").

One case stays as it was,
and costs a retry of Pi's as well as one of the driver's:
an error that names no 429 keeps the attempt it had,
even when its own words name a rate limit.
The tests put that boundary in a made-up input,
`503 Service Unavailable: rate limit exceeded`,
which no recorded refusal here holds,
and the driver answers it as it always did.
Only a 429 itself is left to Pi.

A status is read only where the error text starts with one,
which is where a response writes it:
`400 Bad Request: max_tokens must not exceed 500` states a limit on the request,
and the `500` in it is no server status.

A shape the driver does not recognise is left alone,
which is how such a run ended before this existed:
only a failure that is known to pass is waited out.

That rule comes from the error texts the runs in `${HOME}/temp/agent/pi-runs` recorded on 2026-11-09.
Six summaries ended `model-error`,
and every assistant message that ended in an error carried one of four texts:
a Cloudflare `520` body twice,
`Request timed out.` once,
`Provider is not configured: neuralwatt` three times,
and `This operation was aborted` five times.

An attempt is a continuation prompt to the Pi that is already running,
which Pi answers as a new turn of the same session:
Pi drops an assistant message that ended in an error when it builds the request for the model
(`packages/ai/src/api/transform-messages.ts` in `earendil-works/pi`),
so the attempt reads the last state the model produced successfully,
which is what resuming the session by hand reads.
The wait grows from `--retry-base-seconds`,
doubling with each attempt,
raised to the wait a failure names when it names one
(the `520` body above says `"retry_after":60`),
and never longer than a minute,
which is the `retry.maxAgentDelayMs` default Pi's own automatic retry uses.
A failure that asks for a longer wait than that ends the run instead:
an attempt made early in the window it named reaches the same answer,
so the feed notes the wait it asked for and the run ends on the error.
The wait is cut to what the run's wall clock has left,
so no attempt is waited for past the run's own bound,
and a run that ends on its error names how many attempts it made at that error,
counted from the last reply that succeeded.

An attempt waits for Pi to rest as well as for its own delay:
a prompt handed to a Pi that is at work is queued behind that run or refused,
and the error the attempt would answer may still be recovered by that run's own reply.
A turn Pi starts of its own between that look and the prompt answers it with its busy error,
which refuses nothing:
the text names the streaming behaviour a prompt needs to join a running turn,
and says only that the agent is already processing.
The read matches the session's text alone,
continuation included:
`@earendil-works/pi-agent-core` throws errors that open with the same three words
and name no streaming behaviour (`agent.js` in that package),
so a prompt answered with one of those ends the run `prompt-rejected` as any refusal does.
The driver reads that answer as the agent being busy,
never as a refusal of the message,
so no attempt is counted for the prompt Pi did not take:
the failure stays where it stood,
the run waits for that turn to settle,
and the look after it reads what stands then.
A turn that recovered the error needs no attempt,
and one that ended on the same error gets the attempt the run already owed,
counted once when it goes.
The feed holds Pi's answer as a `retry_prompt` line with `success:false` and no `retry` line above it,
which is what tells a prompt the driver sent from an attempt the run made.
A failure stays in the summary until a reply succeeds:
a prompt Pi consumes without starting a run and without replying recovers nothing,
so the run ends on the failure it began with rather than as a run that came back.

A wait is kept only while the failure it was scheduled for is the one standing:
a reply that recovers it,
or a different failure in its place,
drops the wait and whatever stands then is read afresh.
One case is left as it is:
a failure that is recovered and comes back word for word inside the same wait inherits the wait already running,
so that attempt can go sooner than the provider asked.
Telling the two apart takes a success and an identical failure inside one wait,
between two looks,
and the worst it costs is one attempt sent early.
The attempts a run may make stay bounded either way,
because every attempt is counted and the cap ends the run.

A person reading the run afterwards sees each attempt twice:
a `retry` line on `feed.jsonl` carrying its number,
the bound it sits under,
its wait,
what kind of failure it answers and that failure's text;
and `retries` in `summary.json`,
which is zero for a run that never needed one.
The `retry` line is written when the attempt goes,
immediately before its `retry_prompt` line,
so an attempt is counted only once it was sent.
A prompt Pi answered as its agent already processing never became an attempt,
so its `retry_prompt` line stands with no `retry` line above it.
A wait the stop file,
the wall clock or Pi's own exit cuts short leaves the failure standing with no attempt behind it:
the run ends for that reason,
and `modelError` still names what the model said.
That standing failure is why a run the stop file ends reports `model-error` and exits non-zero rather than `stop-file`:
the task the run was given was not answered,
so a stop file cannot make it read as finished.
`rateLimitErrors` counts the model errors that named a rate limit or a quota,
whether or not another attempt could fix them,
because those are measured apart from other failures.
It counts each failed attempt of Pi's own retry,
so a 429 that Pi's retry spent three attempts on adds four to it.

### The driver's ask after a refusal for size

A refusal for size is a model error of its own kind,
`refused-for-size`:
another attempt at the same request earns the same answer,
and one built after Pi compacted the transcript does not,
because the transcript is the whole of what differs between them.
Pi compacts the session after such a refusal,
and for a wording its own overflow list does not know it asks the turn again never,
which is the list the section "Which layer retries what" describes.
Four runs of 2026-11-29 ended on `400 "Context limit exceeded"` that way,
and `doc/troubleshooting/pi-virtual-writer-run-ends-on-a-members-context-limit-exceeded-refusal-that-is-neither-handed-on-nor-retried.md`
holds what happened.

So the driver reads the run's own events rather than the text alone:
an assistant message that ended in an error,
a compaction that started after it and finished with a result,
and nothing asked since.
That is a refusal for size Pi compacted the transcript after,
and the driver asks the session to go on with one prompt that says what happened and asks for nothing new.
No wait sits before that ask:
nothing about the provider has to pass,
and the compacted transcript is already in the session.
A compaction that failed,
was aborted,
or never came is none of this,
because the request a new attempt builds is the one that was refused:
the run ends as `model-error` exactly as it did before,
and a compaction Pi reported failing is named in `compactionProblem`.

One run asks once (`ASKS_TO_GO_ON_AFTER_A_REFUSAL_FOR_SIZE` in `src/driver-constants.ts`).
A session that meets the same refusal again has shown that what Pi kept is still more than the member takes,
so a second request built from it earns the same answer,
even when Pi compacts again,
and the run ends on the refusal.
The ask is one attempt like any other:
`retries` counts it,
`modelErrorAttempts` counts the turn Pi made and the ask together,
and the feed's `retry` line carries `errorKind: "refused-for-size"`,
a delay of zero and the compaction it answers.
`asksToGoOn` in the summary names each refusal the driver answered that way,
with the compaction that finished after it,
so a run that went on and finished reads `idle` with no `modelError` and a reader still finds what it met.
A run that ended anyway carries `askToGoOnProblem` as well,
in words that name the refusal and the compaction,
and the line the driver prints as it ends carries the same words.

Pi has a per-run switch of its own,
the `set_auto_retry` RPC command,
and this driver does not use it:
it is not per-run.
`session.setAutoRetryEnabled` writes `retry.enabled` into the agent's `settings.json` and saves it,
measured with a real `pi --mode rpc` against a throwaway `PI_CODING_AGENT_DIR` on 2026-11-09,
so a run that used it would change the setting of every later run,
and a Pi killed before the driver could put the setting back would leave it changed.

`pi-not-stopped` means Pi's leaving was never seen while every bound on ending it ran out,
so the summary claims nothing about Pi having gone.
A run started as a systemd unit gets its processes cleaned up by the unit,
which is what ends a Pi that outlived these signals.

A Pi whose exit was seen is never `pi-not-stopped`,
whatever the ending's own bounds said about it:
the channel reads the status the operating system gave the process,
so a tool Pi started holding Pi's output open no longer hides that Pi has gone,
and the summary is written after one more look at that status.
A run that ended on its own terms whose Pi left inside or after the ending's bounds still ends as the run it was,
with `piExit` naming the status or signal it left with;
a late failure such as a feed that could not be written still replaces that reason as it did before.
Issue 6651 names the incident,
and `doc/troubleshooting/pi-shared-subagent-driver-reports-pi-not-stopped-when-a-tool-holds-pis-output.md`
records the fixture and the earlier diagnosis.

A run that ended on its own terms still fails as `pi-exited` when Pi left afterwards with a status other than zero,
such as while the driver was asking it for the run's statistics.
A signal the driver itself sent is not a failure.

A driver started by a Pi that a driver runs refuses at once,
so agents cannot start agents without end.

## Watching for runs that should have come back

The owner's rule:
"Regularly,
check in on subagents that should have finished their jobs (based on time estimations 90%+ percentile) but haven't returned."

Asked where that check lives,
in the question tool on 2026-11-08T23:24:03-05:00,
the owner answered "Move into the driver (Recommended)",
so it lives in this package.

`watch-overdue-pi-runs` is that check.
It is one command in the shape rule `MWK` asks for:
it ends at a terminal state and prints only lines to act on,
never progress.

```sh
# from anywhere, with the runs folder the driver wrote into
watch-overdue-pi-runs --runs-folder=$HOME/temp/agent/pi-runs --deadline-seconds=10800
```

It takes these options,
each written as `--name=value`:

- `--runs-folder`:
  the folder the driver wrote one run folder per run into.
  Required,
  because no look is taken without knowing where the runs are.
- `--deadline-seconds`:
  how long the command may keep looking.
  Required,
  so every wait it takes is bounded by a decision rather than by a default.
- `--interval-seconds`:
  how long to wait between looks,
  five minutes by default.
- `--recheck-seconds`:
  how long a run it reported is left alone before it is reported again,
  half an hour by default.
- `--limit-minutes`:
  a limit of your own that replaces both computed limits.
  It also passes the recheck interval,
  because a person asking now is not a rotation to keep quiet.
- `--state-file`:
  where what was reported is kept,
  `pi-overdue-watch/reported-runs.json` under `XDG_STATE_HOME` by default,
  or under the home directory's `.local/state` when that variable is not set.
- `--once`:
  look once,
  print what it found,
  and end.

It ends with one of these answers:

- one line per run past a limit,
  and one per call open past what finished calls take:

  ```text
  # --runs-folder=$HOME/temp/agent/pi-runs
  OVERDUE pi-copy-route.service: up 96 min, and 90% of 120 finished runs were done within 85 min; feed quiet 4 min, bash open 12 min; $HOME/temp/agent/pi-runs/copy-route-4
  STUCK? pi-copy-route.service: bash open 25 min, and 99.9% of 24,728 finished calls ended within 19 min; $HOME/temp/agent/pi-runs/copy-route-4
  SPINNING pi-copy-route.service: pid 4301 node up 12 min at 6.2 processors on average: node tools/lint.mjs --config=oxlint.mjs; $HOME/temp/agent/pi-runs/copy-route-4
  ```

- `no Pi agent is running`,
  so a caller that starts runs later starts the command again.
- `no Pi agent is past a limit:` followed by what it compared against,
  which is what `--once` answers with.
- `the watch reached its deadline with no Pi agent past a limit:` and the same comparison.

A run is reported once and then left alone for `--recheck-seconds`,
so a coordinator that runs the command on every turn is told about one run about twice an hour.
What it reported is kept in the state file,
so a new process reads it too.

A program that belongs to a run is also named when it has kept more than a set number of processors busy on average for
longer than a set time:
one line reads `SPINNING`,
then the unit,
the process number,
the program,
its age,
its average processors,
and its command line with secrets masked as this package masks them elsewhere,
followed by where the run folder is.
The bars are `BUSY_PROCESSOR_AVERAGE` and `BUSY_PROCESSOR_SECONDS` in `src/busy-process-constants.ts`,
where the measurements that chose them sit beside them:
five processors on average for ten minutes names the linters that held the machine without naming any finished build or test.
A test or demonstration can set `PI_RUNS_BUSY_PROCESSORS` and `PI_RUNS_BUSY_SECONDS` to lower bars for its own run.
A program belongs to a run when it runs in the run's unit,
or in a scope started from it as `systemd-run --user --scope` keeps its parent,
and a process whose working folder is one of the run's own folders is the fallback.
The watch names the program and ends nothing.

### Where the two limits come from

Both are computed from the runs folder on every look,
never written down here,
because the work decides them rather than the day they were measured:

- a run is overdue once it has lasted longer than the 90th percentile of `totalMilliseconds` in the finished runs,
  leaving out the runs whose length is no evidence of how long work takes:
  `model-error`,
  `prompt-rejected`,
  `compaction-failed`
  and `driver-failed`.
- a tool call is stuck once it has been open longer than the 99.9th percentile of every ended call in those runs,
  read from the moments each feed records.

Neither sample is grouped by kind of job.
The scratch script this came from grouped by three substrings of its day's run names
(`-findings-on-main`,
`-against-main`
and `tokio`),
and no boundary the driver or Pi records matches those:
a run named outside that habit silently takes another kind's limit.
Every finished run whose length is evidence is one sample instead,
and a false alarm costs one look at the agent.
A run that hit its wall clock or its turn cap is part of the sample:
it did the work for as long as it was allowed.
The calls of every finished run count,
including the calls of a run whose length does not:
a run the model provider ended still finished the calls it finished.

How long a call has been open is the age systemd reports for the unit minus the moment the run's feed recorded for that
call's start.
The two clocks begin within the driver's own start-up of each other,
a few hundred milliseconds,
and a wall clock that steps between two reads shows up in that difference,
so a limit in minutes is not moved by either.

A sample too small for the percentile it is asked for answers its own largest value,
so a machine with four finished calls compares against its longest one rather than inventing a shorter limit.
A runs folder with no finished run at all sets no limit,
and the command says so instead of calling every run overdue.

### What names a run with no watch running

On 2026-11-30 two runs each sat about eleven hours inside one tool call,
and nothing named them until a person read every running round's feed at 19:07 (-05:00) (issue 6795).
Both commands above are commands a session starts,
and one ends at its own deadline,
so through those hours neither was running for either run.
The driver of a run is alive for the whole of it,
so it is now the process that names a call of its own:
on every look of its watch it compares the calls Pi holds open
against the same limit `watch-overdue-pi-runs` computes for a call,
read from the finished runs of the runs folder its own run folder sits in,
and a call that has been open longer than that limit is named in a file in the run folder:

```text
# --runs-folder=$HOME/temp/agent/pi-runs
$HOME/temp/agent/pi-runs/copy-route-4/overdue-call.txt
STUCK? bash open 25 min, and 99.9% of 24,728 finished calls ended within 19 min; started 4 min into the run
```

The limit is the one the watch computes,
never a number written down here:
a runs folder whose finished runs hold no ended call sets no limit,
and then nothing is named.
A run whose call is still inside the limit is not named,
which is what a long test under the limit looks like from the outside,
and a call is named once,
not on every look after it.
The file gets one line per call that passes the limit,
so a run that hangs twice names both.
A length under a minute is printed as seconds,
which tells a limit a test plants apart from the age of a call.

Nothing here ends,
signals or steers a run.
The feed is not written to either,
so a run waiting in one call keeps the quiet a reader sees in it.
The driver's own standard error is where each line also goes,
so the run's unit journal holds it,
and a session that reads a journal meets a stuck run there,
without opening a folder or starting a watch.
The finished runs are read when the first call opens and then only when an open call passes the limit already held,
and what the evidence takes from each run is kept per run beside the runs folder,
  in `.<runs folder name>-finished-evidence.json`.
Its first line is `{"format":1}` and each line after holds one run folder's name,
the metadata stamp of its `summary.json` (`size:mtimeNs:ino`),
its `totalMilliseconds`,
whether that length counts as work,
and the durations of its ended calls from its feed.
A start stats each finished summary,
reads only the feeds of runs that are new or changed since the file was written,
drops the records of runs that are gone,
computes the evidence with `evidenceOfFinishedRunNumbers` as `evidenceFromRunsFolder` does,
and rewrites the file by atomic rename only when something changed;
a file of another format,
a damaged line or an unreadable file counts as nothing remembered.
Measured on 2026-12-27 on the real runs folder with one more finished run in each round,
old `evidenceFromRunsFolder` against the memory in turns:
- old read 110,044,179 / 110,044,310 / 110,044,441 characters in 2,691 / 2,694 / 2,697 read calls,
  made 957 / 959 / 961 openat calls and took 1,792 / 2,119 / 1,563 ms;
- the memory read 392,967 / 393,147 / 393,337 characters in 7 / 6 / 7 read calls,
  made 99 / 98 / 99 openat calls and took 513 / 584 / 683 ms;
- both answered the same evidence in every round (419,
  420 and 421 finished runs).
A folder that gives no limit yet is read once per `LOOK_INTERVAL_MILLISECONDS`,
the five minutes the watch leaves between two of its looks,
rather than on every look.

Where a session or a person meets the line without having started a watch for that run:

- a start of any run prints what every run going now names,
one line per finding under the unit it belongs to,
on the standard error of `start-pi-run-in-a-worktree` before its first refusal,
which `start-pi-run-when-a-pool-has-room` and `retry-pi-run-start-until-a-pool-has-room` carry through
and which a batch leaves in its unit's output file;
- `check-in-on-pi-runs` prints the run's lines under the run it describes;
- the run folder holds them under a name that says what they are;
- and the driver writes each of them to its own standard error as it writes it to the file,
which is the run's unit journal.

The four places differ in when they answer.
A start and `check-in-on-pi-runs` answer when someone asks them,
and the run folder answers whenever it is read,
so a run that hangs while no session starts anything is named by none of those three.
The driver's own standard error is written while the run goes,
so the unit journal holds the line from the moment the call passes the limit,
for whoever reads the journal next:

```text
$ journalctl --user -u pi-copy-route.service
[error] [2026-11-30T23:07:14.512Z] [sayTheCallPastTheLimit] copy-route-4: STUCK? bash open 25 min, and 99.9% of 24,728 finished calls ended within 19 min; started 4 min into the run
```

The level,
the time and the tag are the logger's:
`@monochromatic-dev/logger-core`,
over the console sink alone,
so no log file joins the run folder.
The rest is the line the file holds,
with the run's own folder name in front of it,
so the same finding reads the same in both places.
Above is the file's own example reading of 2026-11-30,
with the prefix the logger writes,
its time an illustration.
A run's unit is the one its launcher started,
from `unitNameOfGiven` in `src/running-pi-units.ts`,
which names the run where the folder names the attempt,
so `copy-route-4` is written to the journal of `pi-copy-route.service`.

The record is an `error` one,
which no environment setting drops,
so a variable cannot take the line out of a journal:
`MONOCHROMATIC_WARN` silences `warn` records,
and this line is not one.
It means what the level of an `error` record usually does not:
nothing failed and nothing ended.
It is written once per named call,
after the file holds it,
so a line the folder could not take is not one the journal claims,
and it never reaches the feed.

So a session that starts a run is told about a run that has not come back,
which is the moment the owner's rule is about:
the rule says to check in on subagents regularly,
and a session that starts one more run is at that check anyway.

What a session does when it meets a line is what a watch's line asks for:
read where the run stands with `check-in-on-pi-runs`,
drop a message in its `inbox/` so the agent is told after the call it is in,
and end the hung process by the number that command prints.
A message reaches Pi only between tool calls,
so a call that will never return gets the message first,
and the process is ended after it.

A start that cannot read the runs going now prints what it could not read and starts anyway:
naming another run is no part of the start it was asked for.

What bounds the naming is one look of the driver's own watch:
an open call is named at the look at which it passes the limit that look read,
which is within `POLL_MILLISECONDS` (300 ms) of passing it,
and never against a limit older than that look's own reading.
A runs folder that gave no limit yet is read again once per `LOOK_INTERVAL_MILLISECONDS`,
so a call that opens before any run has finished is named at the first reading that gives a limit.
What that gives up:
a run holds the limit of its last reading while every call it opens stays inside it,
so a limit that shrank between two readings is noticed only at the next call past the limit held.
No sample this machine has read has shrunk,
because a finished call only ever adds to it.

### The last stretch of a run

Tested on 2026-12-25 against the stand-in Pi,
and once against real Pi through `start-pi-run-in-a-worktree` with the default share:
that run was steered in its last stretch,
had its open `sleep 600` call cut at the report reserve,
received the report prompt and ended `idle` with the report.

The driver watches the wall clock in two moments.
At `lastStretchSeconds` before the end it sends the run one steering message as a `prompt` with
`streamingBehavior: 'steer'` (`src/last-stretch-of-a-run.ts`),
saying how many minutes are left and asking it to commit,
start nothing long,
end every rented machine it started and write its report as its last message.
It also names the turns left before the turn cap and says the run ends at whichever of its wall clock and its turn cap is
reached first.
The feed notes it as a `last_stretch` line.

When a quarter of the turn cap is left,
counted on turns other than Pi's own automatic retry attempts so retries alone never draw it,
one steering message names the turns left and the minutes left,
with the same actions and the same whichever-is-reached-first sentence,
and the feed notes it as `turn_stretch`.
The share is `TURN_STRETCH_SHARE_DIVISOR` in `src/last-stretch-constants.ts`:
read on 2026-12-25 from the 109 finished runs under
`~/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests-run-folders`,
of the 46 runs that committed on their own branch and ended with a report,
the turns from the last commit to the report had a median of 5.5,
a 95th percentile of 46 and a longest of 62;
one quarter of the 250-turn cap of the run that ended `turn-cap` on 2026-12-25 is 62.5 turns,
covering that longest run.
The clock and turn notices never contradict each other:
whichever goes first or later names both limits and that the first reached ends the run.

At `reportReserveSeconds` before the end,
and again from that moment on for a call the run starts after a look,
when Pi still holds a tool call open,
the driver sends Pi `abort` over RPC and then a prompt asking for the report,
which names each cut call and what it ran,
at most `REPORT_RESERVE_CUT_ROUNDS` (two) times and never after an assistant message that said words came after a cut.
The feed notes `call_cut`,
`call_cut_abort` and `report_after_cut`.
A run whose call was cut cannot end `idle` or `empty-answer` before the report it was asked for arrives:
the abort settles Pi with an empty assistant message,
and a look after that settle is not the run's answer while the report is still owed.
A run that says nothing after the report was asked for ends on its wall clock;
one whose report arrives settles idle.

When the turn cap is reached,
the driver cuts any call still open,
asks for the report (`report_at_turn_cap`),
waits for one answer bounded by the wall clock or `REPORT_RESERVE_CEILING_SECONDS`,
and ends the run `turn-cap` with that report in `lastAssistantText`.
A run that was already inside the stretch when watched,
as a quick run is,
and a run watched with a wall clock that never ends and far below its cap,
sends no notice.
The ceilings of the defaults come from 62 finished runs read on 2026-12-25
under `~/temp/agent/resume-codex-session-01a295da-2026-12-22/match-old-tests-with-rust-tests-run-folders`:
54 ended `idle` and 8 ended `wall-clock`,
their last tool call to last assistant message took 28.5 s at the median and 186.7 s at the longest,
and their longest tool call took 1,260.2 s,
with 901.1 s at the 95th percentile of the longest call of a run.
The default is a share of the run's own wall clock under that ceiling:
one fifth for the stretch and one fifteenth for the reserve.
The parse controls cover runs of 10,
30 and 60 minutes and four hours.
The stand-in Pi plays these cases in `src/stand-in-pi-last-stretch-plays-fixture.ts`,
and its tests are `src/last-stretch-of-a-run.unit.test.ts`.

### A command that writes no byte is ended

A shell command that holds an agent's place without writing a byte anywhere is ended by the driver,
and the agent reads as the result of its call that the driver ended it,
after how long it wrote no byte,
and that long work belongs in a unit of its own
(issue 7003).
The rule is silence,
not duration:
a command that keeps writing is never ended,
however long its call runs,
which leaves a build,
a test whose output goes to a file,
and a remote machine that answers alone.

The idle limit is `IDLE_COMMAND_MILLISECONDS` in `src/idle-command-constants.ts`:
fifteen minutes.
It stands far beyond both measurements it was chosen from,
measured on 2026-12-16 and kept beside the constant.
Over the finished feeds in `~/temp/agent/pi-runs`,
the longest finished `bash` call at the 99.9th percentile took 7.0 min
(all tools 6.67 min),
and the longest took 334.1 min.
Over real builds on this machine,
the longest stretch in which no process under one wrote a byte was 1.02 s for `package/pi-shared/subagent-driver`,
1.77 s for `package/shared/logger-core`,
and 0.92 s for `package/shared/async-time-core`.
A silent `sleep 30` wrote no byte for 30.3 s,
and a command waiting on a unit of its own wrote no byte for 5.0 s while the unit worked.
`PI_RUNS_IDLE_COMMAND_MILLISECONDS` shortens the limit in the driver's own environment for a test or a demonstration,
as the start-up answer variable does.

The driver looks on every tick of its watch,
every `POLL_MILLISECONDS` (300 ms),
at the detached shell processes Pi's own bash tool starts
(`detached: true` in `dist/core/tools/bash.js` of `@earendil-works/pi-coding-agent`).
A root is the detached child of Pi whose process group is its own,
and it is matched to the open `bash` call whose command it runs:
its command line is the shell with the command after `-c`,
or the program a shell became when it replaced itself with a simple command,
or the one root and one open call left unmatched.
The watch reads `/proc/<pid>/io`'s `wchar` over the command's whole process tree,
read from `/proc/<pid>/task/<pid>/children`.
Any new process in the tree,
any change of a count,
and any process of the command in a unit or scope other than the run's own resets the silence.
A command that waits with `systemd-run --user --unit=<name> --wait` on a unit the manager still runs is not ended either:
its work runs in that unit's cgroup and not in its tree,
so a `systemd-run` process in the tree that names a unit which still has a process in the process folder resets the silence too.
A command already running in a unit or scope of its own,
such as one a `systemd-run --user --scope` moved there,
is left alone by the same cgroup unit comparison.
So a working command is not ended,
and a command waiting on its own unit is told from one that has gone quiet for good.
A process that writes no byte for fifteen minutes in no unit of its own is ended even if it is busy:
the rule is bytes written,
and a long calculation that never prints belongs in a unit of its own.

When the silence reaches the limit the driver:
notes the ended command on the feed as `ended-command`;
writes its line to `ended-commands.jsonl` in the run folder;
sets `endedCommands` in the summary,
one entry per ended command;
and sends `SIGKILL` to the command's process group and every process in its tree,
never to Pi and never to a process the command did not start.
The summary field is absent when the run ended no command,
so a reader counts over a runs folder the runs that needed one.

The result of the call is replaced by the extension Pi loads beside the masking and main-checkout guards,
`src/ended-command-notice-extension.ts`,
named on the command line after the guard's extension.
Its `tool_result` handler reads the line the driver wrote for that call,
keeps what the command had printed before it went quiet,
and answers with the sentence that says the driver ended it,
how long it wrote no byte,
the call's open time and the idle limit,
and that long work belongs in a unit of its own,
such as `systemd-run --user --slice=agent-work.slice --unit=<name> --wait <command>`.
The result is marked as an error,
and the agent goes on in the same run.

### The desktop is told too, once per naming

The same line also reaches this machine's desktop,
once for each naming
(the owner's answer of 2026-12-01 in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "Four answers of the morning of 2026-12-01").
It is sent from the driver and not from a start of a run:
the driver holds the set of calls it has already named,
so the one process that appends a line is also the one that can announce it once,
while every start of every run prints the same lines again and keeps nothing by which it could leave one out.
The notification is posted through [`@monochromatic-dev/desktop-notification-core`](../../desktop-notification/core/README.md)
on a channel of its own,
`monochromatic-pi-agent-stuck`,
which System Settings lists as "Pi agent stuck"
([why each kind has a channel](../../../doc/decision/plain-notify-send-is-deprecated-everywhere.md)).
It comes from the application `Pi`,
is titled `Pi agent stuck?`
and reads `<run>: <line>`,
with the run named in front of the line because a desktop showing several runs has nothing else to tell them by.
It has normal urgency,
pops up,
and goes away as the notification server's own rule says.
Switching its pop-up off in System Settings keeps it in the history.

A delivery is started and never awaited,
and the notification package gives up on a bus step after a few seconds,
so a desktop that is slow,
refusing or absent neither ends nor holds a run;
a driver about to end waits that long for a delivery still under way.
A delivery that did not go out leaves one line on the driver's standard error,
which is the run's unit journal,
and the run goes on as if it had been told;
nothing about a run is ended,
signalled or steered by a notification,
and nothing about what was sent is kept anywhere.
The call itself is announced as the folder holds it:
a call the driver names in two starts is in the folder twice,
and is announced twice for that reason alone.

The notification needs two things of the machine.
One is the session bus,
and a driver's unit has it:
a unit is handed `HOME` and `PATH` of its own and inherits the rest of the user manager's environment,
which on this machine carries `DBUS_SESSION_BUS_ADDRESS` and `XDG_RUNTIME_DIR`
(measured 2026-12-01 in a `systemd-run --user` unit of the shape a launcher makes).
The other is the notification library,
built in the checkout the driver runs from:
`pants --no-pantsd export-codegen //package/desktop-notification/core:build`.
The driver's own build does not run that,
because a start of a batch stops when that build fails or takes over two minutes,
and a notification is no reason to stop one.
A machine that lacks either says so in the one line on standard error,
rather than failing the run.

### Checking in on one run

When a line names a run,
`check-in-on-pi-runs` says where it stands:

```sh
check-in-on-pi-runs --runs-folder=$HOME/temp/agent/pi-runs --unit=pi-copy-route.service
```

```text
=== pi-copy-route.service
up 48 min; main pid 3269231; ~/temp/agent/pi-runs/copy-route-4/feed.jsonl
feed quiet 6 min; last call open: bash, started 41 min into the run: pants --no-pantsd export-codegen //package/<category>/<name>:test.unit
processes under the agent: 6; the 6 oldest:
  pid 4300 ppid 4242 12m S wait=do_wait 0 processors on average bash -c pants --no-pantsd export-codegen //package/<category>/<name>:test.unit
  pid 4301 ppid 4300 8m R - 1.2 processors on average node tools/lint.mjs --config=oxlint.mjs
```

A quiet feed is usually a long test run,
so it reads the processes before it says anything:
each line carries the age,
the state,
the kernel call the process is waiting in,
the processors it used on average,
and its command,
which tells a run waiting on a test suite from one waiting on a child of its own
and from a program that is spinning.
The average is the processor time its record has used divided by its age,
read from the same process table as the rest of the line,
for every program that belongs to the run by its unit,
a scope started from it,
or the working-folder fallback the watch uses.

It reads each process's command line and never its environment.
The age of a unit is the difference between now and the start systemd stamped on the monotonic clock,
so no wall clock can move it.

A unit is `pi-<task>.service` and each attempt of that task writes `<task>-<number>`,
so the run going now is the highest number of that name in the runs folder.
A name the driver records itself would say this more directly;
until a run writes its own folder into its summary,
the two names are all there is to go on.

### What the watch cannot bound

Every wait the command takes is bounded by `--deadline-seconds`:
the wait between looks is cut to what the deadline leaves,
so the command ends even when no run ever passes a limit.

What no in-process bound reaches is a file system call on a folder that stops answering,
here as in a run of the driver,
and one look reads every finished feed.
Run the command as a systemd unit with its own `RuntimeMaxSec` when that matters,
or give it a smaller `--deadline-seconds`;
the driver README says why a call that cannot be cancelled also cannot be waited out.

### What the tests reach

`PI_RUNS_BUSY_PROCESSORS` and `PI_RUNS_BUSY_SECONDS` give the watch's processor bars values of the test's own,
so a small program spinning one thread for a moment crosses them.

`PI_RUNS_START_UP_ANSWER_MILLISECONDS` gives the three start-up answers a bound of the test's own,
in milliseconds.
The shipped bound is two minutes and no unit test can spend that on each of the three answers,
so a test that needs a Pi which never answers sets this.
A launcher never sets it,
so no run of this machine is bounded by anything but `START_UP_ANSWER_MILLISECONDS`.

`systemctl` and `ps` sit behind one seam,
a function that runs a command and answers with what it printed,
and the units a look judges are handed to it.
A test writes its own runs folder,
hands over its own units,
and needs neither a running unit nor a process table.

## Watching the session's agents and sending one back

Unapproved and non-final:
written and tested on 2026-12-18;
the two scratch scripts stay in place until the coordinating session switches over after the merge.

`wait-leaving-out-the-ended.py` and `send-back.py` lived in the coordinating session's scratch folder under
`${HOME}/temp/agent`,
where the day-old cleaner removed `send-back.py` on 2026-12-18 and stopped every
send-back until a snapshot restored it.
Their rules are now commands of this package:

- `wait-for-ended-silent-or-spinning-agents` takes `--state-folder` (required),
  `--deadline-seconds`
  (required),
  `--runs-folder` (default `${HOME}/temp/agent/pi-runs`),
  `--period-seconds` (default 10) and `--checkout-folder` (default the checkout above the current folder),
  and
- `send-back-an-ended-agent` takes `--name` (the full run name),
  `--run` (the new attempt's number),
  `--brief` or `--turn-cap-continue`,
  and optional `--branch`,
  `--runs-folder`,
  `--checkout-folder`,
  `--state-folder` (default `${HOME}/temp/agent/small-code-repairs-2026-12-15`) and `--turn-cap`.

`PI_RUNS_PROCESS_FOLDER` names the process records folder the spinning check reads,
`/proc` by default,
as it does for the package's other watches.

### `wait-for-ended-silent-or-spinning-agents`

The watch reads the state folder's `keys.txt`,
`handled.txt` and `ended-and-not-merged-yet.txt` on every look:

- A key is the first forty characters of a run's name.
  An entry in `handled.txt` names the key and,
  after a tab,
  the run folder it handled.
  It leaves the key alone only while that run folder is the newest run folder of its name,
  so a later run of a reused name is reported when it ends.
  A legacy entry naming only the key,
  and a word in `ended-and-not-merged-yet.txt`,
  leave the key alone as before.
  A key whose text appears in the manager's active unit listing is still running.
  Every other key is an ended agent.
- A run name longer than forty characters whose key another long run shares is a twin.
  When one twin's unit and launch unit are gone and its summary was written less than a day ago,
  the watch names its whole name,
  because the short key stands in the listing for as long as the other twin runs.
- A silent agent is a listed `pi-<name>.service` whose run feeds have written nothing for twenty minutes.
  It is named once in forty minutes (`silent-told.json`),
  with the line `SILENT <minutes> min <name>: read its open command and end it when it does nothing`.
- A spinning program is one `ps` reports with at least ten minutes of age and more than 1.5 processors on average
  whose working folder lies under a run worktree (`/.claude/worktrees/pi-`).
  It is named once
  (`spinning-told.json`,
  last two hundred entries),
  with the line
  `SPINNING <minutes> min, <average> processors: <pid> <name> in <worktree>: read its command` and the rest:
  `and end it when it cannot finish`.
- The newest rule sends an agent whose newest summary (by modification time among the folders sharing its key)
  says `endReason: turn-cap` back once through `send-back-an-ended-agent --turn-cap-continue`,
  printing `SENT BACK ON TURN CAP <name> as run <next> <ISO time>`.
  The attempt it was sent from is remembered in `sent-back-on-turn-cap.json`;
  a newest attempt at that number or the one after it is a second cap in a row and
  is reported as `ENDED` for the coordinator.
  A send-back that fails prints `TURN-CAP SEND-BACK FAILED <name> <tail>` and also leaves the key for the coordinator.
- When the look finds something to act on it stops and prints `ENDED <keys or twin names> <ISO time>` or the
  quiet lines above.
  Otherwise it looks again after `--period-seconds`,
  and prints `DEADLINE passed, every code round still runs; no agent ended` when the deadline passes.
- A read of the watch's own state files that fails or takes too long prints
  `STATE READ FAILED: <why>; looking again` in one line and is tried again on the next look within the watch's deadline.
  A watch that still cannot read them at its deadline ends with
  `DEADLINE passed and the watch's state files could not be read: <why>` as its last line and exits 1.
  A watch that ends for a reason other than an agent's end,
  its deadline included,
  exits 1 and says why in its last line;
  one that ends on an agent's end exits 0.

### `send-back-an-ended-agent`

The command continues an ended agent in its own conversation under its own run name and branch:

- It wraps the new brief's title and body in the head and tail every brief carries
  (`src/briefs/send-back-template.ts`,
  copied from the session's own briefs:
  the rules file,
  the quoted synthetic-load rule,
  the workstation and Git rules,
  and the commits and report section).
  It writes the whole brief beside the brief it was made from,
  replacing `.md` with `.whole.md` or adding `.whole.md`,
  and wraps `--turn-cap-continue`'s own brief the same way.
- The session file comes from `summary.json`'s `sessionStats.sessionFile` of the highest numbered run folder
  that has a session.
  A newer attempt with no session,
  such as one whose only record is `refused-start.json`,
  is skipped with one line naming it and why.
  A name with no attempt that has a session ends with one plain line naming the attempts it skipped and exits 1,
  never with a stack trace.
  The branch is the one `git worktree list` names for `<checkout>/.claude/worktrees/pi-<name>`;
  when no worktree names it,
  the one the run's brief folder records in `<name>.branch`
  (the brief folders named in the state folder's `started.txt`,
  then `queue.txt`,
  newest line first,
  and a brief file's own folder),
  provided that branch exists in `refs/heads`;
  and when neither names it,
  the first branch holding the run's name from `git for-each-ref`.
  `--branch=<branch>` names the branch when no record holds.
  If the branch exists and `<checkout>/.claude/worktrees/pi-<name>` is gone,
  the command makes the worktree itself with `git worktree add <path> <branch>` before asking for the launch unit.
  That add is waited for as long as the wrapper's notices say it is working,
  never killed;
  when it must stop waiting the command leaves it running and says so in one plain line.
  When the add has ended the command judges it by whether the worktree stands registered on the branch in
  `git worktree list --porcelain`.
  A managed ZFS clone has a separate `locked` field.
  The driver matches the path and branch in the same record
  and goes on to start the agent in the same call.
  When no branch can be found,
  it prints one plain line naming the worktree path,
  `<name>.branch` record and `git for-each-ref` it looked for and the `--branch=<branch>` option that settles it,
  and exits 1 without a stack trace.
- It asks the manager for `launch-<name>-<run>` through `systemd-run --user`,
  with the same caps the script gave:
  `MemoryMax=1G`,
  `CPUQuota=100%`,
  `TasksMax=256`,
  `IOWeight=1`,
  working directory `<checkout>/package/pi-shared/subagent-driver`,
  standard output `truncate:<whole brief>.out`,
  and this package's `start-pi-run-in-a-worktree` with `--session`,
  `--run`,
  `--cpu-percent=400`,
  `--memory=6G`,
  `--tasks=2048`,
  `--wall` with the time one task has to fit in (`TASK_TIME_LIMIT_SECONDS`),
  `--provider=rate-limit-fallback`,
  `--model=writer` and the cap.
- The cap,
  when `--turn-cap` is not given,
  is a quarter above the most turns of the runs that ended with
  `endReason: idle` whose summary was written in the last seven days,
  read from the runs folder;
  with none in the window it is the script's fallback of 400 turns,
  so 500 after the quarter.
  `--turn-cap` overrides it.
- The run's key is removed from `handled.txt`,
  including an entry that names a run folder,
  and from `ended-and-not-merged-yet.txt` when either file holds it,
  each file rewritten by renaming a new file into place,
  so the watch reports the new run's end once;
  `--state-folder` defaults to `${HOME}/temp/agent/small-code-repairs-2026-12-15`,
  the folder the landing command reads.
- It prints `sent back to <branch> | turn cap <cap> | exit <status> <head of standard error>` and exits 1 when
  the manager's command did not end at 0.

The commands' unit tests are `src/send-back-an-ended-agent.unit.test.ts`,
`src/the-agent-watch-names-ended-silent-spinning-and-turn-capped-agents.unit.test.ts`,
`src/a-watch-state-read-that-fails-once-is-tried-again.unit.test.ts` and
`src/the-agent-watch-names-are-read-from-the-built-package.unit.test.ts`.
Each uses a throwaway home and stand-ins for the manager,
`systemd-run`,
`git`,
`launcher`,
`ps` and the process records,
and touches no unit of this account and no folder of the account's runs.

## Landing a finished branch onto main one at a time

Unapproved and non-final:
written and tested on 2026-12-18;
the three scratch scripts stay in place until the coordinating session switches over after the merge.

The session landed finished branches with three scripts under `${HOME}/temp/agent`,
where the day-old cleaner removed them on 2026-12-18 and stopped landings until a snapshot restored them.
`land-a-finished-branch-onto-main-one-at-a-time` now does that work as a command of this package,
keeping the settings file shape and the printed words so the session switches by changing only the command it runs:

- one landing reads a settings object from standard input:
  `find`,
  `subject`,
  `body`,
  `checks`,
  `note`,
  `close`,
  `leave`,
  and the optional `after` commands;
  the command connects standard input to its own process,
  so `pants --no-pantsd run //:node -- package/pi-shared/subagent-driver/src/land-a-finished-branch-onto-main-one-at-a-time.ts -- ... < spec.json`
  hands the settings file on standard input;
- `--line <spec.json>...` lands each settings file in turn,
  keeping each one's output in a `.log` file beside it,
  running its `after` commands in the main checkout once it landed,
  and exiting non-zero when any specification did not land,
  was red,
  had checks that did not run,
  or failed its issue settlement;
  `--line` with no specification is refused before any log is written;
- `--commit-on-main <subject> <path>...` commits named paths in the main checkout.

One lock covers every landing's merge onto main and every commit on main:
`<checkout>/.git/land-a-finished-branch-onto-main-one-at-a-time.lock`,
a directory made with `mkdir`,
whose owner file names the holding process
so a later command can clear one a killed holder left.
The lock is held only for the merge onto main,
its commit and the main checkout's package links,
with that reason written beside the lock call;
it is released before the checks worktree,
its package links and the checks,
so one landing's checks run beside another landing's merge and checks.
Each waiter makes a numbered ticket directory under `<lock>.tickets` beside the lock,
also made with `mkdir`,
and only the oldest live ticket may make the lock,
so a later waiter cannot take the lock ahead of an earlier one.
A ticket whose owner process is gone is stale and is renamed aside before removal,
the same way a stale lock is.
`--lock-file` names another lock,
and `--lock-wait-seconds` bounds the wait (one day by default).

A landing:

1. Finds the local branch whose name equals `find`,
   even when longer branch names also hold it,
   or otherwise the one local branch whose name holds `find`,
   and reads the key the session's state files name it by from `--runs-folder` and `--state-folder`.
   When no branch equals `find` and zero or several hold it,
   the landing refuses and names them,
   saying that none is named exactly `find`.
2. Asks `git merge-tree --write-tree --name-only main <branch>` for conflicts and prints them on the branch line,
   but does not refuse on them:
   only the wrapper's merge decides which conflicts it rebuilds as listed built files
   (`monochromatic-git-policy-cli.config.jsonc`,
   `builtFiles`).
   A conflict that rebuilds lands;
   any other conflict parks or aborts and is taken back,
   prints `NOT merged: conflicts`
   and leaves `main` untouched.
3. Merges the branch into `main` in `--checkout-folder` with `--no-ff` and the settings' subject and body as messages,
   times the Git merge call alone,
   and prints `git merge alone took ... s with ... worktrees standing (issue 7013)`;
   it brings package links up to date when `pnpm-lock.yaml` moved.
   A merge that still fails aborts (and takes back a merge the wrapper parked) and prints `NOT merged`.
4. Removes the branch's worktree with plain `git worktree remove` and never `--force`,
   reporting `worktree gone` or `WORKTREE KEPT: ...`.
5. Makes a fresh detached worktree of the merged commit under `<checkout>/.claude/worktrees/landing-checks-...`,
   waits for the relink record the Git wrapper handed to the commit service to settle there when its report names one,
   lets the checks run when that report says pnpm relinked the worktree itself even if Cargo's queued hand-over makes the
   report line say `has work queued`,
   or runs `pnpm install --offline --frozen-lockfile` in that worktree when a plain Git add or a failed inline pnpm relink
   left it with a lockfile and `node_modules` and no relink record,
   and when the queued relink record settles as failed for missing offline metadata (`ERR_PNPM_NO_OFFLINE_META`),
   runs one online `pnpm install --frozen-lockfile` in the checks worktree itself before the checks,
   with a failed online install leaving the checks not run and the landing exiting non-zero with that install's words,
   and runs each check the settings name there,
   adding a package's `build` target before its first check when that worktree's `BUILD` file declares a `build` target and
   its target for the check does not already depend on `build`,
   and always runs the root `//:check:files` task,
   each with `FILE_ENFORCER_IDLE_SECONDS=1`;
   one second is low enough that a per-worktree file-enforcer server exits about a second after its check's last client
   (the setting's default is 120 seconds).
   Pants gives a task only the environment variables its `BUILD` target names in `extra_env_vars`,
   so every root target that runs `//:file-enforcer` lists `FILE_ENFORCER_IDLE_SECONDS` there,
   and the variable reaches the server the `//:check:files` target starts.
   Before removing the worktree,
   it waits,
   bounded at 30 seconds,
   until no `file-enforcer serve --root <that worktree>` process remains,
   finding their PIDs in `/proc` and waiting on each PID,
   and then waits,
   bounded at five minutes,
   until no process has its working folder inside the checks worktree,
   so a child its checks left behind and the wrapper's queued Cargo repair no longer hold the clone;
   the five-minute bound comes from the 2026-12-20 landing whose queued Cargo repair process was gone a few minutes after it
   refused the removal,
   then removes the worktree once the checks end,
   whether they passed or failed,
   so another writer's uncommitted files in the main checkout neither decide a verdict nor get touched or read,
   and a cleanup failure never turns a landed branch into `DID NOT LAND`:
   when the removal leaves the worktree behind,
   the landing names it in its last line (`checks worktree left behind: <path>`) and exits 1.
   The worktree is removed through the wrapper's `git worktree remove --force <path>` and never by removing its folder directly:
   because a mounted clone answers `EBUSY` to removing a mount point,
   a failed removal waits for the mount point to leave the mount table (bounded at 60 seconds)
   and tries the wrapper's removal again.
   A worktree that still could not be removed is recorded in
   `<checkout>/.git/landing-checks-worktrees-left/` with the landing process's number.
   Before its own checks run,
   each landing reads those records and lists the registered worktrees under
   `<checkout>/.claude/worktrees/landing-checks-*`,
   and removes each one whose landing process has ended
   (the recorded process number,
   or the number in its folder's name),
   through the wrapper's unforced `git worktree remove -- <path>`.
   Its line reads `earlier landing's checks worktree gone: <path>` or
   `earlier landing's checks worktree could not be removed: <path>: <reason>`,
   and a removal that still cannot happen keeps its record for the next landing.
   Package and root tasks run through `pants --no-pantsd run` for a committed `run_shell_command` target and
   `pants --no-pantsd export-codegen` for every other target;
   independent checks that need the same goal and argument words are handed to one Pants call so Pants runs their targets
   beside each other,
   while a build or native target runs in an earlier wave before the check that reads what it builds,
   and different goals run in concurrent Pants calls;
   each line says its exit and elapsed seconds,
   and its output is kept in `land-<task>.log` in the state folder.
   A red Pants call names each check of it that failed and each that passed,
   and quotes the failing check's own failing lines bounded,
   never the first line of the wave.
   Pants prints one `ProcessExecutionFailure` and its `Completed:` line for every target,
   failing ones included,
   so a red call holding more than one check cannot tell the checks apart:
   the landing says so and runs each check of that call again on its own to find out which failed and which passed,
   keeping each check's own output in its `land-<task>.log`.
6. On any failing check prints
   `RED, no issue touched: [...] (<branch> landed on main and a check after the merge is red)` and exits 1.
   Only when every check is green does it close each issue of `close` and comment on each issue of `note` through `gh`,
   then print `LANDED <branch>`.
   A non-zero `gh` call prints its `close <n> exit <status>` or `note <n> exit <status>` line,
   prints `ISSUE SETTLEMENT FAILED: <branch> landed on main and its issues were not all settled: <calls>`,
   and makes the landing exit 1;
   in `--line` mode the specification is summarized as `<spec> LANDED, ISSUE SETTLEMENT FAILED: <calls>`,
   the closing line names it under `landed on main with issue settlement failed`,
   and no `after` command runs for it.
   In `--line` mode a landed branch with a red check is summarized as `<spec> LANDED, RED`,
   and the closing line names it under `landed on main with RED checks` instead of under `did not land`;
   the branch really is on main then,
   and a reader must not take it for unmerged.
   When a landing's checks worktree could not be removed after its checks ran,
   single mode prints `LANDED, CHECKS WORKTREE LEFT: <branch> landed on main but its checks worktree could not be removed: <path>`,
   `--line` mode summarizes the specification as `<spec> LANDED, CHECKS WORKTREE LEFT: ...` (or appends
   `; checks worktree left behind: <path>` to its `LANDED, RED` or `LANDED, ISSUE SETTLEMENT FAILED` summary),
   the closing line names it under `landed on main with checks worktree left`,
   and the command exits 1;
   an `after` command does not run for it.
   When the branch merged but the checks worktree could not be made,
   its package links could not be relinked,
   or another failure stopped the checks before they ran,
   it prints `CHECKS NOT RUN, no issue touched: <branch> landed on main and its checks were not run: <why>`
   and exits 1,
   names the branch in `--line` mode as `<spec> LANDED, CHECKS NOT RUN: the branch is on main and its checks were not run: <why>`,
   and the closing line lists it under `landed on main with checks not run` with the reason,
   never under `did not land`:
   the branch is on main and its checks still owe a run,
   so nobody lands it twice or forgets to check it.
   No issue is closed or noted and no `after` command runs in that state.
   A line with any specification that did not land,
   was red,
   had checks not run,
   failed its issue settlement,
   or left a checks worktree behind exits 1.

Options:
`--checkout-folder=<folder>` (the checkout this command runs in by default),
`--runs-folder=<folder>` (default `${HOME}/temp/agent/pi-runs`),
`--state-folder=<folder>` (default `${HOME}/temp/agent/small-code-repairs-2026-12-15`),
`--lock-file=<folder>`,
`--repository=<owner/name>` (default `Aquaticats/Monochromatic`),
`--lock-wait-seconds=<n>` (default 86400),
and `--check-timeout-seconds=<n>` (default 1800,
from the daily update's 30-minute Rust check bound in
`package/monorepo-task/core-exec/src/daily-update-check-bounds.ts`).

The scratch scripts' device-specific parts are left out:
the host's btrfs check and environment,
the Beam oxlint runner,
bringing main into a plugin-bundle worktree,
waiting for `origin/main` after the merge,
and the removed `podman system migrate` line.
`leave` stays in the settings shape but settles nothing here.

The command's unit tests are in `src/land-a-finished-branch-onto-main-one-at-a-time.unit.test.ts`.
They run against a throwaway Git repository with its own `HOME`,
`runs` and `state` folders,
with stand-ins for `pants`,
`pnpm`,
`gh` and a merge that rebuilds a conflicted built file;
the real Git creates the merge and the worktree,
and the tests cover a clean merge,
a built-file conflict that reaches the merge and lands,
a conflict,
a red check,
a check importing a workspace dependency after its package links are relinked,
a merged branch whose checks worktree could not relink reported as on main with its checks not run in both modes,
a waited-for file-enforcer server and a red merge still reported as `LANDED, RED`,
a failed removal's record and the next landing removing the earlier checks worktree after its landing process ended,
a checks worktree removal tried again after one failure,
and a landing naming the checks worktree it left behind on its last line and exiting 1,
an untracked file in the main checkout that does not turn the landing red,
and a held lock.
The checks-worktree record and the removal of earlier landings' checks worktrees are also covered by
`src/the-checks-worktrees-a-failed-removal-left.unit.test.ts`,
which reads the root `BUILD` file-enforcer targets' forwarded variable,
writes and reads back records,
and shows an ended landing's worktree removed unforced while a live landing's worktree stays.
The checks worktree's package-link state is tested in `src/the-package-links-of-a-checks-worktree.unit.test.ts`:
the report line `0.6.1-alpha.119` printed when pnpm relinked inline while Cargo stayed queued lets the checks run,
a relink line promising the commit service runs it without a readable record id is refused,
and a queued relink record waits until the service settles it.

The lock's arrival order and a dead waiter's ticket are tested in `src/lock-of-a-landing.unit.test.ts`:
it starts waiter processes against a throwaway lock folder and the built package,
shows that a later waiter cannot take the lock ahead of an earlier one,
and shows that a killed waiter's ticket is cleared so the next waiter takes the lock.

## Running the driver's commands without Mise

From `package/pi-shared/subagent-driver`,
run a command directly with `node`:

```sh
# package/pi-shared/subagent-driver
node src/<command>.ts <arguments>
```

`node` and `pi` are on the checkout's `PATH`.

## Running this package's tests

`pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:test.unit` runs the package's unit test files,
one Node process per file,
and prints one `[PASS]` line for each suite that came back and a `[FAIL]` line for each that did not;
setting `MONOCHROMATIC_VERBOSE=true` also prints one line per test.

### A test without what it needs fails

Some tests ask this machine's systemd user manager,
its Podman,
its `systemctl` and `systemd-run`,
or this repository's wrapper as its `git`.
Without one of them such a test fails and names what is missing and what was answered.
It is passed over only when the run states that it knows of that absence,
by setting the variable of that thing to anything but the empty text,
and then the harness prints a `[SKIP]` line naming the test,
the reason and the variable,
and the suite lists the test on a `[SKIP]` line of its own,
never on its `[PASS]` line.
A variable whose thing is there changes nothing:
the test runs.

- `PI_SUBAGENT_USER_MANAGER_ABSENT_ACKNOWLEDGED`:
  no systemd user manager answers `systemd-run --user`.
- `PI_SUBAGENT_GIT_WRAPPER_ABSENT_ACKNOWLEDGED`:
  the `git` on the test process's `PATH` is not this repository's wrapper,
  so no commit service starts.
- `PI_SUBAGENT_PODMAN_ABSENT_ACKNOWLEDGED`:
  no account `podman` is on the test process's `PATH`,
  or it does not answer.
- `PI_SUBAGENT_CONTAINER_IMAGE_ABSENT_ACKNOWLEDGED`:
  Podman's store lacks the image the container test runs,
  which no test pulls.
- `PI_SUBAGENT_SYSTEM_MANAGER_TOOLS_ABSENT_ACKNOWLEDGED`:
  `/usr/bin` holds no `systemctl` or `systemd-run` to probe.

A job with a user manager and no Podman sets `PI_SUBAGENT_PODMAN_ABSENT_ACKNOWLEDGED=1`.
A job with Podman and without the image sets `PI_SUBAGENT_CONTAINER_IMAGE_ABSENT_ACKNOWLEDGED=1`.
The `test.unit` task forwards these variables.

A file that tests what the package exports imports the package entry,
`../dist/final/node/index.mjs`,
which is the copy the exports map hands a user of the package,
so the suite exercises the built artifact and not the sources.
Two of the 81 unit test files import no built copy
(counted over the import statements on 2026-11-28):
they run `.ts` stand-ins.
Until 2026-12-19 the one guard test in
`package/monorepo-task/core-exec/src/package-tasks-that-read-the-built-copy-build-it-first.unit.test.ts`
held this package and the 22 others to declaring a build step on tasks that read that copy;
it was removed then,
with those build steps
([the owner's answer](../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md#unit-tests-read-the-build-and-a-test-task-builds-nothing)).
A test task builds nothing:
`test.unit` declares no build step in its committed Pants target,
unit tests import the built `dist`,
and `//:buildAndTest` builds and then tests
([the testing skill](../../../.agents/skills/testing-practices/SKILL.md#test-framework)).
Until 2026-12-19 the task depended on `:build`,
which built the package before the first test file started;
the cost was one build in every run of the task,
measured at 5.053 s alone in the same control group and cap as the suite.
The suite itself took 107.0 s before the declaration and 109.4 s after it,
one run each on a host whose load average was 28.66 and 22.30 at the minute each started.
`pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:buildAndTest` still builds before it calls this task,
and this task builds nothing.

The reader tasks that lint the same copy carry the build that writes it:
`lint.oxlint` and `format.oxlint` depend on `build.js.node`,
the target that writes `dist/final/node`.
`lint:types` builds nothing,
by the owner's answer of 2026-11-29,
and a caller that needs a fresh build runs `buildAndLint:types`,
which runs `build` and then `lint:types`.
`lint` runs `lint:types` then `lint:oxlint` one after the other rather than through the shared fanout template,
so one reader never writes `dist` while the other reads it.
Measured on 2026-11-28 in a worktree whose `dist` was the main checkout's own build,
stamped `2026-11-27T04:59:02.694670030-05:00`:
`lint:types` exited 1 with 42 `tsc` errors before the declaration and 0 after it,
`lint:oxlint` exited 1 with 303 warnings and 47 errors at that copy,
and `lint` reported `Found 0 warnings and 0 errors` at the same stale copy once both declared the build.
With `dist` removed entirely,
both exit 0,
having built it themselves.
The cost is one build per reader,
about a second each in this worktree
(`rolldown` finished 966.24 ms and 1.07 s in the two),
so `lint` builds twice.

## Where this package's lint stands

`pants --no-pantsd export-codegen //package/pi-shared/subagent-driver:lint.oxlint` reports no finding,
and it exits 0 with the line `Found 0 warnings and 0 errors.` and no finding of its own:
measured 2026-11-30 at `387eb26ac2`,
over 340 files and 492 rules.
The same task at `cb598640aa` on the same day reported 10 warnings and 105 errors.

Those came over 81 unnamed return types,
eight discarded bindings,
six function-root `let`s,
four nullish unions,
two `try`/`finally` blocks,
two low-information Symbol descriptions,
two sequential awaits,
and nine single findings of other rules.
Two documents hold what the rule set still costs here:
`doc/lint/sequential-awaits.md` names every loop that must wait for one step before the next,
which is the one rule this package cannot satisfy by shape,
and `doc/lint/semantic-evidence-the-readonly-rule-could-not-read.md` names the one file the
readonly-parameter rule is given no evidence for,
with what that rule would have asked there and the issue that tracks the bridge it comes from (6268).

## What is bounded, and what is not

Every wait for Pi is bounded:
Pi's start-up,
its state and its commands,
the pause between two starts of a Pi that left before taking the prompt,
each command after the prompt,
the watch,
and putting the run away.
Each command keeps its own limit as well,
so one silent answer cannot spend the whole run,
and the run's wall clock is the outer bound of every wait:
a command's silence stops counting while Pi reports a compaction,
and nothing holds a wait past the run's deadline.

What no in-process bound reaches:
a file system call on a folder that stops answering,
and a path where `feed.jsonl` or `stderr.log` belongs that is not an ordinary file.
A named pipe there can keep the driver's own process alive after it has written the summary,
because opening it cannot be cancelled once it has started.
The driver reports what it could not do and writes the summary,
and a run started as a systemd unit is ended by that unit's own deadline.
Its `RuntimeMaxSec` is what bounds the driver itself;
`--wall-seconds` bounds the run.

A failure to keep Pi's standard error is reported as a `problem` line and does not by itself change how the run ends,
because it is the diagnostic record and not the record the caller reads.

The ask a run makes after a refusal for size is bounded by its count rather than by a wait:
one run asks once,
and a session that refuses that size again ends the run.

## Owner answers of 2026-11-10

- Asked whether interactive Pi sessions should get the driver's rule against credential-named variables,
  the owner answered at 2026-11-10T08:23:02-05:00:
  "Leave them as they are (Recommended)".
  So the rule stays on the runs this driver starts and interactive sessions keep their environment.
- Asked how to run Pi for real coding work,
  the owner answered at 2026-11-08T12:43:36-05:00:
  "Forget about --print on a real coding task."
  So a real coding task runs through this driver,
  never a one-shot `--print` call.
