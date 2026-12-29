# `no-await-in-loop` suppressions in the subagent driver

## Rule and configuration

`package/config/oxlint/src/rule/correctness.ts` enables `eslint/no-await-in-loop` as a warning,
and this package's lint exits 1 on any warning.
The Oxlint rule has no options and no allow-list,
so turning it off for this package would loosen a lint rule,
which needs prior approval.
Each loop that must wait for one step before the next carries one disable comment,
and the tests use one per wait inside a polling loop.

## Where the order is the design

- The watch (`src/watch-pi-run.ts`):
  every tick looks at the limits,
  reads the next message,
  and waits for Pi's answer before the next tick.
  Delivering two messages at once would reorder the inbox,
  and looking at the limits while a delivery is outstanding would report the end of the run before the message's own feed
  line.
- The starts of a run (`src/starts-of-a-run.ts`,
  made from `src/supervise-pi-run.ts`):
  one start of Pi,
  then the pause,
  then the next start.
  Whether another start is made turns on how the last one ended,
  which is known only after it has ended,
  and two Pis started at once would both take the same prompt.
  The loop is bounded by the number of starts,
  by the time one start-up may take,
  and by the run's own wall clock.
- The wait for runs that should have come back (`src/watch-for-overdue-runs.ts`):
  a look,
  then one wait,
  then the next look.
  One command has to stay up while the runs work,
  and each look reads the whole finished corpus,
  so a promise per look would read that corpus many times at once and separate the waits from the deadline that bounds them.
- The wait for a transcript to pass a mark (`src/waiting-for-a-transcript-to-pass-a-mark.ts`):
  a read of every transcript,
  then one wait,
  then the next read.
  The command exists to keep reading while a long-lived subagent works,
  and each read costs a whole transcript's lines,
  so a promise per read would put one read on top of another and separate the waits from the deadline that bounds them.
- The report of every transcript a command is given (`src/report-or-wait-for-the-context-a-claude-subagent-reads-with-an-answer.ts`):
  one transcript,
  then the next.
  A stop has to name the file it belongs to,
  and the lines have to keep the order the caller wrote its transcripts in,
  so the lines are collected in one order and printed once,
  whole or not at all.
- The test polling helpers (`src/drive-pi-subagent.unit.test.ts`,
  `src/connection-to-pi.unit.test.ts`,
  `src/record-of-pi-run.unit.test.ts`,
  `src/an-agent-container-ends-when-its-run-ends.unit.test.ts`):
  a test waits for a feed line,
  a log line or a reported problem until a deadline,
  reading the file again after each look.
  Reading once and giving up would make every such test a sleep in disguise.
  The container lifetime test waits for Podman's answer about its own named container to change from running to gone,
  asking Podman in a transient service each look,
  so the next look has to come after one wait and the bound.

- The wait for another start's refresh of the built files
  (`src/building-every-pi-plugin-that-owes-a-build.ts`):
  a look at the record that start writes,
  then one wait,
  then the next look.
  The answer is a file another process writes,
  so a promise per look would have to be told when to stop,
  which is the deadline the loop already keeps,
  and reading it once would give up on a start that is a second behind.
- The `git` wrapper preflight's second question
  (`src/git-wrapper-preflight.ts`):
  one answer,
  then the next question.
  Whether to ask again is what that answer says:
  an answer that named the wrapper ends the loop,
  an answer that named another program is a refusal,
  and only an answer that never came asks again.
  A promise per question would ask the wrapper several times over while it is slow to answer once,
  and the count of asks a refusal reports is the number of answers this loop waited for.
- The steps a package declares before it bundles
  (`src/steps-a-plugin-declares-before-its-bundle.ts`):
  one step,
  then the next,
  in the order the package declared them.
  A later step may read what an earlier one wrote,
  which is why the order is the package's to declare and mise's to keep,
  and a promise per step would run them at once;
  the loop stops at the first step that did not end at 0,
  because a step after a failed one would write against what the failed step never wrote.
