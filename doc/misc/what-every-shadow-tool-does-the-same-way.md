# What every shadow tool does the same way

**Written by Claude**,
2026-12-27.
Status:
unapproved and non-final.
This document holds the text the READMEs of `cargo-shadow`,
`pnpm-shadow` and `search-shadow` shared,
so each README keeps what is particular to its tool and links here.
It is open to review by the owner,
and `podman-shadow` can link here when it is written.
Checked:
against each crate's source and the three READMEs before the text moved.
Not checked:
no new run was made for this text;
each measurement below is copied from the README that recorded it.

## The C library the Linux archive needs

The two GNU Linux archives of every shadow tool (`linux-x64` and `linux-arm64`)
are built on the Ubuntu 24.04 runners of its release job,
so they are linked against glibc 2.39 and start on a host with glibc 2.39 or newer
([`doc/decision/container-base-distro.md`](../decision/container-base-distro.md),
section "Shipped release binaries keep their glibc floor",
which records `ldd --version` in `docker.io/library/ubuntu:24.04` printing glibc 2.39).

On Alpine and other musl systems,
use the static `musl` archives for `linux-x64-musl` and `linux-arm64-musl`.
Older versions ship GNU archives only.
Each tool's README names the first release that carries both static archives
and the `chromapm update` command for a lock that selects an older version.
See [the published versions and checks](../decision/static-musl-release-archives-of-the-four-shadow-tools.md).

## The name a started program shows

A compiled program with no launcher record is started through a symbolic link whose own name is the tool's name,
in a folder made for that one start,
pointing at the open descriptor of the file that was checked.
A script,
a program this account may run but not read,
or a launcher is started by its own path,
with no start folder and no link.
The link still opens the checked file,
so the program that runs is the one that was checked.

The kernel names a process after the last segment of the path as written,
so the process is called by the tool's name there (`/proc/<pid>/comm`),
`pgrep`,
`pkill` and `killall` by that name find it,
and a process list shows its name.
`argv[0]` is the tool's own name,
or for a search tool the name it was called by,
never the path the search found the program at,
so the program's own messages name the program the way a person typed it (issue 6779).
A multi-call program still picks its applet,
because the last segment of that name is the one the person typed.

The link lives in a folder made for that one start,
under the first of `$XDG_RUNTIME_DIR`,
`$TMPDIR`,
`$HOME/.cache` and `/tmp` that this account may write in
(`<folder>/monochromatic-shadow-start-names-<account number>/start-<process number>-<n>/<tool>`).
A machine that gives the start no folder this account may write in falls back to the descriptor path itself,
`/proc/self/fd/<n>`,
which runs the same file and shows the descriptor's number as the name;
the process is then found by its command line
(`pgrep --full --exact "<tool> <the arguments>"`).
Only a folder this account owns is used:
a folder that another account owns,
with mode `0700` or any other,
is passed over as the next candidate is tried,
because that folder's owner could replace the start folder and the link inside it.

A start that runs the tool as a child removes its folder when the real tool has finished;
a start that replaces the shadow's own process cannot,
and the next start removes a folder older than a minute.
A name in that folder that is a symbolic link is left alone,
and nothing in the folder it leads to is removed:
the sweep removes only a real folder this account owns and names like a start folder.
It reads a name's own record before it opens anything,
and it never opens a name whose own record is not a folder,
so a named pipe there is left alone rather than waited on.
A name that is a folder when its record is read and is swapped for a pipe before the open is still waited on:
only a process of this same account can make that swap,
and the doc of `open_start_folder`,
in `src/shadow_identity/start_name_directory.rs` of each crate,
says why the open does not refuse it.

### What the name gives up

