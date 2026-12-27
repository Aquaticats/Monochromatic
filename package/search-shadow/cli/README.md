# search-shadow

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Shadows the tools that walk many files:

- `rg`.
- The grep family:
  `grep` / `egrep` / `fgrep` / `ugrep` / `ug` / `ag` / `ack`.
- The finders:
  `find` / `fd` / `fdfind` / `bfs` / `tree`.
- The counters:
  `du` / `ncdu` / `tokei` / `cloc`.

Started under one of those names,
the binary lowers its own disk priority to best-effort level 7
(the same as `ionice -c2 -n7`,
set directly with the `ioprio_set` system call) and replaces itself with the real tool,
which keeps the priority.
So it adds no process,
except while it caps a stream:
for a run whose standard output or standard error is not a terminal it stays alive as the real tool's parent,
copies that stream on up to a cap of its own and stops the tool once either stream passes it (see "The output cap").
Exit codes,
terminal behavior and a signal a caller sends to the search are kept.
Started as `search-shadow`,
it offers the `link` command and the `--help` and `--version` flags.
The last two say plainly that it is a shadow and list the tools it shadows.
When a shadowed tool is asked for its version or help,
the shadow says so (see "Version and help" below).

## The C library the Linux archive needs

The two GNU Linux archives of this tool (`linux-x64` and `linux-arm64`)
are built on the Ubuntu 24.04 runners of its release job,
so they are linked against glibc 2.39 and start on a host with glibc 2.39 or newer
(`doc/decision/container-base-distro.md`,
section "Shipped release binaries keep their glibc floor",
which records `ldd --version` in `docker.io/library/ubuntu:24.04` printing glibc 2.39).

On Alpine and other musl systems,
use the static `musl` archives for `linux-x64-musl` and `linux-arm64-musl`.
The first release with both static archives is `0.2.3-alpha.12`.
Older versions ship GNU archives only.
If your lock selects one of those versions,
run `chromapm update cargo:monochromatic-search-shadow` before installing.
See [the published versions and checks](../../../doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md).

## Why

A broad search reads hundreds of thousands of files.
On this host's DRAM-less NVMe,
concurrent cold readers raise everyone's read wait from about 1 ms to about 8 ms (median) with 100 to 200 ms tails,
which stalls the desktop.
The measurements are in `doc/planning/agent-search-io-throttle.md`.

## What it does

A wide recursive search from a repository root is refused with status `2`,
and the same tool runs when given a narrower path:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-shadow/cli/asset/readme/refuse-wide-walks.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/refuse-wide-walks-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/refuse-wide-walks-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/refuse-wide-walks-still-light.svg">
<img src="asset/readme/refuse-wide-walks-animated-light.svg" width="824" height="552" alt="Terminal recording: search-shadow refuses recursive grep and find at a repository root with exit status 2, then grep finds needle in the narrower src folder.">
</picture>
</a>

Each picture opens a recording in a player where you can pause,
seek and copy the text.
The recording's `ls -A Projects/demo` shows the `.git` folder
that makes `Projects/demo` a repository root,
and `cat` shows the file the narrower search finds.
Each recording's invented home has a `.bashrc` that puts `.cache/search-shadow-bin` first on `PATH` before the first prompt,
and in the refusal and link-following recordings also runs `search-shadow link .cache/search-shadow-bin` there
with its output discarded,
while the link-following one also creates its two links.
The shell shows each refusal's status with `echo "exit status: $?"`.

A `grep -R` search over a directory with a link circle ends instead of looping,
and a file reached only through a link is still searched:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-shadow/cli/asset/readme/follow-links.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/follow-links-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/follow-links-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/follow-links-still-light.svg">
<img src="asset/readme/follow-links-animated-light.svg" width="774" height="420" alt="Terminal recording: search-shadow rewrites grep -R over a tree with a loop to a self link and a link to shared/extra.txt, prints its notice, and searches each file once.">
</picture>
</a>

`head` shows both files the search reads,
and `ls -F tree` marks the links with `@`.
`tree/loop` points at `.` and would send a link-following walk round forever;
`tree/outside-link` points at `../shared`,
outside the walked folder,
so the shadow adds that one link path and leaves the loop unfollowed.

- Runs the real tool at best-effort level 7.
  The class is honored under the BFQ and mq-deadline schedulers,
  which `/etc/udev/rules.d/61-nvme-bfq.rules` sets on `nvme0n1`.
  Under kyber it is accepted and ignored.
  If the kernel refuses the call,
  the tool runs at normal priority.
  This is one of the crate's `unsafe` calls;
  the others ask the system whether this user may execute a candidate program,
  in `src/real_binary.rs`,
  ask the file system for its used bytes with `statvfs`,
  in `src/du_total/filesystem_usage.rs`,
  replace this process with the program,
  in `src/exec_directly.rs`,
  which also puts the pipe signal back to its default action as the standard library's own start does,
  so `egrep PATTERN FILE | head -1` ends the real tool quietly with `SIGPIPE` as it does without the shadow,
  and,
  in `src/output_cap/carrying_a_stop_signal.rs`,
  let a stop signal be recorded instead of ending the shadow and carry it to the tool.
- Runs the first program on `PATH` that this user may execute,
  as a shell's own search does,
  so a file whose execute bits belong to another user is passed over (see "Which program runs").
- Refuses the short flag `-r` for `rg` anywhere with exit code 2.
  In ripgrep `-r` is `--replace`,
  not grep's "recursive":
  `rg -rl PATTERN` replaces every match with the text `l` and lists no files.
  ripgrep already recurses,
  so drop `-r`.
  Write `--replace TEXT` for real replacement (still allowed).
  There is no escape hatch.
- Refuses `rg` when its standard input is a pipe and it names a search path,
  with exit code 2.
  ripgrep reads the named paths and never the pipe there,
  so the piped lines would be dropped and the search would run over the path.
  The message names the command,
  says the piped input would be ignored,
  and gives the ways forward:
  drop the search path to filter the pipe,
  drop the pipe to search the path,
  or keep both by naming the pipe as one of ripgrep's own inputs:
  `-f -` and `--file=-` read the patterns from it,
  `-f-` and `-f=-` spell the same value inside one word,
  `--in -` and `--in0 -` read the list of search paths from it,
  and `-` beside a path searches the pipe and that path.
  Naming `-` as a path or as the value of those four flags,
  `--files`,
  a redirected file,
  a socket and an unpiped run are all left alone.
  A path list read from a file with `--in PATHLIST` is a named search path as well,
  because ripgrep searches those paths and none of the pipe,
  while `--in -` reads that list from the pipe.
  There is no escape hatch.
- Refuses `rg` with `--hidden` / `--no-ignore*` / `-u` / `-.`,
  no search path and no input it reads,
  when run from a git repository root.
  A search path is a word of ripgrep's command line that is neither a flag nor a flag's value,
  or a path list named with `--in` / `--in0`,
  so `rg --hidden --max-bytes 100000 needle` is refused exactly as `rg --hidden needle` is,
  and `rg --hidden --in PATHLIST PATTERN` is not.
  A later flag that turns the widening off again is read as ripgrep reads it:
  the last flag for a part of the walk decides.
  So `rg --hidden --no-hidden needle` and `rg -u --ignore needle` run,
  while `rg -uu --ignore needle` is still a walk over hidden files.
  The parts are ripgrep's own:
  hidden files,
  `.ignore` and `.rgignore` files,
  `.gitignore` files,
  a repository's `.git/info/exclude`,
  git's global ignore file,
  the files `--ignore-file` names,
  and the ignore files of parent directories.
  Three of them are read through two switches,
  so fewer flags than sources can widen a walk:
  `--no-ignore-vcs` also stops the `.git/info/exclude` and global sources,
  a parent directory's `.ignore` rules need `.ignore` files read as well,
  and `--no-ignore-files` widens nothing unless some `--ignore-file` names a rule file to govern,
  so `rg --no-ignore-files needle` runs.
  This reading is measured,
  not read off the manual:
  for every flag of ripgrep's own help that turns an ignore source or hidden files on or off,
  alone and in every ordered pair of two of them,
  with and without a rule file for `--ignore-file`
  and with a configuration file in front of the command line,
  the parts this tool calls wide are the parts the real tool did not respect.
  That is 631 rows measured on ripgrep 16.0.0,
  kept in `tests/widening_flag_pairs/table.json` beside the script that measures them again,
  and held by `src/widening_flag_pair_tests.rs`,
  which refuses to run against another ripgrep version and says how to measure the table anew.
  `--files` lists files and reads no standard input,
  so a pipe or a redirected file beside it bounds nothing.
  The exit code is 2,
  and the message names the command and the directory,
  then gives two ways forward:
  name a narrower path,
  or set `SEARCH_SHADOW_ALLOW_WIDE=1` for one deliberate full walk.
