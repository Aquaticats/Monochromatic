<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-a-killed-gits-lock-is-cleared-where-both-births-are-equal
KIND: fix
ISSUES: 6414
TITLE: A lock a killed Git left is cleared by a record where the lock and its PID file carry the same birth stamp, at a cost a Git start does not grow
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/src/native/lock/stale_ref_lock_judge.rs :: an equal time is never read as "later", and a missing one is never read as "earlier"
QUOTE: package/git-policy/cli/src/native/lock/stale_ref_lock_judge.rs :: a review of `d189162e3e` found the equal case removing a live Git's editor-phase lock, which this file measured at one tick of this volume's clock
QUOTE: package/git-policy/cli/SPEC.md :: A lock that any other killed Git leaves (a terminal closed mid-fetch, the out-of-memory killer, a reboot, a release before 0.5.23) blocked every later `git fetch` and `git push` of the same reference with "Unable to create ... File exists" until someone deleted the file by hand.
QUOTE: package/git-policy/cli/src/native/lock/lock_holder_record_reads.rs :: A number alone proves nothing, so the proof is a record of this repository naming that number with a birth identity, and a process table that has no process with that identity.
QUOTE: doc/decision/cli-git-lock-cleanup-pid-file-contents-compared-before-unlink.md :: Before deleting the PID file, read it again and delete only if its contents are also unchanged.
QUOTE: AGENTS.md :: Comparing noisy measurements (timings, benchmarks, model or provider outcomes): measure run-to-run spread on unchanged input first; smaller differences are noise.
REPORT: the reproduction on main and its count, the design you chose and what the held branch would have cost, the record that proves the holder gone, each control red and green, the cost ratios with their ranges, and what you did not verify
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper this repository runs as plain `git`.
A Git killed while it holds `index.lock` or a reference lock leaves that lock behind,
and the wrapper's own entry answers for it:
"A lock that any other killed Git leaves (a terminal closed mid-fetch,
the out-of-memory killer,
a reboot,
a release before 0.5.23) blocked every later `git fetch` and `git push` of the same reference with "Unable to create ... File exists" until someone deleted the file by hand."
The wrapper therefore clears such a lock,
but only on a proof.
The proof it has is the PID file Git writes beside the lock:
`pid_file_standing` (`src/native/lock/stale_ref_lock_judge.rs:155`) compares the two birth times and answers
`Names` only when the PID file is strictly later,
`Older` only when it is strictly earlier,
and `Unproven` for everything else,
because "an equal time is never read as "later",
and a missing one is never read as "earlier"":
"a review of `d189162e3e` found the equal case removing a live Git's editor-phase lock,
which this file measured at one tick of this volume's clock".
The one path that clears is `clear_one` (`src/native/lock/abandoned_lock_proving.rs:234`),
which returns unless the state is `Names`.

What the issue saw,
in its own words:

> A Sonnet review of the lock-holders branch (`faf314ba2f`,
> 2026-11-16) killed real Git eight times on each build and cleared the lock 0 of 8 times on both `main` and the branch:
> the released wrapper's clearing of a killed child's lock does not work here.
> The branch's author then measured both files carrying the same stamp on the branch and on `main` (branch `0746af9337`).
>
> Make the judge treat equal births as "same instant,
> order by the record" (or write the record the next command clears by),
> keep the fix's cost per Git start flat in the number of folders under the Git directory,
> and add a control that kills a real Git and expects the next command to clear its lock.

So on this machine's file system the equal case is every case,
and the wrapper's promise is not kept here.
What is open on the branch that carries the fix is its cost:
"from Git's death to the wrapper's exit at a 6% CPU quota,
100 locks take 350.88 ms against 1.06 ms on `main` (327.66 times),
and 200 locks 545.76 ms against 1.45 ms."

One thing on `main` is newer than the issue's check and decides how much of the design has to be built:
the wrapper already writes records of the processes it starts
(`src/native/lock/lock_holder_records.rs`) and already judges a lock by one:
"A number alone proves nothing,
so the proof is a record of this repository naming that number with a birth identity,
and a process table that has no process with that identity."
(`src/native/lock/lock_holder_record_reads.rs`,
`proved_gone_writer`).
`clear_one` refuses before it ever asks those records,
because the PID-file comparison answers `Unproven` first.
Read that machinery before you design anything.

## Your task

One thing:
the next command clears the lock a killed Git left,
where the lock and its PID file carry the same birth stamp,
and a Git start costs what it costs on `main` whatever the number of folders under the Git directory.

