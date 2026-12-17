# A run armed before the system-manager guard became a shell misreads every `systemctl` and `systemd-run` call

Note 2026-12-16T23:25:58-05:00:
`package/pi-shared/subagent-driver/src/arming-the-stand-ins-of-a-run.ts` is now `package/pi-shared/subagent-driver/src/arming-the-stand-ins-of-a-run-from-the-copy-in-its-folder.ts`,
moved 2026-11-30 in `24dc9f48aa`.

Unapproved and non-final.
Found 2026-11-30T07:16-05:00 by the round working on `package/cargo-shadow/cli`'s stop of a scope,
while it ran the crate's own commands in its worktree.
The change that caused it was reverted on `main` at 2026-11-30T07:27:53-05:00 (`21b7a11d62`),
so no run armed from `main` after that point can meet it,
and nothing here was changed by this round:
the files this record is about belong to other sessions.
What is worth keeping is the property behind it,
which neither the change nor its revert touched:
a run's guard links into the checkout that armed it,
so an edit of the guard's entry changes the guard of every run already armed,
and the two halves stop agreeing about a call's words.
The evidence below is from the window the two halves disagreed,
and this round's own guard went back to working when the revert landed.

The round that mended the same window recorded the counts and the fix,
in `doc/troubleshooting/a-merge-changed-the-guard-of-the-rounds-it-was-starting.md`,
which holds the lines that decided the fault and the copy a run is now armed with.

## Symptom

Between 2026-11-30T07:15:33-05:00 and 07:27:53-05:00,
every call of `systemctl` or `systemd-run` made by a run armed before that window fails,
whatever its words are,
with a sentence that names the wrong program and reads the wrong words.

A call of `systemctl --user is-system-running` was answered:

```text
`systemd-run is-system-running` is refused, and nothing was sent: without `--user` it asks the system service manager to start a unit of its own, and a request like that puts a password dialog on the owner's desktop and waits there for an answer nobody gives. Write `systemd-run --user --scope -- <command>` instead.
```

Three things in that answer are wrong at once:
the program is named `systemd-run` where the call named `systemctl`,
the call's first word (`--user`) has disappeared,
and the refusal is about a call nobody made.

The record the guard keeps of refused calls shows the same reading,
and it is what makes the arithmetic below provable:

```json
{"at":"2026-11-30T12:17:03.946Z","program":"systemd-run","words":["--scope","--slice=agent-work.slice","--property=MemoryMax=2G","--property=RuntimeMaxSec=60","--expand-environment=no","--","true"]}
```

The call it was given was
`systemd-run --user --scope --slice=agent-work.slice --property=MemoryMax=2G --property=RuntimeMaxSec=60 --expand-environment=no -- true`.
The record holds neither `systemd-run` as the program nor `--user` as a word:
the program was taken from the call's first word,
and the words from the second onwards.

## Root cause

Two programs have to agree about a call's words,
and a run halves their agreement when the arming and the entry come from different releases.

The arming makes one link per program in a folder that is first on the run's `PATH`
(`package/pi-shared/subagent-driver/src/arming-the-stand-ins-of-a-run.ts`,
`makeOneLink`):
`systemctl`,
`systemd-run`,
`reboot`,
`poweroff`,
`halt` and `shutdown`,
each a symbolic link to one entry.
Every link's target is the entry path the arming resolves for the release that armed the run.

Inside the window
(the merge `e5082d47a9` of the branch
`fix/cargo-shadow-two-tests-that-fail-when-the-suite-runs-inside-a-round-pass-or-are-shown-to-catch-a-real-defect`,
which was reverted at 07:27:53 by `21b7a11d62`),
that target was a shell,
`passes-the-call-on-unchanged.sh`,
because a Node entry cannot keep a call's bytes or its descriptors
(`package/pi-shared/subagent-driver/src/the-call-a-stand-in-passes-on.ts`).
The shell asks the Node entry what the call comes to,
naming the link it was reached by as the entry's first argument:

```sh
answered=$('<entry>' "${0}" "${@}" </dev/null 2>/dev/null)
```

where `<entry>` stands for the entry's own path,
which the generated script writes quoted,
and the entry reads exactly that shape
(`package/pi-shared/subagent-driver/src/system-manager-guard-stand-in.ts`,
`answerTheCallItWasGiven`):
`argv[2]` is the link the call was made through,
and the call's own words are `argv.slice(WORDS_BEFORE_A_CALLS_OWN)`,
which is `argv.slice(3)`.

A run armed before that merge has links that point straight at the Node entry,
because that is the target the arming of its own release made.
When such a link is run,
the kernel hands the entry `node <entry> <the call's words...>`,
so the entry reads the call's first word as the link's name
and drops it before reading the rest.
A word that is not one of the six names is read as `systemd-run`
(`PROGRAM_WHEN_UNNAMED`),
which is why the refusal in section `Root cause` names the wrong program.

