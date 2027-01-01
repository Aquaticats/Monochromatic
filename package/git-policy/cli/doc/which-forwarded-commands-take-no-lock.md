# Which forwarded commands take no lock

What this page holds:
the list of Git subcommands whose answer takes no lock of the repository a command runs in,
the evidence behind each word,
and the state the skip gives up.
It sits beside the rule in `SPEC.md`,
section "Where it runs,
and what it costs",
and beside the one function that decides it,
`wrapper_invocation.rs`,
`locks_an_answer_may_take`.

Unapproved and non-final:
the owner declares completion.

## The one question a start asks

`entry.rs`,
`run_an_invocation`,
meets the locks a killed command left before the invocation reaches Git
(`meet_the_locks_of_the_working_directory`).
That pass costs what the repository holds:
a walk of its Git directories to `MOST_ENTRIES` entries (`abandoned_locks.rs`),
and one reading of its record folder (`lock_holder_record_reads.rs`,
`every_holder`).
In this repository's main checkout the record folder held 1,756,015 records on 2026-12-05T01:08-05:00,
the walk listed `.git/rr-cache` and every directory below `.git/worktrees`,
and the whole pass cost about 1.2 s of every Git command (issue 6923).
The walk now reads only the Git directory's top level,
its `refs`,
`reftable`,
`info`,
`sequencer`,
`rebase-merge` and `rebase-apply` folders,
where Git writes the locks a person's command can meet;
it never descends the wrapper's own record folders,
its hidden drawn copies,
`lfs`,
the logs,
the object store or the common Git directory's `worktrees` folder (issue 7028).
A command in the main checkout reads no linked worktree's registration,
and a command in a linked worktree reads its own administrative directory and no sibling's.

`wrapper_invocation::locks_an_answer_may_take` is the one question that decides which pass runs.
It answers `None`,
`OptionalIndexOnly` or `Required`.
`None` skips both passes for two kinds of invocation:

- the namespace's own help question,
  `git monochromatic-git-policy-cli --help` in either spelling of its word and its flag,
  whose whole answer is a constant
  (`asks_for_the_namespace_help`,
  unchanged,
  called from inside this answer);
- an invocation whose whole answer is one of Git's own global queries,
  or the answer of a read-only subcommand that takes no lock of the repository,
  or `status` or `diff` with optional locks disabled.

`OptionalIndexOnly` is ordinary `status` or `diff` with optional locks enabled:
it writes the process's own record and judges only its worktree's `index.lock` when it stands,
through the same proof and bounded record window as the full pass,
without walking references,
worktrees or the record folder and without sweeping records,
because it has not seen every standing lock of the Git directories.
`Required` keeps the full pass over the command's own Git directories,
so an abandoned lock is still found by the command it would stop,
and reads only folders where a lock can stand:
the Git directory's top level,
`refs`,
`reftable`,
`info`,
`sequencer`,
`rebase-merge` and `rebase-apply`.
It reads no other linked worktree's registration:
a lock there is found by a command in that worktree.

## Ordinary status and diff ask only for the optional index lock

In Git 2.56.1,
`cmd_status` refreshes its in-memory index and asks for `index.lock` only when `use_optional_locks()` is true
(`builtin/commit.c`),
and it calls `repo_update_index_if_able` only when it acquired a descriptor.
So when `index.lock` cannot be taken,
Git goes on without refreshing the index on disk and still reports the working tree.
Git's `builtin/diff.c` likewise refreshes the index through `refresh_index_quietly` only as an optional write,
and a plain `git diff` on a stat-dirty index opened `.git/index.lock` while one with an `index.lock` standing exited 0 and left the lock.
The wrapper therefore does not need the full walk before an ordinary `status` or `diff`:
it remembers the repository,
writes its own record in the holder folder
(so a command killed while holding its optional index lock leaves a lock a later lock-taking command can prove gone),
checks `<git-dir>/index.lock`,
and runs only the one-lock proof when that lock stands.
With no index lock standing it reads no record window and lists no directory.
It sweeps no record,
because it has not seen every standing lock of the Git directories,
and a record that can explain another standing lock stays until a full pass.
A lock of another name waits for the command that must take it,
whose full pass still finds and clears it.

## Git's own global queries