1. Reproduce it on `main` first,
   with a control shape the issue gives:
   kill a real Git child the test itself started,
   while it holds a lock,
   and count how many times the next wrapped command clears it.
  Do this for `index.lock` and for a reference lock (`refs/heads/<branch>.lock`),
   and say what each answered.
  A few runs of each arm,
   as the rules of this round say;
   the issue's eight kills per build is the shape,
   not a campaign.
2. Read the held branch before you design:
   `fix/git-policy-cli-watch-for-a-killed-gits-lock-costs-a-git-start-nothing-that-grows-with-the-folders-under-the-git-directory` at `f6dce5b9f7` on origin,
   and the earlier tips the issue's comment names.
  Read its last commits and what its author measured,
   and say for each of its findings what it would cost to build on `main`.
  Your branch merges to `main`,
   so it cannot carry that branch's 55 commits with it:
   a commit of it may come into your branch only when it stands alone,
   builds,
   and its control passes,
   and then you say which you took and why.
3. Design the proof for the equal case until a disqualifying problem shows,
   and record the alternatives you dropped with what dropped them:
  a record of the process the wrapper started,
   read where the births are equal;
  a hard link to the lock's PID file standing in for the two stamps,
   as the held branch's design of 2026-11-14 had it;
  the kernel's own answer about the file,
   where one exists;
  whatever else you find.
  Rank what survives by what each proves about a live writer,
   with the reason for every adjacent pair.
4. Build the one that proves the most,
   and keep both of the rules the two records already state:
  a lock is only removed on a proof its holder is gone,
   and never while any program can write into it;
  "Before deleting the PID file,
   read it again and delete only if its contents are also unchanged."
  The PID file's own proof does not get weaker:
   the equal-birth caution stays for the path that reads only the two stamps.
5. Cost,
   measured as the issue asks:
   from Git's death to the wrapper's exit,
   and a plain Git start,
   at several counts of locks (100 and 200 at least) and at several counts of folders under the Git directory,
   against `main` in the same rounds with the same binary shape.
  Report each as a ratio to `main` with its range,
   and measure run-to-run spread first:
  "Comparing noisy measurements (timings,
   benchmarks,
   model or provider outcomes):
   measure run-to-run spread on unchanged input first;
   smaller differences are noise."
  A start whose cost grows with the number of folders or locks is the defect the held branch's finding 4 recorded,
   and it is not done until it is flat.
6. Controls,
   each red on `main` first:
  - a real Git killed while it holds `index.lock`,
    whose lock the next command clears,
    and the person's line for it;
  - the same for a reference lock;
  - a live Git's lock that is never cleared,
    which is the caution the equal birth protects;
  - a lock whose PID file is another program's,
    still kept.
7. Every sentence of `SPEC.md`,
   `README.md` and the judge's own docs about this clearing,
   corrected to what the code then does,
   with what is still not proven if anything is.

## What the build has to meet

- Red on `main`:
  the new control fails on `main`'s code with the count it measured (0 of N cleared),
  and passes with your change.
- A person's answer:
  the later command says plainly that it cleared a lock a killed Git left,
  names the file and the proof,
  and,
  where it keeps one,
  says what it found and the command that clears it by hand.
- The cost is not the wrapper's to pay:
  a Git start's cost stays inside the run-to-run spread of `main`'s,
  and the cost from a Git's death to the exit does not grow with the folder or lock count.
- The package's tasks,
  once each after your last change,
  from your worktree's root:
  `mise run //package/git-policy/cli:native:check`,
  `mise run //package/git-policy/cli:lint:clippy`,
  the modules of the files you changed through `mise run //package/git-policy/cli:native:test:host -- <the module path libtest prints>`,
  and the whole `source_guard` module as the guide asks of a round that changes Rust under `src/native/`,
  naming every `test result` line.
- A control that starts the wrapper's service or a Git carries a runtime directory of the round's own and no session bus address
  (`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md`),
  and every signal goes to a child the control itself started.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both whole before your first change.

## What your report must say

- the reproduction on `main`,
  for both locks,
  with the counts and the commands;
- what you read on the held branch and what each of its findings would cost on `main`,
  and which commit,
  if any,
  you took;
- the proofs you designed,
  what dropped each,
  and the ranking with its reasons;
- the one you built,
  and how it proves a holder gone without weakening the PID file's own proof;
- each control's red on `main` and its green,
  with both `test result` lines;
- every cost as a ratio to `main` with its range,
  with the spread measured first;
- the pages you corrected;
- what you did not verify,
  and why.