The two halves agree only while the entry's interface is the one the arming was written against,
and a checkout arms runs with links into its own working tree:
`git worktree add` copies nothing of that tree,
but the driver resolves the entry from the checkout it runs in,
so an edit of that entry changes the guard of every run it armed,
with no arming in between.

## Evidence

- 2026-11-30T07:15:33-05:00:
  `e5082d47a9` landed on `main`,
  and the entry file `package/pi-shared/subagent-driver/src/system-manager-guard-stand-in.ts` then read `argv[2]`
  and `argv.slice(3)`.
- 2026-11-30T07:27:53-05:00:
  `21b7a11d62` reverted it,
  and the entry reads `argv.slice(2)` again.
- The run's own link in `/home/user/temp/agent/pi-runs/<the run's folder>/stand-ins-for-the-system-manager/` points at
  that entry file and not at a shell,
  which is what the arming of the run's release made.
- 2026-11-30T07:16:53-05:00 and 07:17:03-05:00:
  two calls through that folder were refused with the wrong program and the wrong words,
  recorded in the run's `system-manager-refusals.jsonl` (quoted in section `Evidence`).
- 2026-11-30T07:10-05:00,
  five minutes before:
  the same folder let the same shape of call through and the run started scopes with it,
  so nothing about the run's `PATH` had changed.

## The workaround a run in that window can use

The round rebuilt the folder's links for itself,
without editing the driver:

1. Write the shell the merged driver writes,
   from its own exported function,
   into a folder of the run's own:

   ```sh
   node --input-type=module-typescript -e '
     const { passesTheCallOnScript } = await import("/home/user/Monochromatic/package/pi-shared/subagent-driver/src/the-call-a-stand-in-passes-on.ts")
     const text = passesTheCallOnScript({ entry: "/home/user/Monochromatic/package/pi-shared/subagent-driver/src/system-manager-guard-stand-in.ts" })
     const { writeFileSync } = await import("node:fs")
     writeFileSync("<the folder>/passes-the-call-on-unchanged.sh", text, { mode: 0o700 })
   '
   ```

2. Link the six names to it,
   and put that folder in front of the run's `PATH` for every command:
   `systemctl`,
   `systemd-run`,
   `reboot`,
   `poweroff`,
   `halt` and `shutdown`.

Every call still goes through the guard's own decision,
so the protection the guard gives is unchanged:
only the shape it is asked in is the one the entry now expects.
Measured after it:
`systemctl --user is-system-running` answered `degraded`,
and `cargo-shadow` found a delegated control group again where it had reported none before.

The limits of the workaround:
it is the run's own folder,
it is built from the checkout's source as it stands,
and it must be rebuilt if that source's interface changes again.
It also stops working the moment the entry goes back to the shape without a shell,
which is what happened here:
after the revert,
the shell's extra argument became the call's first word,
and every call through that folder was refused with status 77 and an empty answer.
A run that builds such a folder watches for the interface's shape,
never only for its own success.

## What the guard as it stands still does to a call's bytes and its pipes

Measured 2026-11-30 on the tree of `origin/main` `e5d586ad71`,
in this round's worktree,
with the run's own guard on `PATH` and then with a folder of links to the real tools in front of it:

- with the guard,
  `mise run //package/cargo-shadow/cli:test` reported `1209 tests run: 1207 passed, 2 failed`.
  One was `bounded_run::bounded_run_tests::large_input_and_output_do_not_deadlock`,
  whose child read 65536 bytes of the 1000000 it was written,
  which is one pipe buffer.
  The other was `quiescence_failure_tests::arguments_that_systemd_run_reads_as_a_grammar_reach_the_program_unchanged`,
  whose two bytes `\xff\xfe` arrived as `\xef\xbf\xbd\xef\xbf\xbd`,
  which is `U+FFFD` twice.
- with the real tools,
  the same run reported `1209 tests run: 1209 passed`,
  and the same two tests passed on their own in 0.075 s and 0.076 s.

So both failures belong to the guard's Node entry and to nothing else in either test's subject,
which is what the reverted branch above was written for:
a Node process cannot keep a call's bytes,
and reaching one `node:process` stream puts every inherited pipe into non-blocking mode.
The guard as it stands is therefore why the suite has two red tests on a host where the run's guard answers
`systemd-run`,
and nothing else was changed to make them pass than the program the answer is handed to.

## What a fix would be

A run's guard is armed once and then read by every program of the run,
so the arming and the entry it links to have to be the same release for the run's whole life.
Three shapes,
none of them built here and none measured:

- the entry keeps reading the older shape as well
  (an `argv[2]` that is a path under the guard's own folder is a link,
  and anything else is a call's first word),
  which makes both arming shapes work and needs one control per shape;
- the arming copies the entry and its shell into the run's folder rather than linking into a checkout,
  so nothing outside the run can change them while it lives;
- the driver refuses to start a run whose arming would link to a checkout's source,
  which is the only one that costs a feature.

The first is the narrowest:
it leaves the words of a call untouched,
and it is what a test can hold in both directions.