Git answers these inside `handle_options` in its own `git.c`,
before it reads a repository,
and every one of them returns from there:
`--exec-path`,
`--html-path`,
`--man-path`,
`--info-path` (the four `exit(0)` branches of the option loop in Git 2.56.0's `git.c`),
and `--list-cmds=` (`git.c`,
`list_cmds`).
`--version`,
`-v`,
`--help` and `-h` are rewritten into the `version` and `help` subcommands
(`git.c`,
the four-string comparison after `handle_options`),
and `cmd_version` (`version.c`) prints a compiled-in string.
`GlobalOutcome::Query` in `global_arguments.rs` is exactly that set,
so the answer reads that outcome and names no spelling of its own.

What each of them gives up:
a command that prints a path or a version never opens a repository,
so there is no lock for it to meet and none for it to leave.

## The read-only subcommands

Each word below,
with what it does and the two things that make the skip safe.
The first is Git 2.56.0's own file for the word
(`repos/git/git@v2.56.0`,
read for this round):
it holds no occurrence of `lock`,
no `refresh_index`,
`read_cache`,
`write_index` or `repo_hold_locked_index`,
and no reference transaction.
The second is a probe on a disposable fixture
whose index was stat-dirty,
run under `strace --follow-forks` with `--decode-fds=path`:
the probe saw no `openat` create a path ending in `.lock` in the whole process tree,
while the same probe saw `git status --short`,
`git diff` and `git add` create `.git/index.lock`
and `git commit` create `.git/index.lock`,
`.git/HEAD.lock`,
`.git/refs/heads/main.lock`,
`.git/packed-refs.lock` and `.git/MERGE_RR.lock`.

- `blame`:
  reads one file's history and lines and writes no file of the repository (`builtin/blame.c`).
- `cat-file`:
  reads one object or one object's type (`builtin/cat-file.c`).
- `for-each-ref`:
  lists references and writes none (`builtin/for-each-ref.c`).
- `grep`:
  searches tracked files or objects and takes no lock of the repository (`builtin/grep.c`).
- `log`:
  walks commits and writes no file of the repository (`builtin/log.c`).
- `ls-tree`:
  prints one tree's entries (`builtin/ls-tree.c`).
- `merge-base`:
  finds the common ancestor of commits (`builtin/merge-base.c`).
- `rev-list`:
  walks commits and prints them (`builtin/rev-list.c`).
- `rev-parse`:
  reads a name and prints what it names (`builtin/rev-parse.c`;
  its one `repo_read_index` is `--shared-index-path`,
  which reads the index and writes nothing).
- `show`:
  prints one object (`builtin/log.c`).
- `version`:
  prints the version and reads no repository at all (`version.c`).

### What a source file without the word `lock` does and does not prove

It does not prove the command takes no lock,
and this page does not claim it does:
The reference here to `builtin/status.c` was incorrect.
Git 2.56.1 implements `cmd_status` in `builtin/commit.c`.
The index refresh and the optional lock request are separate steps.
The probe showed `git status --short` taking the index lock.
So the evidence for each word is the probe,
at a state where a lock-taking command does take one,
and the source reading only says that the word's own file asks for no lock and refreshes no index.

Two limits of that evidence,
stated so nobody reads more into it:

- the probe ran one ordinary argument shape of each word (`log --oneline -1`,
  `show --stat HEAD`,
  `rev-parse HEAD` and so on) on one fixture,
  not every option of every word;
- the source reading covers each word's own file,
  not every library function that file calls.

So a word whose option or repository state takes a lock outside those shapes would be a defect of this list,
and the remedy is a probe of that shape and,
if it locks,
that word's removal from the list.
Keep the command traces alongside the source checks.
The conditional lock request in `cmd_status` requires a separate check of the global options and environment.

## Explicit read-only status at 2026-12-12T18:13:22+00:00

Codex checked Git 2.56.1 and the wrapper at `4730b9e06f`.
These checks are unapproved.
In the Git source at tag `v2.56.1`,
`git.c` lines 302 to 303 set `GIT_OPTIONAL_LOCKS` to zero for the global option `--no-optional-locks`.
In `builtin/commit.c` lines 1629 to 1658,
`cmd_status` refreshes its in-memory index and asks for the index lock only when `use_optional_locks()` is true.
It calls `repo_update_index_if_able` only when it acquired a descriptor.

Codex touched a tracked file without changing its contents before each trace.
On the same checkout,
`strace` showed native `git status --short` creating an index lock
and `git --no-optional-locks status --short` creating none.
The released wrapper `0.6.1-alpha.81` opened 512 planted holder records in each case.
Changing directory with `-C --no-optional-locks -C ..` before `status --short` still created an index lock.
The first directory in that command was a real directory with that name.

At `f2acc8545c` the binary control for the explicit option counted one listing and 515 record opens.
Its count includes the command's own records.
The matching control at `4730b9e06f` required and got zero listings,
record opens and lock creations.
The controls for a command that does take a lock and for the bounded window passed too.
A separate trace with 4,000 planted records and 256 rerere entries on `0.6.1-alpha.81` saw no listing
of either directory for `--version`,
`rev-parse HEAD` or `rev-list --count HEAD..HEAD`.
These are counts of calls and files,
not a timing comparison.

The check at `4730b9e06f` required `status` and a global flag in the parsed option names.
A directory argument,
configuration value or path after `--` with that spelling kept the pass.
At that revision the environment variable alone also kept the pass.
The command `git --no-optional-locks add` still needs its mandatory lock.

### Published check at 2026-12-12T18:30:21+00:00

Codex repeated the trace with the published x86-64 `0.6.1-alpha.82` executable.
With 4,000 planted records and 256 rerere entries,
`git --no-optional-locks status --short` opened zero of those records,
down from 512 on `0.6.1-alpha.81`.
Ordinary `status` and `add` each opened 512 on the new release.
So did `git -C --no-optional-locks -C .. status` with a directory named for the option.
The version and revision commands opened none.
No case opened a planted rerere entry.
These observations concern the test fixture and measure file access only.

## Background status with an environment setting at 2026-12-14T00:25:38+00:00

Codex checked the change against `8351f39fe2`.
These checks are unapproved.

Editors and prompts can set `GIT_OPTIONAL_LOCKS=0` on a single child.
Git checks the same setting for its global option.
The wrapper now uses its existing Git boolean reader for the exact environment name.
It skips the pass for `status` with one recognized false value.
If the value is missing,
repeated or unrecognized,
only an explicit global option can exempt `status`.
The command and its environment still reach Git.

The binary controls vary the environment of the child alone.
With a tracked file needing a refresh and a planted holder record,
the zero setting produced no holder directory listing,
record open or index lock creation.
The one setting exercised the pass and took the lock.
The argument controls also keep `add`,
`commit` and `update-index --refresh` on the path that checks locks.
The next command that needs the pass can still repair an abandoned lock.

For a polling example and the tradeoff for an interactive shell,
see [Checking status in the background](../README.md#checking-status-in-the-background).

## What the pass costs, from a trace

The division measured on 2026-12-15 for the bounded-window pass,
before the optional-index-lock change,
is in [what the abandoned-lock pass spends its time on][pass-division]:
7.5 percent of the pass's syscall time in the walk and 92.3 percent in the record window read.

The issue's trace of one wrapped `git --version` in this repository's main checkout shows two long silences,
and each is a named piece of work:

- 465 ms after the last listing of the record folder:
  `names.sort()` in `every_holder`
  (`lock_holder_record_reads.rs`),
  which sorts every record name before it opens the first 512.
  It makes no syscall,
  so a trace shows nothing where it runs.
  Measured for this page on a fixture of 100,000 records:
  the folder's last `getdents64` is followed by the first record's `openat` 7.2 ms later and no call in between.
  Note 2026-12-06:
  the reading lists a bounded window of the folder now,
  so it sorts a window's names and not every name in the folder
  (`MOST_ENTRIES_READ`,
  `doc/the-record-folder-one-pass-lists-a-bounded-window-and-later-passes-walk-the-rest-2026-12-06.md`),
  and the 465 ms above is what the whole folder's sort cost then.
- 168 ms after a `statx`:
  the read of one record file's bytes.
  `read_plain_file` opens the record,
  `statx`s its open descriptor with `AT_EMPTY_PATH`,
  and reads it,
  so the silence after that `statx` is that read.
  In a fixture whose records are cached it is 0.5 ms;
  on that checkout the records are 1,756,015 small files on a loaded pool.

## What the walk's bound does to the sweep

`MOST_ENTRIES` (`abandoned_locks.rs`) counts entries across the whole pass,
not per folder:
`walked` keeps one counter for every root and every directory,
and once it passes 8,192 every remaining folder is opened,
read for one entry and left,
and the walk reports itself incomplete.

Until 2026-12-06 that answer decided the sweep,
and the record folder of this checkout therefore never shrank:
the folder held more names than the bound,
the walk was never complete there,
`clear_abandoned_locks` swept the records only `if searched.complete`,
and the incomplete walk kept the folder that made it incomplete.
That is how the folder the issue measured grew to 1,756,015 records.
The sweep asks the records and the locks that still stand now,
on every pass,
whatever the walk saw (`abandoned_locks.rs`,
`clear_abandoned_locks`).

What the removed condition bought was one state:
a lock the pass never saw,
whose PID file names a dead number,
may lose the record that could explain it.
The pass does not see a lock where the walk stopped at its depth or entry bound,
where it could not read a folder,
and where one entry's own type could not be read,
and the sweep cannot tell such a lock from litter.
Such a lock keeps the bounded wait and the report it always had,
which is what `SPEC.md` says happens for a lock no record explains
(the section of `SPEC.md` that holds what cannot be proven).
The bound therefore still buys a start's cost,
and it no longer buys the cleanup's absence in exactly the repositories that need the cleanup most.

This page does not change that bound.
It records what the bound does,
because it is one of the issue's open questions and because a change to it needs its own measurement.

## The commands that are not in the list

These look read-only and are not skipped,
because a form of theirs writes,
or because Git's library takes the lock for them:

- Ordinary `status` and `diff` take only the optional `index.lock` and are handled by the optional-index pass above,
  not by the no-lock list.
  Their global `--no-optional-locks` option and the `GIT_OPTIONAL_LOCKS` setting have their own checks.
  `diff` takes the index lock through `refresh_index_quietly` in `builtin/diff.c`.
- `symbolic-ref`:
  `git symbolic-ref HEAD` reads and `git symbolic-ref HEAD refs/heads/x` writes.
- `describe`:
  `git describe --dirty` takes the index lock (`builtin/describe.c`,
  `repo_hold_locked_index`).
- `add`,
  `rm`,
  `mv`,
  `reset`,
  `checkout`,
  `switch`,
  `merge`,
  `rebase`,
  `cherry-pick`,
  `revert`,
  `stash`,
  `update-index`,
  `read-tree`,
  `apply --index`,
  `fetch`,
  `pull`,
  `push`,
  `branch`,
  `tag`,
  `config`,
  `commit`,
  `notes`,
  `worktree` and `gc`:
  each writes the index,
  a reference,
  `HEAD`,
  `packed-refs`,
  the shallow file or the reftable list,
  which is exactly what the pass exists for.
- `ls-files`:
  Git 2.56.0's `builtin/ls-files.c` names no lock and the probe saw none,
  and it stays out of the list anyway:
  a word that is right at one state and wrong at another costs a person a minute of waiting.

## What the skip gives up

A command in the no-lock list no longer clears a lock a killed command left,
and it no longer writes its own record in the repository's record folder.
The Git child a skipped `--version` or `--help` still starts is noted in no record either,
since the repository is remembered only by the pass that was skipped;
it is a version or help child,
it takes no lock of the repository,
and nothing needs its record.
Nothing is lost but the repair's moment:
the next command that takes a lock runs the pass and clears it,
and a command that writes no lock needed no record to explain one.
Ordinary `status` is not in the list:
it writes its own record and clears its own abandoned `index.lock`,
and another abandoned lock waits for the command that must take it.
The record folder is not swept by a skipped command either,
and a repository whose every command is on the no-lock list keeps its records
until one that takes a lock runs.
The record folder still costs every command that takes a lock,
and an ordinary status pays it only when its own index lock stands;
what it costs there is a bounded window of the folder's entries rather than the whole folder
(`MOST_ENTRIES_READ`,
`doc/the-record-folder-one-pass-lists-a-bounded-window-and-later-passes-walk-the-rest-2026-12-06.md`),
which is why issue 6923 stays open after this change.

## What was measured

On the round's disposable fixture
(20,000 records in `.git/cli-git-lock-holders`,
256 entries under `.git/rr-cache`,
which is more than the 512 records a pass reads and more than one `getdents64` returns at once),
counted by the control `binary_a_start_that_takes_no_lock_reads_no_record_tests.rs`
and run on a rented machine of 8 vCPUs.

Counted in calls,
one wrapped `git --version` before this page's change:

```text
listings of the record folder: 56
listings under the rerere cache: 514
opens of a record: 516
opens inside the Git directory of the whole tree: 780
```

After it,
the same control passes for `--version`,
`rev-parse`,
`rev-list`,
`cat-file`,
`log`,
`show`,
`ls-tree`,
`for-each-ref`,
`merge-base` and `version`,
and it asserts equality with zero for each of those three figures,
so every one of them lists the record folder no time,
lists nothing under `.git/rr-cache`,
and opens no record.

The time,
in the same fixture,
is a ratio of the wrapper's median to real Git's median over 7 pairs taken in turn,
with the range the pairs moved in:

- before,
  `git --version` 13.75 (13.06 to 15.20),
  `git rev-parse HEAD` 12.51 (11.60 to 13.47),
  `git rev-list --count HEAD..HEAD` 11.68 (10.16 to 12.46),
  `git status --short --untracked-files=no` 10.91 (10.56 to 11.80);
- after,
  3.27 (1.75 to 4.06),
  3.87 (2.93 to 4.27),
  3.35 (2.81 to 3.53) and 10.15 (8.81 to 11.82).

The three commands whose answer takes no lock fall to what the wrapper's own start costs,
and `git status`,
which takes the index lock,
is the same in both arms:
the pass is the difference,
and it is still paid by the command that takes a lock.
The fixture holds 20,000 records where this repository's main checkout held 1,756,015,
so these ratios are a fraction of the issue's,
not a bound on them.

[pass-division]: what-the-abandoned-lock-pass-spends-its-time-on-2026-12-15T19-02-18-05-00.md
