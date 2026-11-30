# A merge changed the system-manager guard of the twenty-four rounds already running, and they refused 1,918 calls in thirteen minutes

A run of this driver is armed with links named `systemctl`,
`systemd-run`,
`reboot`,
`poweroff`,
`halt` and `shutdown`,
first on its `PATH`.
Until this change each link pointed at
`package/pi-shared/subagent-driver/src/system-manager-guard-stand-in.ts` in the main checkout,
so the guard of every running round was whatever that file held at the moment of a call,
and a merge that changed it changed the guard of rounds already at work.
This is our own defect,
not an upstream one:
the program did exactly what the code that replaced it under the running rounds said it should.

## Symptom

A call a round makes every few minutes was refused,
with the guard's own sentence,
which ends
`This refusal comes from this run's own guard, not from the service manager, so it answers the same way every time: write the call the other way rather than trying it again.`
and,
because the entry read the call as a `systemd-run` that named no `--user`,
tells the round to write `systemd-run --user --scope -- <command>` instead.

The refusal names a program the round never ran,
and the words it names are the call with its first word missing.
One line of `<run folder>/system-manager-refusals.jsonl`,
copied from
`/home/user/temp/agent/pi-runs/git-policy-cli-alpha-58-read-a-copy-that-ended-always-leaves-its-record-and-a-person-can-have-it-made-without-losing-work-1/system-manager-refusals.jsonl`:

```json
{"at":"2026-11-30T12:21:31.664Z","program":"systemd-run","words":["show","app.slice","--property=ControlGroup","--property=Job"]}
```

The call that line answers is `systemctl --user show app.slice --property=ControlGroup --property=Job`,
which the guard of `main` read as a call to the run's own manager and let through.

What the logs hold,
read on 2026-11-30 at about 13:00-05:00 from `/home/user/temp/agent/pi-runs`,
with the commands and the answers they gave:

```sh
cd /home/user/temp/agent/pi-runs
# every entry in every log
rg --no-filename -N '.' */system-manager-refusals.jsonl | wc --lines
# 1919
# this round's own run folder, which is the one entry that is not the incident's
rg --no-filename -N '.' pi-shared-subagent-driver-a-runs-stand-ins-are-fixed-when-it-is-armed-so-a-merge-never-changes-a-running-rounds-guard-1/system-manager-refusals.jsonl
# {"at":"2026-11-30T12:59:28.213Z","program":"systemd-run","words":["systemctl","--user","is-active","x"]}
# the run folders holding a log, and the same count without this round's folder
rg --files-with-matches -N . */system-manager-refusals.jsonl | wc --lines
# 25
rg --files-with-matches -N . */system-manager-refusals.jsonl | grep --invert-match "a-runs-stand-ins-are-fixed-when-it-is-armed" | wc --lines
# 24
# the first and the last time such a log carries, this round's entry left out
rg --no-filename -N --only-matching '"at":"[^"]*"' */system-manager-refusals.jsonl | grep --invert-match '12:59:28' | sort | head -1
# "at":"2026-11-30T12:15:35.024Z"
rg --no-filename -N --only-matching '"at":"[^"]*"' */system-manager-refusals.jsonl | grep --invert-match '12:59:28' | sort | tail -1
# "at":"2026-11-30T12:28:10.560Z"
# the program each entry of those logs names
rg --no-filename -N --only-matching '"program":"[^"]*"' $(rg --files-with-matches -N . */system-manager-refusals.jsonl | grep --invert-match 'a-runs-stand-ins-are-fixed-when-it-is-armed') | sort | uniq -c
#    1918 "program":"systemd-run"
# the call above with its first word gone, and the largest log
rg --no-filename -N '"words":\["show","app.slice","--property=ControlGroup","--property=Job"\]' */system-manager-refusals.jsonl | wc --lines
# 1717
for f in */system-manager-refusals.jsonl; do printf '%s %s\n' "$(wc --lines < "$f")" "$f"; done | sort -rn | head -1
# 1342 git-policy-cli-alpha-58-read-a-copy-that-ended-always-leaves-its-record-and-a-person-can-have-it-made-without-losing-work-1/system-manager-refusals.jsonl
```

So the incident is 1,918 entries in 24 run folders,
from `2026-11-30T12:15:35.024Z` to `2026-11-30T12:28:10.560Z`,
which is 07:15:35.024 to 07:28:10.560 at -05:00,
every one naming `systemd-run`,
and 1,717 of them the call above with its first word gone.
The largest log holds 1,342 entries of the 1,918,
because that round retried the call:
an entry is one attempt,
not one call.

One round reported in its own final message that it had then run its commands without a scope,
which is the other cost:
a round that cannot start a scope of its own still has work to do.

## Root cause

The links a run is armed with are made by `armingOfTheStandIns`,
which read the entry beside the driver and pointed every link at it:

```ts
// package/pi-shared/subagent-driver/src/arming-the-stand-ins-of-a-run.ts:286, at 21b7a11d62
  const entry = await siblingCommandEntry({
```

```ts
// package/pi-shared/subagent-driver/src/arming-the-stand-ins-of-a-run.ts:317, at 21b7a11d62
    await symlink(
```

`src/system-manager-guard-stand-in.ts` was that entry,
an absolute path inside the main checkout,
and a link to it is a link to the file the checkout holds at the moment of a call,
not at the moment the run was armed.

The merge `e5082d47a9` of 2026-11-30T07:15:33-05:00 changed that file in two ways that only made sense together:

1. the entry stopped becoming the tool and started writing an answer for a shell:
   it read the link from its third word and the call's words after the first three,
   which were the shell's own command line,
   the interpreter,
   the entry and the link:

   ```ts
   // package/pi-shared/subagent-driver/src/system-manager-guard-stand-in.ts:132 and :136, at e5082d47a9
     const invokedAs = argv[2] ?? '';
     const words = argv.slice(WORDS_BEFORE_A_CALLS_OWN,);
   ```

   ```ts
   // package/pi-shared/subagent-driver/src/system-manager-guard-stand-in.ts:56, at e5082d47a9
   const WORDS_BEFORE_A_CALLS_OWN = 3;
   ```

2. each link was made to point at a shell instead,
   which started the entry as its child and with those three words in front.

A round armed before the merge held the old links and started the new file as the tool itself.
Its `argv` was the interpreter,
the link,
and the caller's words:
no shell's place,
so `argv[2]` was the caller's first word and the words it decided about were the caller's own minus that first one.
`systemctl --user show app.slice …` arrived as a call to `systemd-run` with the words `show app.slice …`,
because the name the entry reads is the last segment of a word that was not a link at all,
and a name no link of the guard carries falls back to `systemd-run`:

```ts
// package/pi-shared/subagent-driver/src/the-call-a-stand-in-runs.ts:47 and :143
const PROGRAM_WHEN_UNNAMED: SystemManagerProgram = 'systemd-run';
  return named ?? PROGRAM_WHEN_UNNAMED;
```

That is the program the logs name,
and the words they carry are the call's own with its first word gone.

Both halves were checked by running the entry the way an old link starts it,
against stand-in tools a test writes,
in `package/pi-shared/subagent-driver/src/the-old-stand-in-entry-answers-as-main-does.unit.test.ts`:
the incident's call is refused,
and every other call of the list is answered as `main` answers it today.

## Verification

- The readings above are `rg` against the 24 logs the incident left,
  and the one log this round's own run folder holds of a probe it started by hand.
  The commands and their answers are in the scratch file named in "Symptom".
- `package/pi-shared/subagent-driver/src/the-old-stand-in-entry-answers-as-main-does.unit.test.ts`
  starts the entry the way an old link starts it,
  through a link of that name,
  and pins eight answers:
  five that a run's guard lets through,
  the incident's call among them,
  each beside the words the real tool is handed,
  and three refusals,
  each with the status `77` and its own sentence.
  It also asserts the pipe failure the entry has (`O_NONBLOCK` on the caller's descriptors),
  which is why a shell stands in front of the tool now
  (`doc/troubleshooting/node-cannot-pass-on-a-calls-bytes-or-descriptors.md`).
- `package/pi-shared/subagent-driver/src/arming-the-stand-ins-of-a-run-from-the-copy-in-its-folder.unit.test.ts`
  arms a run,
  changes the folder its guard was copied from,
  deletes that folder,
  and asserts that an allowed call and a refused call answer exactly as they did before.
- A merge can no longer do this:
  the links a new run gets point at a shell inside the run's own folder,
  which asks a copy of the guard inside the same folder,
  and nothing a call reads after arming is outside it.

## Verified workarounds

The one this repository does:
arm each run with a copy of the guard,
and record the commit it was copied from.

- `armingOfTheStandIns` copies the entry's files into
  `<run folder>/stand-ins-for-the-system-manager/the-guards-source/`,
  writes the `package.json` that makes them ES modules,
  carries the one package they import,
  and writes `armed-from.json` beside them,
  holding the commit,
  the digest of every file,
  and the folder they were copied from
  (`package/pi-shared/subagent-driver/src/copying-a-runs-own-guard.ts`).
- The links point at `passes-the-call-on-unchanged.sh` in the guard's folder,
  which names the copy's entry and nothing of the checkout
  (`package/pi-shared/subagent-driver/src/the-call-a-stand-in-passes-on.ts`).
- Tradeoffs:
  arming reads and writes about 71 kB rather than resolving one path
  (`package/pi-shared/subagent-driver/README.md`,
  "What it costs"),
  a run folder now holds the guard's own source,
  and the guard a run executes is what `main` held when the run started,
  so a fix merged afterwards reaches the next run and never the running one,
  which is the property this incident demands.

A second shape that would work,
and which this repository did not take:
link every run to an immutable copy per commit,
made once under a cache folder keyed by the commit.
It costs a cache to invalidate and a folder to clean
and buys nothing over a copy of about 71 kB.

## What does not work

- Making the links relative to a fixed folder in the checkout,
  or adding the entry's own directory to the `PATH`:
  both still read whatever that folder holds at the moment of a call.
- Changing `system-manager-guard-stand-in.ts` again,
  even back to a shape that reads `argv` the way the old one did:
  the merge that changed it is reverted,
  and the next change to it would break the rounds still holding links to it.
  The file is kept exactly as `main` has it,
  and only a check that no run folder holds a link to it may delete it.
- Relying on the driver's own restart to arm a running round:
  nothing restarts a run,
  and twenty-four of them were at work when the merge landed.

## Upstream filing decision

Nothing is filed,
and nothing needs to be:
this is our own defect.
The guard is this repository's program,
and the behaviour that broke the running rounds,
an entry that reads its program and its words out of fixed positions in its own command line,
is correct for the caller the new design gives it and wrong only for a caller the old design made.
Nothing about Node's `process.argv` or `process.execve` is at fault,
and both are described by the documentation their types carry
(`@types/node`,
`process.argv: string[]` and `process.execve?(file, args, env)`).
So the fix belongs here,
and it is in the copy a run is armed with.