- Reads the ripgrep configuration file that `RIPGREP_CONFIG_PATH` names before it decides,
  because ripgrep prepends that file's words to the command line:
  one shell argument per line after trimming whitespace,
  and a line starting with `#` is ignored.
  So `--hidden` on a line of that file is refused exactly as `--hidden` typed beside the pattern,
  and a `--no-config` that ripgrep parses as a flag stops both reads.
  The switch is the flag and nothing else,
  so a `--no-config` that is a flag's value or that stands after `--` is a pattern or a path and leaves the read
  standing:
  with a file holding `--hidden`,
  `rg -e --no-config` searches for that word and is refused as the widened walk it is,
  while `rg --no-config -e --no-config` reads no file and runs.
  The bytes are split as bytes,
  because that is what ripgrep parses:
  a line that is not valid UTF-8 is still one argument,
  and a byte that is not text on a comment line costs nothing.
  A file that cannot be read adds no word,
  and costs the refusals nothing either:
  ripgrep itself warns about a missing file,
  a file this user may not read,
  and a directory,
  then searches with the command line alone,
  so the three refusals stand whatever that file's state is:
  `rg -rl PATTERN`,
  a pipe beside a named path,
  and a `--hidden` walk with no path are refused exactly as they are with no file named at all,
  while a search that names its path still runs.
  The message names the file and says it could not be read.
  What that leaves open:
  a pipe,
  a socket or a device named by that variable holds words ripgrep applies,
  and the shadow must not read them,
  since a second reader would take the bytes ripgrep then misses.
  So a pipe refusal or a wide-walk refusal beside one would rest on a word the shadow never saw,
  and is not made,
  while a `-r` a person typed is refused there as everywhere.
  A regular file that changes between the shadow's read and ripgrep's read can differ in the same way.
- Refuses neither of those when the argument list holds a flag it does not know:
  a long flag outside ripgrep's own manual,
  or a one-letter flag ripgrep does not have.
  Such a flag may take the next word as its value,
  so the count of search paths would be a guess,
  and a wrong guess refuses a search that runs.
  The flag vocabulary is in `src/rg_flags.rs`,
  the long flag names in `src/rg_flags_the_long_flags.rs`,
  and `src/rg_flags_tests.rs` holds them against the installed ripgrep's own `rg --generate man`.
  Those three tests need a real ripgrep on `PATH`,
  and one that is not found fails the suite with the line saying which install it wants,
  rather than passing without the check.
  The manual they read is the installed ripgrep's own,
  so a ripgrep whose flags differ is a mismatch to mend in the lists,
  not a check that may be skipped.
- Refuses a recursive `grep` / `egrep` / `fgrep`
  (`-r` / `-R` / `--recursive` / `--dereference-recursive` / `-d recurse`) that names no path or names a wide one.
  Also refuses `find` or `bfs` that start at a wide path without `-maxdepth` of 3 or less.
  The leading options are read as the tools read them:
  `-S STRATEGY`,
  `-f PATH` and `-D FLAG` take the next word,
  and `-f`'s word is a start point of its own,
  `-jN` and `-ON` carry their value in the word,
  and `-Sdfs` is accepted as `bfs` accepts it,
  so no option's value is taken for a start point.
  A wide path is a git repository root,
  the home directory or the filesystem root.
  The message suggests a narrower directory,
  `rg PATTERN PATH` or `rg --files PATH`,
  and the same `SEARCH_SHADOW_ALLOW_WIDE=1` escape.
- Caps the real tool's standard output and its standard error at 8,388,608 bytes (8 MiB) each
  when that stream is not a terminal (see "The output cap").
  `ncdu` is the one name it never caps:
  a `ncdu` export cut short is not a valid export.
- Rewrites a link-following walk so it reads each file once and ends,
  while still searching a file that only a link reaches
  (see "A search that follows links").
  A search that follows no link pays nothing for this.
- Answers a summarized `du` total for a folder that is the root of its own file system,
  or that holds such a root below it,
  from the file system's used bytes instead of walking it
  (see "A `du` total read from the file system").
  Every other `du` walks as it always did.
- Only slows down the other tools
  (`ugrep` / `ug` / `ag` / `ack` / `fd` / `fdfind` / `tree` / `du` / `ncdu` / `tokei` / `cloc`).
  `fd` is never refused.
  Scripts that relied on plain GNU or ripgrep behavior for a wide walk will stop.
  That is deliberate.
- Adds one line on standard error after a lone `--version` and one section on standard error after a lone `--help` (see "Version and help").
- Never starts a shadow as the real tool
  (see "Never starts a shadow").
  That holds for every release from `0.2.3-alpha.1` on,
  which carries the identity text;
  a copy of an older release on `PATH` ends the search with status 2 instead.
- Passes arguments through byte for byte,
  including ones that are not valid UTF-8.

In Claude Code shells,
`grep` and `find` are shell functions that run Claude's embedded `ugrep` and `bfs`.
Functions win over PATH,
so the links reach `rg` there but not those two.

## A search that follows links

Issue 6999:
on 2026-12-16 two agents stood still for hours in `grep -R` and `du`,
and the owner answered the same day:
"We control search shadow,
so this is a our problem."
The links of the `uses/` folders and of `node_modules` make circles,
so a tool that follows them reaches the same files over longer and longer paths and never ends.

A command that names a flag to follow links is rewritten before the real tool starts;
a command that follows no link returns from the flag check alone and pays no walk.
The rewrite runs for `grep`,
`egrep`,
`fgrep`,
`ugrep`,
`ug`,
`ag`,
`ack`,
`rg`,
`fd`,
`fdfind`,
`find`,
`bfs`,
`du` and `tree`:

- The shadow walks the requested folders without following any link.
  It remembers every directory and file by its device and inode,
  so a circle ends at the directory it already walked and a file reached by two paths is counted once.