The link is a name in a folder this account owns,
so a process running as the same account could replace it in the instant between its creation and the start.
That instant was measured at 191 to 299 microseconds for a start that replaces the shadow's own process and
324 to 491 microseconds for one that starts the tool as a child,
ten rounds for each under a tracer,
which stops the traced process at every call and so makes each reading longer than it is
(`package/search-shadow/cli/doc/start-names/start-folder-life-arms.txt`).
The release before it started the tool through `/proc/self/fd/<n>` itself,
which no name can change.
Where the first candidate folder belongs to another account,
the start falls back to that descriptor path and the older name.
Against another account the route gives up nothing:
a folder that is not this account's own is never used.
The lanes,
the kernels and the cost are measured in `package/search-shadow/cli/doc/start-names/`
and explained in `doc/troubleshooting/a-process-is-named-after-the-last-segment-of-the-path-its-start-was-given.md`;
the code is `src/shadow_identity/start_name_directory.rs`,
one of the nine files each crate carries byte for byte with the other two shadows.

## A candidate whose identity cannot be read

The identity check answers with a shadow's identity,
or with nothing,
and "nothing" covers two different files:
one that carries no identity text,
and one the check could not open.
The second is no verdict on the file at all (issue 6767).
`shadow_behind` opens the candidate to read the section that carries the identity
(each crate's `src/shadow_identity/launcher_chain.rs`),
a file of mode `0100` can be run and cannot be read,
so that open fails and the check answers what it answers for a real tool.
Its own TSDoc names that answer "cannot tell",
and says the arrival marker is the backstop for what this check cannot see.

The lookup skips a candidate only when the check names a shadow,
so a candidate that came back "cannot tell" is not skipped:
being the first of that name on `PATH`,
it is chosen as the real tool and started
(`src/real_binary.rs`).
The start reaches the same answer for the same reason:
the file is opened `O_PATH`,
a read of an `O_PATH` descriptor fails,
and a program that cannot be read is started by the path it was found under
(`src/shadow_identity/vetted_program.rs`).
That program is the tool again,
and it inherits the start marker the instance above it wrote,
so it stops itself before doing anything:
one line on standard error,
exit status `2`,
and the real tool behind it never runs.
The stop is the backstop,
never a verdict the lookup reached.

The line the copy prints names the cause.
Since the round of 2026-12-01 the stopped copy asks whether the account that ran it can open its own file,
with the very call the lookup makes on a candidate,
and when it cannot the line gains one sentence
(`unreadable_file_sentence` in each crate's `src/shadow_identity/arrival_stops.rs`):
the program's own file cannot be read by the account that ran it,
a search meeting a file it cannot read cannot see what that file is,
and that is one way to reach this stop,
with the repairs that fit this case in it:
make the file readable with `chmod u+r`,
remove it,
or put the real tool before it on `PATH`.
The sentence never says that a search chose this copy,
because a wrapper script that narrows `PATH` and starts the tool by name reaches the same stop
with no search having chosen anything (issue 6766),
and a copy whose file can be read prints exactly the line or parts it printed before.

A readable candidate that carries no identity is the other case and has no such line:
it is a real tool,
and it is started.

The decision behind the sentence is the coordinating session's,
with the owner's veto open
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
the section "A lookup candidate whose identity cannot be read"),
and the one way the owner may still choose instead is in `doc/handover/questions-for-the-owner.md`.

## Never starts a shadow

A shadow never starts a shadow of any version as its real tool,
whatever the path or the version of the candidate
(owner,
2026-11-07:
"We should never invoke ourselves recursively.
That's bad design.").

### Identity

Every shadow program (`cargo-shadow`,
`pnpm-shadow` and `search-shadow`) carries the same identity text in an ELF section of its own,
`.monochromatic_shadow_identity`:
`MONOCHROMATIC-SHADOW-IDENTITY/1 <crate> <version>`.
A release before its crate's first release with that section carries none,
so a copy of it on `PATH` is taken for the real tool and started.
The lookup skips a candidate that carries it,
or a launcher whose record leads to one,
without starting it,
and the start checks the open file again.
A candidate with a launcher record beside it (`<launcher>.launch`,
written by `chromapm`) is judged by the program the record names,
through further launchers (at most eight,
a longer chain counts as a shadow);
the adjacent record identifies the program the launcher starts.
The launcher itself is a copy of `chromapm`.
A candidate that cannot be read,
or a record that names a missing file,
is no verdict.

### The start

The chosen program is opened once and checked while open,
and a compiled program is started through that open file (`/proc/self/fd/<n>`)
by the route in [the name a started program shows](#the-name-a-started-program-shows),
so a path made to name a shadow after the check cannot reach the start.
A script,
an unreadable program or a launcher is started by its path.
The vetting of the chosen program (`vet` in each crate's `src/shadow_identity/vetted_program.rs`)
is the one check every shadow crate of this repository makes,
and its copies are held byte for byte equal (`tests/shadow_identity_copies.rs`).
The running image is no case of its own:
every program of each crate carries the shadow identity in its own file
(`src/shadow_identity/identity_text.rs`),
so a path a swap made name this program itself is refused as a shadow like any other.

### The marker and its stops

Every start of the real tool that the shim makes sets `MONOCHROMATIC_SHADOW_STARTED_BY`
through `mark_start` (`src/shadow_identity/arrival_marker.rs`),
as one line of words:

- the starter's mode,
  `exec` or `spawn`;
- the process number of the shadow that wrote it;
- its birth identity,
  the start time in clock ticks since boot read from `/proc/<pid>/stat`,
  which tells a reused process number apart;
- the identity text of the starting shadow,
  `monochromatic-<tool>-shadow <version>`;
- `hop=<how many shadow starts this chain of starts has made>`;
- and `tool=<the name of the tool this start looked up>`.

Since the release that added these two names,
a marker ends with two keyed fields,
` hop=<n> tool=<name>`,
and the marker grows by one named field at a time:
a later release may add one after these two,
and this release still reads both by name.

A shadow that finds the marker left for its own process (after `exec`) or for its direct parent (after a child start)
was started by a shadow,
and the marker says which tool that start looked up and how many shadow starts its chain has made.
It stops before doing anything,
with one line on standard error and exit status `2`,
in these states:

- the marker names the tool this shadow runs as,
  because looking that tool up again would reach this program once more;
- the chain has made eight shadow starts
  (`MAX_ARRIVAL_HOPS` in `src/shadow_identity/arrival_marker.rs`),
  which is what ends a chain that changes its name at every start;
- the marker names no tool,
  whose shape is from a release that did not say which name it looked up,
  and which cannot be told apart from a loop;
- the count of a marker handed on through a program in between has reached eight,
  which stops this start whoever the marker was written for
  (the reason `TooManyHopsThroughAnotherProcess`).

A marker that names another tool below that count means a script of the family handed this shadow another name,
as GNU's `/usr/bin/egrep` ends in `exec grep -E "$@"`,
and this shadow then runs the real tool of the name it runs as,
writing the next count of the same chain.

A marker left for another process is not an arrival:
a real tool's own children inherit the one this shadow wrote,
and they run.
The marker names the process the start began or that process's direct child,
and a hand-off that runs the next program as a child of its own is a third process the marker does not name:
the name it holds is not that shadow's to stop on,
and the count is.
The count that marker holds survives that hand-off,
and every start reads it whoever the marker was written for,
so a chain that has made as many starts as one chain may stops even where the name never repeats,
and reaches no ninth shadow.
The count a real tool's own children inherit bounds them the same way:
a chain of programs that keep handing the call on,
whether by an `exec` or by a child start,
reaches no ninth shadow,
because every start writes the next number into the marker the next start reads
(`mark_start` in each crate's `src/shadow_identity/arrival_marker.rs`,
which counts the marker it inherited and writes that count plus one).
A program between the shadows that clears the environment hands on no marker,
and the shadow it starts begins a count of its own,
so a chain that loses the marker that way is bounded again from that start.

A marker that names no tool is the one stop this release cannot classify.
The line names the shadow that started this one,
and the repair for the second source is to update that shadow:
a release that names the tool it looked up lets this chain run.
The current line says that sentence itself,
after its `PATH` advice.
The repair for the first source is the one the line's `PATH` advice gives.

The line has changed since the first releases that had a stop at the cap:
a stop at the cap now names the tool the marker was written for as well as the name this shadow runs as,
lists the programs of both names,
and says that a count of starts reached the cap,
that the count rides in `MONOCHROMATIC_SHADOW_STARTED_BY`,
and what a chain a person meant to run does about it
(`package/pnpm-shadow/cli/doc/the-stop-at-the-cap-names-the-tool-the-count-and-the-way-out.md`).

### The stop line

The line shows texts this program did not write itself,
and each of them is escaped so that no character of it can reorder the line,
hide itself in it or end it:
the stopped program's own path,
every program of that name the `PATH` it was given holds,
the tool's name between two backticks,
and the identity text the arriving marker carries.
The rule is `path_text` in each crate's `src/shadow_identity/arrival_stops.rs`,
which is `format!("{path:?}")`,
and a name or a marker's text is that rule without the quote characters a path is shown between.

- The stopped program's own path,
  and every program of that name the `PATH` it was given holds,
  are quoted,
  with the quote and the escape's own backslash escaped,
  a newline,
  a carriage return and a tab named,
  every other character the standard library calls unprintable written as `\u{..}`,
  and a byte that is no text as `\xNN`.
  Two paths that differ by one such byte therefore read apart,
  which is what lets a person find the file the line names.
- The tool's name is shown between two backticks,
  escaped by that same rule,
  with a backtick of the name's own escaped as well,
  because the backticks around it are what delimits it.
- The identity text the arriving marker carries is shown unquoted,
  escaped by that same rule,
  so the marker is not a way to end the one line or to reorder what follows it.

Every path printed in the block naming passed-over entries also comes through `path_text`,
so a folder whose name holds a newline,
a quote or a control character cannot add a line to what the shadow prints.
Measured 2026-12-01 against the built shadow,
with a `PATH` whose folder was named with a right-to-left override,
a zero-width space or a newline:
the sentence that names the stopped program and the list of programs of that name each printed one line,
with the character escaped rather than reaching the terminal.
A marker whose starter text held each of the three printed one line as well,
where before this the newline made it print two and the override reordered the rest of it.

### The copies

The same text,
the same check and the same marker are in the three shadows
(`package/cargo-shadow/cli`,
`package/pnpm-shadow/cli` and `package/search-shadow/cli`),
as byte-identical copies of `src/shadow_identity.rs`,
`src/shadow_identity_tests.rs`,
`tests/shadow_identity_copies.rs`
and every part under `src/shadow_identity/`:
the three crates share no dependency,
and `tests/shadow_identity_copies.rs`,
itself one of the copies,
fails when they differ.
The test reads its own crate's `src/shadow_identity/` rather than a list of that folder's names,
and compares the folder with the same folder in each other crate,
so a part added to one crate alone,
a part renamed there,
and a part whose bytes differ each fail,
and a change to any of the three crates' copies fails all three suites.

## The list the search reads

The lookup walks `PATH` in order and answers the first regular file this account may execute.

`PATH` is read as operating-system text,
never as text:
the value is never decoded,
and the list is cut into entries by the standard library's own reading of this platform's separator
(`std::env::split_paths`).
An entry whose bytes are not valid UTF-8 is an entry like any other:
it is looked up,
it is passed over when no folder of that name exists,
and the rest of the list is still searched.

With `PATH` not set at all there is no list to search:
the shadow prints one line saying the variable is not set,
names the variable,
keeps no default path of its own,
and ends `127`.
A search of folders the person did not name would find a tool they did not choose.
A shell does not behave that way:
it falls back to a default list of its own.

An entry that is empty is skipped on purpose,
which is a deliberate difference from a shell.
A shell and `execvp` read an empty entry as the folder they stand in,
so a plain file named after the tool there would become the program that runs;
the shadow does not let the folder a command was pointed at choose that program either.
The one case this loses is a real tool reachable only through the empty entry.

When the list was read and holds no real tool,
the shadow prints its line saying so and ends `127`.
That sentence is true of every list the shadow can read,
including one whose entries are not text,
because such an entry is searched like any other (issue 6802).

The identity and loop rules win over every entry:
a candidate that resolves to this binary,
carries the shadow identity,
or leads to a shadow through a launcher record is passed over without being started
(see [Never starts a shadow](#never-starts-a-shadow)).

### A candidate this account may not execute

In `pnpm-shadow` and `search-shadow` the lookup asks the system whether this account may execute a candidate,
never whether any of the file's three execute bits is set,
and never reads the mode bits itself
(`euidaccess` with `X_OK`,
the form of `access(2)` that asks about the user the process runs as rather than the one that started it,
and in the system's words the `faccessat` with `X_OK` and its "use the effective account" flag).
A mode names three classes of user,
and the kernel reads only the class the account asking belongs to:
a file of mode `0010` sets the execute bit for its group,
so a test of "any execute bit is set" accepts it where the kernel refuses it to the file's owner;
a file with mode `011` carries execute bits for the file's group and for other users,
the owner's slot is empty,
so its owner may not run it and a shell passes it over and runs the next program of that name.
The shadow does the same for `011`,
for `411` and for every mode whose execute bits are not this caller's.

The system's answer also carries what no mode bit says:
a file of mode `0755` on a file system mounted without execution is one the kernel refuses,
and the access check says so.
A file system that records no permission bits is the other way round:
its modes come from the mount,
which usually gives every file execute rights,
and the check answers about the caller's right on that file system.

When this account may not execute the candidate,
the search passes it over and goes on to the next tool of that name on `PATH`,
which is what a shell's own search does over the same list.
The lookup never starts a candidate to find out:
the question is asked about the file,
so no program the search is still deciding about is run.
The answer can go stale between the question and the start,
because the system decides again when the program is started;
a start the system then refuses is reported in the parts of a refused start,
with status `126`,
and when no candidate is left the search ends `127`.

`cargo-shadow`'s lookup reads the file's execute bits itself instead of asking the system this way.

## A refused start

A start that did not happen prints three parts on standard error,
each on its own line,
in that order:

- the first names the program and what refused it,
  in an opening that names the failure and its cause,
  or the check's own sentence when the check refused it;
- the second is the repair,
  opening with `what to do:`,
  which names the way out of the state the first part describes;
- the third is the status,
  opening with `exit status:`,
  which says that the command reports `126` rather than an exit status of the tool's own,
  and that nothing of the tool ran.

`126` is the shell's convention for a program that was found and could not be started.
A fault no sentence knows keeps the system's own words and claims no cause;
each crate's README says how many parts it prints for that answer.
The exact wording of the parts,
the arms by state,
and each crate's measurements are in the README of each tool.

The kernel answers `No such file or directory` for a program that went,
a script whose interpreter is not there and a program whose loader is not there,
so the first part keeps the kernel's cause and names the program file in all three,
and only the repair part says which of them it is
(each crate's `src/refused_start.rs`).

## The Rust format check

The root `rustfmt.toml` lays out each crate's Rust,
and the formatter's check prints every file it would rewrite,
changing nothing.
Each README gives the task that runs it,
and the commit whose layout the check passed on.
The reformat was issue 6877's round,
which changed no line by hand.
What the check printed before it is kept,
at `doc/planning/the-format-task-in-each-shadow-crate-and-what-its-check-prints.md`.

## No test reads or writes a folder of the account's own

Every folder a crate keeps something in is computed from the process environment,
and in a test process those variables name the person's own folders,
so no test may let it resolve one (issue 6873).
A test hands its own folders in instead,
and a test that reaches such a resolution without doing so fails with a sentence naming both calls:

- a start's folder:
  `use_root_for_test(Some(RootChoice::Use(folder)))` names the folder a start's name is made in,
  and `Some(RootChoice::Unavailable)` asks for a machine that gives none
  (`src/shadow_identity/start_name_directory.rs` in each crate).