- A test's wait for the child a shell starts
  (`src/work-the-run-left-running.unit.test.ts`):
  a look at the process folder,
  then one wait,
  then the next look.
  The kernel lists a child only while it lasts,
  so a child that a login shell's profile scripts started and lost is one look of its own,
  and reading the folder once would make the test a sleep in disguise.
  Both records of one look are read together,
  because neither answers the other.

- The landing lock's looks and ticket creation
  (`src/lock-of-a-landing.ts`,
  `src/tickets-of-a-landing-lock.ts`):
  one look at the line and the lock,
  then one wait,
  then the next look,
  and each ticket number is tried only after the last create failed with `EEXIST`.
  A promise per look would let a waiter ask again at once without the pause that lets a holder release,
  and the next ticket number depends on the last one having been taken.

- The covering runs of a commit wait
  (`src/covering-runs-of-a-commit-wait.ts`):
  one git question about a listed run commit,
  then the next.
  A look with many listed runs would otherwise start a git process for every run at once,
  and each answer is cached for the rest of the wait,
  so the order is only to bound the processes one look starts.

- The walk of an entry a removal could not take
  (`src/giving-back-the-owner-bits-of-a-refused-folder.ts`):
  one folder is read,
  its mode given back,
  and what it holds listed before the next folder is taken.
  A container build writes one folder per layer,
  so a promise per folder would open every folder of a build at once,
  and the walk is a stack rather than a recursion because nothing bounds that depth.

- The wait for the manager to let go of a unit it holds
  (`src/a-manager-command-of-the-pi-plugins-rebuild-unit.ts`):
  a look at the units the manager lists,
  then one wait,
  then the next look.
  Whether another look is made turns on what the last one answered,
  and a promise per look would ask the manager several times over while it is busy with one answer,
  which is the state the bound exists for.
  The loop stops at the first look that lists neither unit,
  and the bound is the five seconds the measurements in
  `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md` size.

- The queue reading of a launch (`src/the-queue-state-of-a-worktrees-relink.ts`):
  one relink record is read after the one before it.
  The queue of this repository held 4,337 relink records on 2026-12-07,
  so a promise per record would open every one of them at once and reach the descriptor limit long before it reached the newest
  record naming the worktree,
  and the read has to see every record before it can say which of them is the newest.

- The guard's questions to podman (`src/the-containers-a-podman-command-reaches.ts`):
  one listing is read before the next so podman's database is not asked by two listings at once
  (`doc/troubleshooting/podman-database-locked-under-concurrent-use.md`),
  and each `--cidfile` is read before the next so a failed read names its own path.
  Both loops have at most a handful of steps,
  bounded by the command's own selectors or its files.
- The ancestry walk of a podman hand-over (`src/the-run-unit-of-a-hand-over.ts`):
  each process record names the parent whose record is read next,
  so the next read waits on the last.
  The walk finds the run's own unit above a scope the run started,
  and it stops at a fixed number of ancestors and remembers every process number read,
  so a damaged process table ends the walk instead of looping.

- The passes of the rebuild on a move of `main`
  (`src/refreshing-the-built-files-while-main-moves.ts`):
  one pass over the built files,
  then the commit `main` stands at read again,
  then the next pass when it differs.
  The next pass exists only for a move that landed after the last one read the branch,
  so two passes at once would aim at the same commit twice and could still miss the move between them.
  The loop is bounded by five passes and by 300 s,
  and it is the whole of what the unit's service does.

## Why the other shapes do not work

- Recursion keeps a frame per look for a run that lasts hours.
- A promise chain is forbidden by the repository rule that allows `async` and `await` only.
- `Promise.all` over the inbox starts every delivery at once,
  which the message order forbids.
- A file watcher reports changes that may not be visible yet,
  so a look at the file after each event is still needed,
  and the watch must also see the stop file and the wall clock whether or not any file changes.
- Timers alone cannot replace the wait between looks of the overdue watch:
  the deadline has to shorten the last wait,
  which is one calculation the loop does with what it has left.