- The follow flag becomes its non-following form:
  `grep -R` becomes `grep -r`,
  `rg --follow` becomes `rg --no-follow`,
  `find -L` becomes `find -H` (and bfs's `-follow` is dropped),
  `du -L` becomes `du -D`,
  `tree -l` is removed,
  and for `rg`,
  `fd` and `ugrep` a non-following switch is prepended so a configuration file
  or a later word cannot turn following back on.
- Each link path whose target lies outside the folders the real tool already walks is appended
to the rewritten argument list.
  The path keeps the spelling the link has inside the walked tree,
  so a searcher prints the same match path it printed through the real tool.
  A link whose target lies inside a walked folder is not added,
  because the real tool already reaches that target without following the link.
- A file that only a link reaches is therefore still searched.

When a link was reached and the rewrite changed the real tool's own walk,
the shadow writes one line to standard error saying how many link paths outside the walked folders it added,
how many links inside them it left unfollowed,
and that each file is read once.
The line is printed whoever runs the command.
For `find`,
`bfs`,
`du` and `tree` it also says that the output's paths and totals may differ
from the real tool's own link-following walk,
because their output shape cannot be reproduced by such a rewrite.
For the searchers and `fd` the matched lines and listed paths stay the same
apart from the duplicate paths the old walk printed through circles.

The walk and the rewrite are in `src/follow_links.rs`,
`src/follow_links/link_walk.rs` and one writer per tool family under `src/follow_links/`.
The process test `tests/a_search_that_follows_links_ends.rs` builds a small folder
whose twenty-four subfolders are tied into a ring by two links each,
with one outside file reached by one link,
and checks both that the search ends quickly with each file listed once and that the outside file is still searched.
The unit tests in `src/follow_links_tests.rs` check each tool's flag rewrite,
the no-link fast path and that an inside link is not added.

What was measured on 2026-12-16:
the issue's own command,
`grep -R "observeLoggerCallbacks" -n package/ssg/aquati.cat package --include='*.test.ts'`,
run in this checkout against `/usr/bin/grep` with a successful-open probe and a one-minute bound,
opened 1,388,758 paths in 60 seconds but reached only 1,747 distinct regular files by device and inode,
and was ended by the bound with status 124.
The same command through the built shadow ended with status 0 in 32.791 seconds,
printed its 16 matching lines,
and reported 158 outside link paths added and 3,561 inside links left unfollowed.
On the small ring fixture,
direct `/usr/bin/grep -R -l needle root` on a fixture of eight ring files,
one outside file,
sixteen inside links and one outside link opened 1,060 paths
and reached 10 distinct regular files by device and inode before ending with duplicated answers,
while the same search through the built shadow ended in about 65 ms with the 25 expected paths once each.

What this does not cover:
a flag the rewrite does not know makes the ripgrep rewrite decline and run the real tool unchanged,
`rg --in`/`--in0` path lists are not read,
and `du --files0-from` is not read,
so those runs keep the real tool's own walk.
A hard link inside a walked tree is still reached through both its names,
because the real tool walks both names.
A path whose target is inside a walked folder but which the tool's own ignore rules skip at its
real path is not searched through the link either.

## Which program runs

The lookup walks `PATH` in order and answers the first regular file this user may execute.
It asks the system for that right with `euidaccess`,
the form of `access(2)` that asks about the user the process runs as rather than the one that started it,
and never reads the mode bits itself.
A reading of the mode bits gives a different answer:
a file with mode `011` carries execute bits for the file's group and for other users,
the owner's slot is empty,
so its owner may not run it,
and a shell passes it over and runs the next program of that name.
The shadow does the same,
for `011`,
for `411` and for every mode whose execute bits are not this caller's.

The system's answer also carries what no mode bit says:
a file of mode `0755` on a file system mounted without execution is one the kernel refuses,
and the access check says so.
A file system that records no permission bits is the other way round:
its modes come from the mount,
which usually gives every file execute rights,
and the check answers about the caller's right on that file system.

Three things about the list itself decide what that walk even sees.

With `PATH` not set at all there is no list to walk:
the shadow prints one line saying so and ends `127`,
and it keeps no default path of its own.
A shell does not behave that way:
`env` and `/bin/sh` fall back to a list of their own and still find `/usr/bin/rg`
(measured 2026-11-30T21:20:39-05:00 with `env --ignore-environment`,
which ran `/usr/bin/rg` where the shadow answered with its line and `127`).

An entry holding bytes that are not valid text is read as those bytes:
the shadow splits the value into entries without decoding them,
so such an entry is looked up like any other and is skipped when no folder of that name exists,
and the rest of the list is still searched
(measured the same minute:
a `PATH` whose first entry ends in byte `0xFF`;
the shadow ran `/usr/bin/rg` with the search's own status).

An empty entry is skipped on purpose,
which is a deliberate difference from a shell.
A shell and `execvp` read an empty entry as the folder the search stands in,
so a plain file named `rg` there would become the program that runs the search;
the shadow's rule would then be chosen by the folder a search was pointed at.
The one case this loses is a tool reachable only through the empty entry.
Measured the same minute:
with `PATH=:/usr/bin` in a folder holding a script named `rg`,
`env` ran the script and the shadow ran `/usr/bin/rg`.

The identity check still wins over that answer:
a candidate that carries the shadow identity,
or leads to one through a launcher record,
is passed over without being started (see "Never starts a shadow").
A candidate whose bytes cannot be read is another matter:
an execute-only program cannot be read to look for the identity,
which is no verdict,
so it is chosen,
and the start checks it again while open.
When that copy cannot read its own file,
the stop it reaches says so in a sentence of its own:
that the program's own file cannot be read by the account that ran it,
that a search meeting a file it cannot read cannot see what that file is,
and that this is one way to reach the stop,
with the three repairs that fit.
It never says a search chose the copy,
because a wrapper script that narrows `PATH` and starts the tool by name reaches the same stop with no search having
chosen anything (issue 6766),
and a copy whose file can be read prints the same parts as any other refused start.

When every candidate is passed over,
the search ends with exit code 127 and the line naming the missing tool.
When a candidate is chosen and the system will not start it because its interpreter or its loader is gone,
the search ends with exit code 126 and the parts of a refused start on standard error
(see "When a start fails").
That case is not retried at the next program of that name:
asking whether a program starts costs starting it.
A script whose interpreter is gone and a program whose loader is gone
are not the same to the two programs a person would compare with:
`bash` stops at the first with status 126 and at the second with status 127,
and `execvp`,
which `env` uses,
runs the next program of that name in both cases.
The shadow ends at the candidate with 126 either way.
Measured 2026-11-30 with bash 5.3.20 and coreutils 9.12,
against a four-line script whose first line names an interpreter no machine has
and a copy of `/usr/bin/true` whose `PT_INTERP` names a path that does not exist.

## The name a started tool shows

A process list names a process after the last segment of the path its start was given,
not after the file that path leads to (the kernel's `kbasename(bprm->filename)`,
`fs/exec.c`).
A start through `/proc/self/fd/<n>`,
which is how a compiled program is started so that the file that runs is the file that was checked,
therefore showed the descriptor's number where the tool's name belongs:
`pgrep rg` and `pgrep --exact rg` found nothing,
`pkill rg` and `killall rg` had no target,
and `top` and `ps` showed a digit (finding M1 of `doc/second-pass-read-of-0.2.3-alpha.3-of-2026-11-30.md`).

The start now goes through a symbolic link whose own name is the name the tool was called by,
pointing at `/proc/self/fd/<n>`.
The kernel follows the link to the same open file,
so the program that runs is still the one
that was checked,
and it names the process after the link:
`comm` says `rg` or `grep`,
and `pgrep`,
`pkill` and `killall` by that name find it.
The link lives in a folder made for that one start,
under the first of `$XDG_RUNTIME_DIR`,
`$TMPDIR`,
`$HOME/.cache` and `/tmp` that this account may write in
(`<folder>/monochromatic-shadow-start-names-<account number>/start-<process number>-<n>/<tool>`).
A start that keeps the shadow alive to add its version or help line removes the folder when the real tool has finished;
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
and the doc of `open_start_folder` in `src/shadow_identity/start_name_directory.rs` says why the open does not refuse it.
Only a folder this account owns is used:
a folder that another account owns,
with mode `0700` or any other,
is passed over as the next candidate is tried,
because that folder's owner could replace the start folder and the link inside it.

`argv[0]` is the name the tool was called by,
so the tool's own messages name the program the way a person typed it:
`grep needle no-such-file` prints `grep: no-such-file: No such file or directory`
through the shadow as it does directly,
rather than the real tool's path (issue 6779).
A multi-call program still picks its applet,
because the last segment of that name is the one the person typed.

### What the name gives up

The link is a name in a folder this account owns,
so a process running as the same account could replace it in the instant between its creation and the start.
That instant was measured at 191 to 299 microseconds for a start that replaces the shadow's own process and
324 to 491 microseconds for one that starts the tool as a child,
ten rounds for each under a tracer,
which stops the traced process at every call and so makes each reading longer than it is
(`doc/start-names/start-folder-life-arms.txt`).
The release before this one started the tool through `/proc/self/fd/<n>` itself,
which no name can change,
and that is what this route gives up.
Against another account it gives up nothing:
a folder that is not this account's own is never used,
so where the first candidate folder belongs to another account the start falls back to that descriptor path and
the older name.

### When the name cannot be right

A machine that gives the shadow no folder it may write in leaves the start where every release
up to 0.2.3-alpha.3 had it:
through `/proc/self/fd/<n>` itself,
which runs the same checked file and names the process after the descriptor's number.
No kernel makes the name wrong here,
because the name is the last segment of the path as written,
and that segment is the link's:
measured on `6.12.100+deb13-cloud-amd64`,
a long-term branch,
the kernel named the process
after the link as it does on `7.3.6-3-cachyos`
(`doc/start-names/start-routes-on-6.12.100-deb13-cloud-amd64.txt`).
What differs between kernels is the other route,
`execveat` on a descriptor with an empty path,
which is named after the file's own name only from 6.14 and on the long-term branches that carry that backport
(`doc/troubleshooting/a-process-is-named-after-the-last-segment-of-the-path-its-start-was-given.md`).

What a person sees on such a machine is the older behaviour:
`comm`,
`top` and `ps` show a number,
`pgrep <tool>` and `pkill <tool>` find nothing,
and the process is found by its command line instead:

```bash
# The tool is found by the word that starts its command line, which is right on every kernel.
pgrep --full --exact "grep needle"
# Or by the descriptor's number, which the name shows as its own process number would be.
pgrep --exact 3
# The command line of any process, whatever its name.
tr '\0' ' ' < /proc/<process>/cmdline
```

The name a start is given is at most 15 bytes,
because the kernel keeps that many
(`TASK_COMM_LEN`);
every name this crate shadows is shorter.

## Never starts a shadow

The owner's rule:
"We should never invoke ourselves recursively."
Two copies of `search-shadow` at different paths (a worktree's links and the main checkout's,
for one) used to choose each other as the real `grep`
and replace themselves with each other without end:
measured 2026-11-07 at about 105 starts per second under `strace`,
at a quarter of one CPU
(`doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md`).
A path or a version says nothing about what a file is,
so the rule has three parts that do not depend on either:

- Identity.
  Every shadow program (`cargo-shadow`,
  `pnpm-shadow` and this one) carries the same text in an ELF section of its own,
  `.monochromatic_shadow_identity`:
  `MONOCHROMATIC-SHADOW-IDENTITY/1 <crate> <version>`.
  The lookup of the real tool skips a candidate that carries it,
  whatever its version and whatever name it sits under,
  without starting it.
  Every release from `0.2.3-alpha.1` on carries that section;
  `0.2.2` and the releases before it carry no section at all,
  so a copy of one on `PATH` is taken for the real tool and started.
  That copy looks the same name up again and finds this shadow,
  which stops at the arrival stop below with status 2,
  so the search does not run.
  A lone `--version` or `--help` reads worse,
  because the older copy writes no marker,
  so the count of starts never reaches the shadow it starts,
  and each of the two starts the other as a child until the system refuses another process.
  Measured 2026-11-30 with the released `0.2.2` program under the name `rg`,
  ahead of this release's link and behind it:
  a search ended with status 2 and the stop line either way,
  and `rg --version` ended with status 126 and `Resource temporarily unavailable`
  once the scope it ran in refused another process,
  where the same `0.2.2` program alone printed the match.
  A candidate with a launcher record beside it (`<launcher>.launch`,
  written by `chromapm`) is judged by the program the record names,
  through further launchers (at most eight,
  a longer chain counts as a shadow);
  the adjacent record identifies the program the launcher starts.
  The launcher itself is a copy of `chromapm`.
  A candidate that cannot be read,
  or a record that names a missing file,
  is no verdict.
- The start.
  The chosen program is opened once and checked while open,
  and a compiled program is started through that open file (`/proc/self/fd/<n>`),
  so a path made to name a shadow after the check cannot reach the start.
  A script,
  an unreadable program or a launcher is started by its path.
  The start is `execve` itself and never `execvp`,
  so no shell stands between the file and the kernel (see "When a start fails").
- Arrival.
  Every start of the real tool that the shim makes sets `MONOCHROMATIC_SHADOW_STARTED_BY` to the starter's mode (`exec` or `spawn`),
  process number,
  birth identity (the start time in `/proc/<pid>/stat`),
  crate name and version,
  the name of the tool that start looked up,
  and how many shadow starts this chain of starts has made.
  A shadow that finds the marker left for its own process (after `exec`) or for its direct parent (after a child start)
  was started by a shadow,
  and it stops when the name it runs as is the name the marker holds:
  looking the real tool up again would reach this very program once more.
  It does nothing,
  prints one line naming both shadows,
  the tool,
  the stopped program by its own path,
  and every program of that name that the `PATH` it was given holds,
  and exits with status 2.
  A chain that keeps changing names stops the same way once it has made eight shadow starts,
  which is what ends a ring of programs that hand the search to one another with an `exec`.
  The marker names the process the start began or that process's direct child,
  and a hand-off that runs the next program as a child of its own is a third process the marker does not name:
  the name it holds is not that shadow's to stop on.
  The count is,
  and every start continues it whoever the marker was written for,
  so that hand-off ends the ring at the eighth start as well.
  Measured 2026-11-30 with two stand-in tools that hand `egrep` to `fgrep`:
  the second start's marker reads `hop=2` through an `exec` and `hop=1` through a child start in the release before this one.
  Measured 2026-11-30T21:12:58-05:00 against the built shadow:
  a marker naming no process of this start,
  with `hop=5`,
  is written as `hop=6` by the next start on both routes,
  `exec` under a terminal and the capped child start into a pipe.
  Measured 2026-11-30T21:12:58-05:00 against the built shadow,
  in a scope with a process limit so a ring the rule did not end was cut short by the scope:
  a `grep` script on `PATH` that ran this shadow as its child made the shadow start itself 31 times,
  every start's marker counting `hop=1`,
  and with the count carried the same script ends the ring at the eighth start of the program on `PATH`,
  where the shadow that start began prints one line and exits with status 2:
  "monochromatic-search-shadow 0.2.3-alpha.3:
  stopped at once,
  before doing anything,
  because a program in between handed it the marker written by monochromatic-search-shadow 0.2.3-alpha.3 (process 3465470) for the real `grep`;
  a shadow never starts a shadow,
  and this chain of starts has made as many shadow starts as one chain of starts may,
  and a program between its shadows handed the marker on."
  The count that reaches it in a marker handed on through a program in between is the fourth reason a start stops,
  `TooManyHopsThroughAnotherProcess`,
  and the first three are the same name,
  eight starts of a chain that changes its name,
  and a marker from a release that named no tool.
  This stops what no check of a file sees (a script that runs a shadow,
  a launcher with no record).
  The quote is what `0.2.3-alpha.3` printed;
  the line has changed since,
  and a stop at the cap now names the tool the marker was written for as well as the name this shadow runs as,
  lists the programs of both names,
  and says that a count of starts reached the cap,
  that the count rides in `MONOCHROMATIC_SHADOW_STARTED_BY`,
  and what a chain a person meant to run does about it
  (`package/pnpm-shadow/cli/doc/the-stop-at-the-cap-names-the-tool-the-count-and-the-way-out.md`).
  A script the real tool runs is further down and passes,
  so `grep` called from inside `rg`'s own children still works,
  and a script that reaches another tool of the family passes too.

- Cost.
  Measured 2026-11-07 with `hyperfine` (500 runs per arm,
  `rg x` through a link to `true`,
  run under `env`):
  mean 2.2 ms for 0.2.2 against 2.3 ms for this change,
  and 2.1 ms against 2.4 ms in the repeat,
  so the added work is about 0.2 ms.
  The program file of every shadow is read in a few small reads whatever its size.

The line shows three texts that this program did not write itself,
and each of them is escaped so that no character of it can reorder the line,
hide itself in it or end it:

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

The rule is `path_text` in `src/shadow_identity/arrival_stops.rs`,
which is `format!("{path:?}")`,
and a name or a marker's text is that rule without the quote characters a path is shown between.
Measured 2026-12-01 against the built shadow,
with a `PATH` whose folder was named with a right-to-left override,
a zero-width space or a newline:
the sentence that names the stopped program and the list of programs of that name each printed one line,
with the character escaped rather than reaching the terminal.
A marker whose starter text held each of the three printed one line as well,
where before this the newline made it print two and the override reordered the rest of it.

The same text,
the same check and the same marker are in the other two shadows
(`package/cargo-shadow/cli` and `package/pnpm-shadow/cli`),
as byte-identical copies of `src/shadow_identity.rs`,
`src/shadow_identity_tests.rs`,
`tests/shadow_identity_copies.rs` and every part under `src/shadow_identity/`:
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

### `egrep` and `fgrep` are scripts that run `grep`

GNU installs `egrep` and `fgrep` as four-line shell scripts
whose last line is `exec grep -E "$@"` and `exec grep -F "$@"`.
`exec` keeps the process number and birth identity,
so the `grep` the script reaches is the very process the marker names,
and the `grep` on `PATH` is this shadow's own link.
That arrival runs under another name of the family,
so the shadow runs it.
The search then goes through the shadow's `grep`,
which finds the real `grep` and applies its own refusals.
The warning the script prints on standard error,
the match on standard output and the exit status are what a direct run of the same script gives.
A lone `--version` or `--help` of `egrep` or `fgrep` still adds one line or one section.
The shadow of the name you typed adds it,
not the `grep` the script reaches.
A marker that names no tool still stops the shadow,
because its shape cannot be told apart from a loop.
An older release writes such a marker.

## The output cap

A stream nothing is watching is where a runaway search fills a disk.
Issue 3474's run printed 13,328,044,032 bytes of `rg` output into a 16 GiB tmpfs and filled it,
and the owner answered at 2026-11-10T08:23:02-05:00:
"Cap its output (Recommended)".
The owner answered again at 2026-12-01 on the messages beside an answer,
and chose "A:
8 MiB on each stream":
standard error gets a pipe of its own,
and each stream is counted by itself
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Four answers of the morning of 2026-12-01").
So a run whose standard output or standard error is not a terminal passes that stream through the shadow:

- The real tool starts as a child with each such stream on a pipe of its own,
  and the shadow copies the bytes of that stream on while its own count is under 8,388,608 bytes (8 MiB).
- A stream on a terminal is never piped:
  the tool keeps the caller's own descriptor for it,
  so it has the terminal itself,
  and a run with a terminal on each stream still replaces the process with the real tool.
  A run with one stream on a terminal and the other on a file or a pipe is a child run,
  and only the stream nothing is watching is counted.
- Past the cap the shadow closes both pipes,
  writes one line to standard error,
  gives the tool five seconds to end,
  kills it after that,
  and waits 300 ms for the system to report the killed tool gone.
  The line says which stream passed,
  and the stream that did not pass is cut where the run stopped.
  A tool still there at that bound is named in a second line,
  with the program's path,
  its process number and the bound,
  because a kill is a request and the kernel acts on it when the call the tool is inside returns;
  the run still ends 124.
  The line names the command,
  which of the two streams passed its cap,
  the cap (and the name of that cap:
  `limit=output-cap` for standard output,
  `limit=standard-error-cap` for standard error),
  the status and the real tool's own path,
  then the ways forward in the order of what they cost:
  read less (a narrower path,
  then the sentence of the tool that ran,
  which names the options that tool's own `--help` gives and says what each one limits),
  or read all of it with the real tool itself,
  counting the whole answer first (`| wc --bytes`) and writing it to a file only when there is room for that many bytes.
  A stopped `rg` run prints the line below,
  and a run stopped on standard error prints the second one.
  Each was measured through the built shadow on 2026-12-01 (`date --iso-8601=seconds` at 10:26:53-05:00 and
  10:27:13-05:00),
  with the real `/usr/bin/rg` the path in the line names:
  the first over a 25,000,000-byte file of 500,000 matching lines,
  whose whole answer counted first is 28,388,895 bytes (`rg -n needle big.txt | wc --bytes`),
  and the second over this checkout with `--trace`,
  which writes its messages on standard error and nothing on standard output.

  ```text
  search-shadow: stopped `rg -n needle big.txt` after 8388608 bytes of standard output (the shadow's output cap, named `limit=output-cap`, exit status 124). Everything the real tool printed past that cap was dropped, so the standard output above is only its beginning, and its last line may be cut. To read less, narrow the request: a narrower path, and whatever that tool's own `--help` offers: `-g/--glob GLOB` searches fewer files, `-m/--max-count NUM` limits the matching lines per file searched, `-M/--max-columns NUM` shortens long lines, and `-l/--files-with-matches` prints one path per matching file. To read all of it, run the real tool itself, whose path is /usr/bin/rg; count the whole answer first, as `/usr/bin/rg ... | wc --bytes`, and send it to a file only if there is room for that many bytes, because the run this cap answers filled a 16 GiB disk. An output a terminal shows is never capped.
  ```

  ```text
  search-shadow: stopped `rg --no-config --trace nosuchneedlepattern .` after 8388608 bytes of standard error (the shadow's cap on standard error, named `limit=standard-error-cap`, exit status 124). Everything the real tool wrote to standard error past that cap was dropped, so the standard error above is only its beginning, and its last line may be cut, and standard output was cut where the run stopped, so that is not the tool's whole answer either. To read less, narrow the request: a narrower path, and whatever that tool's own `--help` offers: `-g/--glob GLOB` searches fewer files, `-m/--max-count NUM` limits the matching lines per file searched, `-M/--max-columns NUM` shortens long lines, and `-l/--files-with-matches` prints one path per matching file. To read all of it, run the real tool itself, whose path is /usr/bin/rg; count its messages first, as `/usr/bin/rg ... 2>&1 >/dev/null | wc --bytes`, and send them to a file of their own only if there is room for that many bytes, because a file that fills is what this cap is for. A standard error a terminal shows is never capped.
  ```

  The same run of `grep` names `grep`'s own options (measured 2026-11-30T21:32:15-05:00),
  and each of the sixteen shadowed names the cap can stop has a sentence of its own,
  whose backing is the help text quoted in that doc,
  `doc/what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md`,
  beside what a capped run of `du`,
  `tree`,
  `tokei` and `cloc` printed with each option those four rows name.
  Reading less never means a file:
  a file is the shape of the incident the cap answers,
  whose search wrote 13,328,044,032 bytes into a 16 GiB tmpfs.
  How much a tool's own limit limits is that tool's business,
  and the line says it per file where that is what the help says:
  `rg -m` and `grep -m` count matching lines per file,
  so a search that matches in many files still prints one line from each
  (`grep -m 1 m f1.txt f2.txt` printed `f1.txt:m` and `f2.txt:m`;
  measured 2026-11-30T21:08:31-05:00),
  and `find -maxdepth` bounds how deep the walk goes,
  not how many paths it prints at that depth.
  The exit code is `124`,
  `timeout(1)`'s convention for a command it stopped.
- The stream that passes the cap keeps exactly its first 8,388,608 bytes the tool wrote,
  byte for byte,
  so `rg PATTERN PATH > file` leaves a file that is the beginning of the answer and no invented text,
  and `PATTERN > file 2> messages` leaves a messages file that is the beginning of the messages.
- The stream that did not pass is cut where the run stopped.
  Both pipes close when either stream passes,
  so a run whose standard output is ordinary and whose standard error floods keeps the answers it had
  already read and no more,
  and its last answer line may be cut.
  A file that receives both streams on one descriptor (`cmd > file 2>&1`) can therefore reach twice the cap,
  16,777,216 bytes,
  when the two streams each reach theirs.
- A stream on a terminal is never capped.
  The tool keeps that descriptor,
  so colors,
  a pager and a full-screen tool such as `ncdu` behave as they do without the shadow,
  and a run with a terminal on each stream is still the shadow replacing itself with the real tool.
  A run with one stream on a terminal and the other on a file or a pipe is a child run:
  it costs one process and a pipe copy for the stream nothing is watching,
  and the terminal's stream is untouched.
- `ncdu` is never capped,
  whatever its output is.
  Without a terminal its one working mode is an export:
  `ncdu -o -` and `ncdu -O -` write the whole tree as one JSON or binary document,
  and a document cut at a byte count is not a valid one,
  so a run of that name takes the start a terminal's run takes.
  No argument is read for this:
  every `ncdu` run is left alone.
  What bounds an export instead is the number of entries it scans,
  so the byte bound is given up for this one tool and every other shadowed name is still capped.
  The owner decided it on 2026-12-01 at 08:32:17 -05:00
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Three answers of 2026-12-01T08:32:17-05:00:
  `ncdu` and the output cap,
  an acting `find` at the cap,
  and a handed-on removal that finished").
- A signal sent to the search (`SIGINT`,
  `SIGTERM`,
  `SIGHUP`,
  `SIGQUIT`) is carried to the tool,
  and the run then ends the way the tool ends:
  a tool a signal ended is a run a signal ended,
  so the shadow puts that signal's default action back and raises it on itself,
  and a parent reads a death by the signal exactly as it does without the shadow
  (a shell still prints `128 + signal` for it).
  A tool left running with nobody reading its output would keep reading the disk.
- A signal the caller had already ignored stays ignored:
  that is what `nohup`,
  and a non-interactive shell's `&`,
  leave behind,
  and the tool inherits the disposition as it does when the caller starts it itself,
  so `nohup rg PATTERN tree > out.txt &` survives the terminal's hangup.
- A reader that stops listening (`rg PATTERN | head`) is not the cap:
  the shadow stops copying,
  the tool finds its pipe closed,
  and the run keeps the tool's own status and adds no line.
  The one exception is a tool the system does not report gone inside the 300 ms after the kill:
  that tool may still be running,
  so the shadow prints the line about it and ends `1`,
  which is what it already ends when a tool it had to kill reported nothing.
- An output that cannot be written (a full disk) ends with the tool's own failure code,
  or `1` when the tool reported success,
  and one line naming what it failed on,
  because a shortened answer that passes for a complete one is the failure this crate exists to prevent.

The cap runs after the refusal policies,
so a refused run still prints only its refusal.
It does not apply to a lone `--version` or `--help`,
whose output is the tool's own short text.
It never applies to `ncdu`:
that run is left whole,
because a cut export is not a valid export.
It also does not apply to a shadow that a script of the family reached (`egrep` runs this shadow's `grep`):
the shadow the caller started is the one that caps,
so one run adds one process.
A capped run is one process more than the tool,
whichever of the two streams it counts.

What the cap is not:

- Not a refusal.
  The walk runs,
  its head arrives,
  and the status says the answer is only its beginning.
- Not a stop that lets a tool finish its work.
  A tool that also changes what it walks is ended where it stood once its output passes the cap,
  so its work is partial,
  and running the same command again repeats that work from its start:
  measured 2026-12-01T08:20:26-05:00,
  GNU find 4.11.0 walked `/usr/share` with `-fprintf FILE '%p\n' -print`,
  where the action wrote one line to a file for each path and `-print` printed it.
  The direct run made 237,584 actions in 13,877,117 bytes;
  through the shadow 141,246 actions ran,
  in the 8,388,608 bytes that passed,
  and the run ended `124`.
  A tool that acts and prints nothing on standard output is never capped,
  because nothing reaches the cap:
  the same `find` with `-fprintf` and no `-print` made all 237,584 actions through the shadow and ended 0.
- Not line-aware.
  It counts bytes,
  so the cut can fall inside a line and the last line on standard output may be incomplete.
  A consumer that acts on lines acts on that fragment:
  `find DIR -type f -print | xargs rm` and `rg -l PATTERN DIR | xargs rm` are handed a path that is only the
  beginning of a longer one.
  A pipeline answers with the status of its last command,
  so the `124` is lost unless the shell keeps it with `set -o pipefail`,
  or the caller reads `${PIPESTATUS[0]}` under `bash`:
  measured 2026-12-01T08:30:31-05:00,
  one capped run piped into `xargs --no-run-if-empty printf '<%s>\n'` ended 0,
  and the last thing the consumer acted on was the two bytes `/s` of a cut `/some/path/of/the/walk`;
  the same pipeline ended `124` with `set -o pipefail` and with `${PIPESTATUS[0]}`.
  In that run the one line on standard error was the only mark that the command had been stopped early.
- Not a bound on the tool's standard error when that stream is a terminal.
  A stream a person is watching is never piped and never counted,
  so a tool whose standard error is the caller's terminal prints its messages there without a limit.
  The owner decided on 2026-12-01 that standard error gets a pipe and a bound of its own,
  and this release carries it for every standard error that is not a terminal.
- Not a bound on the order of a file that receives both streams.
  `grep PATTERN DIR > file 2>&1` gives the shadow one file for both streams,
  and the shadow's copy writes each stream as its own reads arrive,
  so two writers reach one file without taking turns and a line can be cut at the copy's 64 KiB chunk boundary.
  Measured 2026-12-01T11:14:41-05:00,
  after standard error got its own pipe,
  by running that page's own order measurement through the built shadow over its two fixture trees
  (`doc/both-streams-forwarded-what-a-merged-file-orders-and-what-it-costs/README.md`):
  with both streams under their caps,
  the merged file was identical to a direct run's in 10 of 10 rounds for `grep` and `rg --sort path` on the small tree,
  8 of 10 for `find` there,
  7 of 10 for `find` over the wide tree and 8 of 10 for `rg`'s ordinary walk,
  with 0 to 2 lines per run that neither stream wrote in those rounds;
  with `rg` or `grep` over the wide tree,
  whose answer passes the cap,
  the run ended `124` and the merged file held the 8,388,608 bytes of standard output plus the tool's messages,
  with 1 line neither stream wrote (the stop line itself) and 2 to 27 of the tool's message/answer meeting points broken.
  The same page holds the mechanism and the counts per cell.
- Not a guard the tool keeps for an output it can see.
  GNU `grep` asks the kernel what its own standard output is to answer two questions:
  whether the output file is also one of its inputs,
  which it refuses with `input file is also the output`,
  and whether the output is `/dev/null`,
  which lets it stop at the first match in each file.
  A pipe is neither,
  so both answers change under the cap.
  `grep -rn needle . > results.txt` inside the searched tree
  ended with status 2 and `grep: ./results.txt: input file is also the output` in 10 of 10 direct rounds,
  leaving the file of 29,168 bytes that the tool wrote and skipped;
  through the shadow it read the file the cap was writing
  and ended at the cap with status 124 in 7 of 10 rounds,
  with 8,388,608 bytes of its own output in its own input
  (`./results.txt:24497:./results.txt:23697:...`),
  and ended with status 0 in the other 3 rounds,
  with a file larger than the answer (35,167 or 35,209 or 558,699 bytes)
  because the tool reached the end of the growing file before the copy caught up.
  `grep -rn needle DIR > /dev/null` over an 11,000,000-byte file of matching lines
  ended with status 0 after asking the kernel for 103,104 bytes directly,
  and ended with status 124 and its stop line after asking for 14,199,188 bytes through the shadow
  (measured 2026-12-01T06:45:58-05:00,
  one round of each).
  The bytes were counted with `strace --trace=read`,
  and both statuses are the same without `strace`.
  Running the tool by its own path,
  which the stop line names,
  is the way to keep both guards.
- Not liftable by a variable.
  Running the real tool by its own path is how to read an output larger than 8 MiB,
  and the line on standard error names that path.
- Not a stop that survives `SIGKILL`.
  No program can handle that signal,
  so `kill -9` of the shadow's own process number ends the shadow and leaves the tool it started running with nobody reading its pipe:
  a tool that writes ends at its next write,
  and one that is quiet keeps reading the disk.
  A `SIGKILL` sent to the search's whole process group is the other matter,
  because the tool is not moved out of the shadow's group:
  it ends too.
  Measured 2026-11-30T21:05:43-05:00 with a stand-in `rg` that prints one byte past the cap and then sleeps,
  three runs per shape,
  the shadow started as the leader of a process group of its own:

  - `kill -9 <shadow pid>`,
    with the cap fired 8 to 12 ms into the run:
    the tool was still in the process table half a second later,
    and still there three seconds later,
    in three runs of three;
  - `kill -9 -- -<process group>`,
    with the cap fired 8 to 12 ms into the run:
    the tool was gone half a second later,
    in three runs of three;
  - a stand-in that keeps writing and gets no signal at all:
    it had already ended when the cap's line was read,
    the shadow ended by itself with `124`,
    in three runs of three,
    which is the shape a `SIGKILL` cannot make worse.

  Measured 2026-11-30T19:46:44-05:00 with a stand-in tool that writes its own process number and sleeps:
  a second after a `SIGKILL` of the shadow's own number the tool is gone in the run without the cap and still there in the capped one.
  `SIGINT`,
  `SIGTERM`,
  `SIGHUP` and `SIGQUIT` are carried and end the tool with the shadow.

### What the cap rests on

The size is this round's pick and no record of the project decides it,
so the owner may veto it.
It rests on a measurement of this checkout made 2026-11-30T18:56:06-05:00
(ripgrep 16.0.0,
`--no-config`,
bytes of standard output):

- `rg -n 'import ' -g '*.ts' .` prints 5,147,943 bytes in 43,839 lines,
  the largest ordinary search of the nine measured.
- `rg --files .` prints 2,628,040 bytes in 32,420 lines.
- `rg -n 'TODO|FIXME' .` prints 53,269,836 bytes,
  but in 922 lines:
  it matches a few enormous generated files,
  so it is a listing rather than something to read,
  and the other eight searches,
  which match ordinary source lines,
  stay between 49,279 and 5,147,943 bytes.

So a cap below 5.2 MB would cut an honest search,
and 8 MiB is the next whole power of two above it.
An answer an agent reads whole is far smaller:
the harness that shows a command's output stops it at 50 KB or 2,000 lines,
whichever comes first
(`@earendil-works/pi-coding-agent`,
`docs/extensions.md`),
so the cap is 167 times what one answer holds and 1,589 times below the run that asked for it.

Every other bound here has a measurement beside it:
a stopped tool gets five seconds,
which is more than two thousand times the longest of 45 measured closes (2.30 ms,
2026-11-30T18:57:27-05:00) and the grace this repository's Git wrapper already gives a killed push;
the stop looks at the tool every ten milliseconds,
a hundredth of a second;
the wait after the kill gives up after 300 ms,
which is 454 times the slowest of 900 stops of `rg`,
`grep` and `find` measured as this crate kills them (`doc/the-bounds-on-the-stop-of-a-tool-the-cap-caught.md`);
and the copy reads 65,536 bytes at once,
the default size of a Linux pipe buffer.

### What the cap costs

Measured 2026-11-30 with three arms alternating one run at a time
(`rg -n needle TREE`,
standard output to `/dev/null`,
100 runs per arm):

- a search of 200 matching lines (about 9 KB of output) takes a median of 2.49 ms through the shadow built before the
  cap and 2.69 ms through this one,
  a ratio of 1.08 with a range of 1.03 to 1.17 across ten-round blocks;
- a search of 20,000 matching lines in 1,070,600 bytes takes 7.34 ms and 7.33 ms,
  a ratio of 1.00 with a range of 0.96 to 1.10.

So the cap costs about 0.2 ms on a small output,
which is the pipe copy,
and nothing measurable once the search itself takes milliseconds.
The same search run directly by ripgrep took 1.81 ms and 6.56 ms,
so the shadow's own start (the PATH lookup and the disk priority) is the larger part of what a search pays here.

## A `du` total read from the file system

Status of this section:
unapproved and non-final.
A Pi run wrote and checked it on 2026-12-16 and cites no owner acceptance.
Open:
a bind-mount case has a unit test and no container check.

Twice in three days an agent asked for the size of the shared build folder and stood still:
`du -sh ~/.cargo/build` ran for twenty minutes on 2026-12-16 until it was ended,
and `du -sh ~/.cargo ~/.rustup ...` took twenty-four minutes.
That folder is a file system of its own,
so its size is known without a walk,
and the shortcut makes such a question end at once with a useful answer.

A summarized `du` total (`-s` or `--summarize`) is answered from the file system when

- every option is one the shortcut reproduces:
  `-h` / `--human-readable`,
  `--si`,
  `-k`,
  `-m`,
  `-B` / `--block-size`,
  `-x` / `--one-file-system`,
  and `-P` / `--no-dereference`;
- every operand is an existing directory,
  not a file or a symbolic link,
  and no operand is repeated;
- an operand is the mount point of a whole file system whose type counts its own tree,
  or holds such a root below it and `-x` was not asked for;
- one such operand is enough,
  and other plain operands are walked by the shadow as before;
- a non-counting whole mount as the operand itself leaves the whole command to the real `du`.

Standard output gets the same line `du --summarize` prints:
the size of the operand,
a tab,
and the operand's path.
Standard error gets one sentence saying what the shadow did instead:
it names each file system and its size,
says they came from the file system (`statvfs`) and not from a walk of the files,
and gives the remaining walked part when the operand also had entries walked on its own or a foreign mount.

A folder that is the mount point of a counting whole file system is answered from that file system's used bytes,
plus the used bytes of any counting whole file system mounted below it,
and plus the walked entries of each foreign mount below it (an overlay or FUSE mount whose storage is not described by
those used counts).
Under `-x` nothing below the operand on another device counts,
so no nested mount is added or walked and a foreign mount below never stops the answer.
A folder that holds such a root below it is walked only on its own file system,
skipping each nested counting root,
and each nested counting root contributes its file system's used bytes instead.
No path of this workstation is written into the code;
it reads the process's mount list,
including each mount's file-system type,
and asks `statvfs` for used bytes (`src/du_total.rs`,
`src/du_total/mount_points.rs`,
`src/du_total/mount_list.rs`,
`src/du_total/filesystem_usage.rs`,
`src/du_total/filesystem_walk.rs`,
`src/du_total/filesystem_walk/directory_walk.rs`,
`src/du_total/du_arguments.rs`,
`src/du_total/block_size.rs`,
`src/du_total/size_text.rs`).
The list of types that count their own tree lives in `src/du_total/mount_list.rs`,
and [`doc/du-total-from-the-filesystem.md`](doc/du-total-from-the-filesystem.md) records the kernel source or measurement
each rests on.
A type not on that list (`overlay`,
`fuse` and its `fuse.*` mounts,
`bcachefs`,
an unknown type) is walked.
A Btrfs top-level mount (mount root field `/`) counts its whole tree,
while a Btrfs subvolume mount (root field `/subvol`,
same source) is skipped when that whole file system is already
counted.
A folder that is no mount point of its own,
such as a Btrfs subvolume whose device differs from its parent's,
stays as it is and is walked.
A mount whose own root is below `/` (a bind mount of a subfolder) is not counted as a file system of its own:
a folder holding one walks its entries,
and a root of a file system that holds one from outside its counted file systems walks that part's entries too.

Every other `du` command runs as it does today with the same output:
one that is not summarized,
names a file or a link,
repeats an operand,
asks for an option the shortcut does not reproduce such as `--max-depth`,
`--exclude`,
`--apparent-size`,
`--files0-from`,
`-L` or `--total`,
or names no folder that is a file-system root or holds one,
is left to the real tool's own walk.
The shortcut is in `src/du_total.rs`;
its arguments are read in `src/du_total/du_arguments.rs`,
sizes are formatted in `src/du_total/size_text.rs`,
and the tests are in `src/du_total/du_arguments_tests.rs`,
`src/du_total/size_text_tests.rs`,
`src/du_total/mount_points_tests.rs`,
`src/du_total/filesystem_walk_tests.rs` and `tests/du_total.rs`.

### Which size a reader gets

The answer is the file system's used bytes from `statvfs`:
`(f_blocks - f_bfree) * f_frsize`,
the same figure `df` shows in its Used column.
That can differ from the sum a walk produces.
Measured on 2026-12-16 in a container on a small `tmpfs`:

- with a one-megabyte file,
  `du -s -B1` walked 1,048,576 bytes and `df -B1 --output=used` reported 1,048,576 bytes;
- after a second one-megabyte file was written and unlinked while a descriptor still held it open,
  the walk still reported 1,048,576 bytes while the file system's used count reported 2,097,152 bytes;
- after that descriptor closed,
  both reported 1,048,576 bytes again.

Compression and blocks shared between copies are other reasons the two counts can differ on a file system that has
them.
The full measurement,
the container check and the GNU `du` size-text capture behind the formatter are in
[`doc/du-total-from-the-filesystem.md`](doc/du-total-from-the-filesystem.md).
The container check mounts a small file system of its own,
checks the root answer against `df`,
checks a folder holding that root below it against the walked remainder plus the file system's used bytes,
checks a plain folder's output against the real `du` byte for byte,
and checks the unlinked-open-file difference above.

## A walk that is only slow

A slow walk that prints nothing until it ends (a `du -sh` of a folder that is neither a file system of its own nor holds one,
or another tool's large walk) is not cut by this crate.
The owner decided on 2026-12-16 that a protection prefers to allow when it would keep something useful out.
A bound on silence was weighed against the feeds of runs that did end and was not built:

The feeds under `~/temp/agent/pi-runs/*/feed.jsonl` present at 2026-12-16T17:43:22-05:00 numbered 520,
490 of them for runs with a `summary.json`.
Reading only the record kind,
the tool,
the first word of the command,
and the duration from `tool_start` to `tool_end`,
found 81,051 closed tool calls,
of which 14,993 were searches whose command word was one of the shadowed search tools.
Among those that ended,
the slowest completed walks were `du` at 1,445,345 ms (24.1 minutes),
`grep` at 603,823 ms (10.1 minutes),
`find` at 534,992 ms (8.9 minutes),
and `rg` at 422,920 ms (7.0 minutes).
The longest `grep` call in the feeds,
20,047,368 ms (334.1 minutes),
is the issue 6999 incident ended by hand.
A bound that lies far beyond the slowest honest walk of 24 minutes would have to be hours,
which would not have ended the 30-minute `du` incident;
a bound near 30 minutes is only 1.25 times the slowest honest walk and would cut honest work.
So no bound can be told apart from honest work from these numbers,
and this crate builds none.

## When a start fails

The real tool is started with `execve` itself,
never through `execvp`.
`execvp` answers a file the kernel refuses (`ENOEXEC`) by running `/bin/sh` on it,
and a compiled program is started through a descriptor that is closed on exec,
so that shell found `/proc/self/fd/3` closed and printed
`/bin/sh: /proc/self/fd/3: No such file or directory` with status 127:
a message naming no tool,
in place of this crate's parts.
`execve` makes no such retry,
so the kernel's own answer reaches the parts below
(issue 6773).

A start this crate cannot make prints three parts on standard error
and ends with status 126,
each part on a line of its own,
in that order:

```text
search-shadow: could not start `rg` at /usr/bin/rg: <the system's own words>
search-shadow: what to do: <what to check>
search-shadow: exit status: <what the number means>
```

A fault this crate has no sentence for prints two of those parts,
the cause and the status,
with no part naming a repair,
so a start it cannot make prints two parts or three.

The shape and the words of these three parts were borrowed from `pnpm-shadow`'s
for the same event when this crate's were written
(`package/pnpm-shadow/cli/src/refused_start.rs`,
`the_message`).
This page says what this crate prints and no more:
a sentence about another shadow's output has no check behind it here,
and the two such sentences this page carried were found false within hours of the read that accepted them
(`doc/second-pass-read-of-0.2.3-alpha.8-of-2026-12-07.md`,
M-1 and M-2),
so both are gone.
Each shadow of this repository says what it prints in its own README:
`package/pnpm-shadow/cli/README.md`,
`package/cargo-shadow/cli/README.md`,
`package/chromapm/cli/README.md`.
A control reads this page,
every file under `src/` and `tests/` with its own file excepted,
and every Markdown page under `doc/` but the dated second-pass reads,
which quote the sentences they found,
and fails where the name of a sibling shadow is followed by a word for printing or saying,
with punctuation,
backticks and a line break between them skipped
(`tests/no_document_of_this_crate_says_what_a_sibling_shadow_prints.rs`,
which holds the list of those words,
the pages it reads and the dated reads it leaves out).
A passage worded another way passes it,
so the control catches the usual wording and the rule itself is the writer's to keep.
The parts are built in `src/refused_start.rs`
and written by one function that gives each part its own line end,
so a line break inside a part (one a path or the system's own words holds)
is shown as `\n` or `\r` and never ends that part's line.

The first name is the tool the person typed,
which is the name the shadow was started under.
The path is the program the PATH lookup chose,
never the path the kernel was given:
that one is the link in the start's own folder when this machine gave the start a folder of this account's own,
and `/proc/self/fd/<n>` when it did not.
The second part is the sentence for that cause,
chosen from the causes this crate can tell apart:

- The program is gone.
  The `stat` of its path at that moment answers that no file exists there,
  so something moved it between the lookup and the start,
  and that part says so and asks for the command again.
- The program is there and its interpreter or loader is missing.
  The second part names that file:
  the program after `#!` on a script's first line,
  or the dynamic linker a compiled program's own file points at.
  A program the shadow may not read is the one case its bytes cannot name (issue 6781).
- The caller may not execute the program.
  The lookup passes such a candidate over and runs the tool behind it (see "Which program runs"),
  so this part comes from a file whose rights changed between that answer and the start.
  It names the execute bit to add,
  the folders on the way to search,
  and a `noexec` mount,
  which refuses every program on it.
- The kernel refuses the file.
  The second part says which shape its first bytes show:
  the ELF magic (cut short,
  damaged,
  or built for another processor),
  a `#!` line the kernel will not take,
  or neither.
- The chosen file turned out to be a shadow.
  The second part names the shadow and says to put the real tool first on PATH.

The third part is `pnpm-shadow`'s sentence for the same event,
as it stood when this crate's was written,
with this shadow's name in its label and the typed tool's name in the sentence
(`package/pnpm-shadow/cli/README.md`,
section "The three parts of a refused start").
It says that the command reports `126`,
the shell convention for a program that was found and could not be started,
rather than a status of the tool's own,
and that nothing of the tool ran,
so a person who meets the number in a shell reads what it means.
A fault no sentence knows keeps the system's own words and claims no cause,
so it prints two parts,
the cause and the status,
with no part naming a repair.
A start that reaches a program the shell then refuses is not a refused start:
a script whose mode has no read bit for you is started by the kernel through its own interpreter,
that interpreter cannot read the file either,
and its message stands,
because this crate may not read the file to see that it is a script.

## Version and help

A shadow is invisible by default,
so `rg --version` would print only ripgrep's version.
When the whole argument list is exactly one version flag or one help flag of the tool,
the shadow runs the real tool as a child (not by replacing itself),
waits,
and then adds text on standard error after the real tool's own messages.
A shadow that a script of the family reached adds nothing there:
the text comes from the shadow of the name you typed,
so one run adds one line or one section.
The real tool's standard output is untouched,
byte for byte the tool's own,
and its exit status is passed through:
`ugrep --help` still exits 2,
and a tool ended by a signal gives the shell's `128 + signal`.
The text is added whatever the status,
and the policies run first,
so a refused run prints only the refusal.

The version flag adds one line on standard error,
in the style of `hub` after git's own version line:

```text
# search-shadow standard error, after the real ripgrep's own messages
search-shadow 0.2.0, shadowing rg at /usr/bin/rg
```

The path is the real binary found on PATH (made absolute,
symlinks not resolved),
the one `command -v` would show without the shadow.
The help flag adds on standard error a blank line,
the same header line,
and a short section that says the help above is the real tool's own
and what the shadow adds for that tool:

- `rg`:
  the `rg -r` refusal,
  the piped-input refusal and the wide-walk refusal.
- `grep`:
  the wide recursive refusal.
- `egrep` / `fgrep`:
  the wide recursive refusal,
  and that the real script's last line runs `grep`,
  so the search goes through this shadow's `grep`.
- `find` / `bfs`:
  the `-maxdepth` refusal.
- Every other tool:
  "never refuses a run".

Every section also names the output cap:
its 8,388,608 bytes and the status `124` a capped run ends with.
That line belongs to the shadow rather than to one tool,
so every section carries it,
except `ncdu`'s:
that one says `ncdu` is never capped,
because a `ncdu` export cut at a byte count is not a valid export.

Only a lone flag counts.
`rg --version foo`,
`rg --no-config --help` and every other argument list pass through untouched.
That keeps flags that mean something else from being taken for a request.
The flags are read off each real tool's own command line:

- `rg` / `fd` / `fdfind` / `ag` / `tokei`:
  version `--version` or `-V`;
  help `--help` or `-h`.
- `ncdu`:
  version `--version` or `-V`;
  help `--help` or `-h` or `-?`.
- `grep` / `egrep` / `fgrep`:
  version `--version` or `-V`;
  help `--help` (`-h` means no file names).
- `ugrep` / `ug`:
  version `--version` or `-V`;
  help `--help` or `-?` (`-h` means no file names).
- `find` / `bfs`:
  version `--version` or `-version`;
  help `--help` or `-help`.
- `ack` / `tree` / `cloc`:
  version `--version`;
  help `--help`.
- `du`:
  version `--version` or `-V`;
  help `--help`.
  Ubuntu 26.04's `du` is the uutils one,
  which prints its version for `-V`;
  GNU `du` rejects `-V`,
  and the added line then only names the shadow.

`-h` is not a help flag for `ack`,
`tree`,
`du` or `cloc`:
it means no file names for `ack`,
human-readable sizes for `tree` and `du`,
and an ambiguous option for `cloc`.

`search-shadow --version` prints `search-shadow <version>, a shadow of <every shadowed tool>`,
and `search-shadow --help` opens by saying it is a shadow and not a tool of its own.

## Use

```bash
# Link every shadowed tool whose real binary is on PATH, then put the directory first on PATH.
search-shadow link .cache/search-shadow-bin
```

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/search-shadow/cli/asset/readme/link-tools.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/link-tools-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/link-tools-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/link-tools-still-light.svg">
<img src="asset/readme/link-tools-animated-light.svg" width="984" height="376" alt="Terminal recording: search-shadow links the installed tools into .cache/search-shadow-bin, then a shadowed grep prints its shadow version line and finds needle in project/app/notes.txt.">
</picture>
</a>

The recording's container carries GNU `grep`,
`find` and `du`,
plus `rg`,
so `link` links those tools and lists the rest as skipped.
Its staged copy of `search-shadow` sits at `/recording/input/bin/search-shadow`,
so the links name that path.
The command `grep --version > /dev/null` discards GNU grep's version text
and leaves the shadow's line alone on standard error.

`link` links a name only when a real tool of that name is found on PATH,
where a candidate that carries the identity text is not counted (see "Never starts a shadow"),
repairs a link whose program an upgrade removed,
removes a shadow link whose real tool has gone,
and reports what it linked,
repaired,
removed,
skipped,
and left alone.
It deletes or replaces only its own links:
one that resolves to this program,
one whose spelled target is a file named `search-shadow`,
and one that leads to a shadow.
The middle one is how a link a release before `0.2.3-alpha.1` wrote is taken over,
because that release's link names `<version folder>/search-shadow`
and its program carries no identity text to recognize.
A link whose target is another program is left where it is.
An entry of a shadowed name that is anything else
(a regular file,
a directory,
a link to another program) stays where it is,
and the run names it on standard error,
so pointing `link` at a directory you also use for other things (`~/.local/bin`) cannot destroy a file there.
Run it again after installing or removing a tool.

The directory argument is taken as the bytes the shell passed,
all the way to the file-system calls.
An argument whose bytes are not valid UTF-8 is therefore used as it is,
never replaced by a text form of it,
and no directory of a different name is ever made or filled.
On a file system that refuses such a name the run says which directory it could not use and ends with status 1;
this development machine's ZFS answers `EILSEQ` for a name that is not valid UTF-8,
so here the run is that refusal.
The line names the argument's own bytes with each byte that is not valid UTF-8 written as `\xHH` inside quotes,
for example `could not link into "~/bin\xFF": Invalid or incomplete multibyte or wide character`.
The same form names a link,
a repaired link,
a removed link or an entry left alone whose name holds such a byte,
so a line never shows the replacement character that a text conversion would invent.

### What a link names

An installed copy links through `current/search-shadow`.
A standalone copy links to its own executable.
If another install moves `current` before the running copy writes its links,
the older copy first checks both versions' install links,
the replacement's execute permission and its embedded package name.
A different program or a private copy beside the releases cannot redirect the link this way.

If the older version has already disappeared and its running copy cannot find a usable target,
`link` exits 1 and leaves the directory alone.
Run `current/search-shadow link` from the tool's installation folder with the original destination path.

The toolchain keeps `current` beside the version folders and points it at the newest one,
and each version folder holds a `search-shadow` link of its own,
so `current/search-shadow` names this program whichever version `current` names.
A version folder's name carries the version,
and every install deletes the folders that came before it,
so a link naming one of those paths dangles at the next upgrade,
in every checkout but the one whose install ran.
A search through a dangling link starts no program at all:
the shell falls through to the next entry on PATH
and runs that tool unshadowed,
at the caller's disk priority,
with none of the refusals (issue 6772).

### After an install or an upgrade

`pants --no-pantsd run //:chromapm.install` installs the release archive of the locked version,
and its postinstall runs `search-shadow link .cache/search-shadow-bin` in the checkout that ran it,
so that checkout's links are made or repaired by the install itself.
Every other checkout keeps its own link folder,
and nothing in it runs on its own.
Run `search-shadow link .cache/search-shadow-bin` in each of them after an upgrade.

A link an older release wrote names the version folder that release sat in.
The next `link` in that folder rewrites it and reports it as repaired,
naming the path the link used to name and the path it names now;
a link whose target is another program is left where it is.

### Check repaired links after an upgrade at 2026-12-12T20:56:04+00:00

Codex checked the one-time repair for [issue 6772](https://github.com/Aquaticats/Monochromatic/issues/6772).
The check is unapproved.
A disposable checkout started with broken `0.2.3-alpha.2` links.
The published `0.2.3-alpha.11` repaired them.
After switching `current` to another copy and moving the previous version away,
`rg --version` named the shadow and a literal search returned the expected line.
The version line distinguishes a shadowed search from a direct start of the same `rg`.

The same command repaired 96 dangling links in 12 worktrees.
Codex verified the version line and a real search in each.
A separate inventory of all 29 registered worktrees found 167 links to `current/search-shadow`,
including 71 unchanged links.
Eight worktrees had no search link directory and gained none.
The installer still updates only its own checkout.

### Compare two published versions at 2026-12-13T02:06:56+00:00

Codex checked the x86-64 Linux releases in a disposable installation with a separate home.
The older archive matched GitHub's digest and build attestation.
The newer archive matched the repository lock and its executable matched the installed one.
This check awaits owner review.

With only `/usr/bin` on `PATH`,
`0.2.3-alpha.10` linked seven names.
Adding the directory with the installed `tokei` made eight.
Codex changed `current` to `0.2.3-alpha.11` and moved the older version out of the installation.
All eight existing links resolved to the new program without another `link` run.
Both `rg --version` and `tokei --version` named the new shadow,
and `rg --fixed-strings needle sample` printed just the matching line.

A separate `rg` link that named the old version folder fell through to bare ripgrep 16.0.0.
The new release repaired that link,
named both paths and restored the version line that identifies the shadow.

### Install from the repository plan

In this repository it is installed by `chromapm` from the toolchain plan
(entry `cargo:monochromatic-search-shadow` in `chromapm.plan.jsonc`):
`pants --no-pantsd run //:chromapm.install` downloads the release archive of the locked version,
checks its `sha256` against the lock,
and unpacks it into a folder named for the version,
with a `current` link beside it;
in an agent shell,
chromapm's shell hook puts `.cache/search-shadow-bin` first on `PATH`,
ahead of `.cache/chromapm-bin`,
which holds the locked ripgrep.

## Exit codes

- `2`:
  the policy refused the walk (or a bad `search-shadow` command line).
- `2` also:
  a shadow started this one as the real tool under the same name,
  or a chain of starts has made as many shadow starts as one chain of starts may
  (the arrival stop in "Never starts a shadow").
- `124`:
  the cap stopped the real tool after one of its streams printed past 8,388,608 bytes,
  and the line on standard error says which stream passed.
  It is `124` whether the killed tool was reported gone or not;
  the line about a tool that did not go says which.
  It is a status and not a signal because the shadow is what ended the tool,
  and no signal of the caller's ended the run.
- No code at all:
  a signal the caller sent ended the run,
  and the shadow ends by that signal as the real tool does,
  so a parent that reads `WIFSIGNALED` (a shell,
  Python's `subprocess`,
  Node's `child_process`) sees what it sees without the shadow.
- `1`:
  the real tool's output could not be written (a full disk,
  an input/output error),
  and the tool itself reported success.
  A tool that failed on its own keeps its own code instead.
- `126`:
  the real tool was found but could not be started
  (or,
  checked while open,
  turned out to be a shadow),
  and the last part the shadow prints says what that number means
  (see "When a start fails").
- `127`:
  no real tool on PATH.
- Anything else:
  the real tool's own exit code.

## Checks

```bash
pants --no-pantsd run //package/search-shadow/cli:format.rust
pants --no-pantsd export-codegen //package/search-shadow/cli:lint
pants --no-pantsd export-codegen //package/search-shadow/cli:lint.clippy
pants --no-pantsd export-codegen //package/search-shadow/cli:test
# Installs the tools this host lacks inside a podman container (no network at run time, 2 GiB, 2 CPUs, the lowest
# disk weight: --blkio-weight=10 and --cgroup-conf=io.weight=10) and checks what the links and the shim do there:
# every shadowed name but fdfind is linked, a lone --version prints the real tool's output on standard output and
# exactly one last line on standard error, and leaves its stdout and exit code alone, a shadowed grep and a shadowed
# find run at best-effort level 7, at a
# repository root each refusal exits 2 while the tools that are only throttled are not refused, and a small mounted file
# system answers a summarized du total from statvfs while a folder holding it adds the walked remainder.
pants --no-pantsd export-codegen //package/search-shadow/cli:test.container
```

The container checks keep `grep` and `find` waiting on an open pipe while reading their disk priority.
They verify both the command line and the file running under the observed PID.
A failed lookup names the expected program and command.
The [process checks](doc/start-names/README.md) include the route for checking an installed binary.

`format:rust` lays the crate's Rust out as the root `rustfmt.toml` says,
and `pants --no-pantsd run //package/search-shadow/cli:format.rust -- --check` prints every file it would rewrite,
changing nothing.
As of d7575e6a7c the crate's Rust is laid out by it:
that commit holds the formatter's output for 40 files and 231 hunks.
The check above exits 0 on it.
The reformat was issue 6877's round,
which changed no line by hand.
What the check printed before it is kept,
at `doc/planning/the-format-task-in-each-shadow-crate-and-what-its-check-prints.md`.

### No test reads or writes a folder of the account's own

Every folder this crate keeps something in is computed from the process environment,
and in a test process those variables name the person's own folders,
so no test of this crate may let it resolve one (issue 6873).
A test hands its own folders in instead,
and a test that reaches such a resolution without doing so fails with a sentence naming both calls:

- a start's folder:
  `use_root_for_test(Some(RootChoice::Use(folder)))` names the folder a start's name is made in,
  and `Some(RootChoice::Unavailable)` asks for a machine that gives none
  (`src/shadow_identity/start_name_directory.rs`).

## Owner answers of 2026-11-10

- Asked whether an unbounded `rg` over a large tree that is not a repository (issue 3474) should be limited too,
  the owner answered at 2026-11-10T08:23:02-05:00:
  "Cap its output (Recommended)".
  So the shadow caps the real tool's own output,
  rather than treating known scratch roots as a repository root:
  what it caps,
  how,
  what it costs and what it does not do are in "The output cap".
- Asked whether `SEARCH_SHADOW_ALLOW_WIDE=1` should lift the refusal of `rg` with a piped standard input and
  a named path,
  the owner answered at 2026-11-10T08:23:02-05:00:
  "Keep no override".
  So the refusal stands whatever that variable says.
