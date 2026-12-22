# pnpm-shadow

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Shadows `pnpm`.
Before a pnpm command that resolves or changes dependencies,
or that writes a `package.json`,
it checks the `package.json` files of the workspace that pnpm acts on,
warns on standard error about every dependency version that is not `catalog:`,
`catalog:<name>` or `workspace:*`,
then runs the real `pnpm` with the arguments untouched.
Every other command goes straight to pnpm.
It never blocks pnpm.

Why it exists:
pnpm's `catalogMode: strict` does not reject a literal version such as `"zod": "^4.6.7"` in a manifest,
so such a manifest installs with no warning.
The commit policy `mono/catalog-specifiers` in cli-git and the workflow `.github/workflows/catalog-specifiers.yml` refuse it
at commit time and in CI;
Note 2026-12-06T15:40:00-05:00:
the workflow was deleted this day,
and the `catalog-specifiers` check of `.github/workflows/push-checks.yml` refuses it in CI now,
when a manifest,
its settings file,
the toolchain lock,
its installer files or the workflow changed,
and once a day;
this shadow is the advice a person sees at the moment they run pnpm,
before a commit exists.
All three use the one rule in the `monochromatic-catalog-specifier` crate,
so they cannot disagree about what is allowed.

## What it does

The recordings link the built `pnpm-shadow` binary at `~/bin/pnpm`,
as [Modes](#modes) describes,
and put a stand-in `pnpm` behind it on `PATH`;
the stand-in's answers are sample data.

A `pnpm install` in a workspace whose manifest names a literal version warns on standard error,
then runs pnpm with the arguments unchanged:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pnpm-shadow/cli/asset/readme/warn-before-install.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/warn-before-install-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/warn-before-install-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/warn-before-install-still-light.svg">
<img src="asset/readme/warn-before-install-animated-light.svg" width="1124" height="640" alt="Terminal recording: pnpm-shadow shows the workspace manifest with a literal zod version, warns on stderr that it is not catalog:, and then runs pnpm install unchanged through a labelled stand-in.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Manifests that use `catalog:` and `workspace:*` pass without a warning:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pnpm-shadow/cli/asset/readme/clean-workspace-stays-silent.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/clean-workspace-stays-silent-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/clean-workspace-stays-silent-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/clean-workspace-stays-silent-still-light.svg">
<img src="asset/readme/clean-workspace-stays-silent-animated-light.svg" width="1124" height="508" alt="Terminal recording: pnpm-shadow shows manifests that use catalog: and workspace:*, then runs pnpm install through a labelled stand-in with no warning.">
</picture>
</a>

A command that neither resolves nor changes dependencies,
such as `pnpm run`,
goes straight to pnpm with no scan;
a lone `pnpm --version` ends with the wrapper's own line on standard error:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/pnpm-shadow/cli/asset/readme/other-commands-go-straight-to-pnpm.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/other-commands-go-straight-to-pnpm-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/other-commands-go-straight-to-pnpm-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/other-commands-go-straight-to-pnpm-still-light.svg">
<img src="asset/readme/other-commands-go-straight-to-pnpm-animated-light.svg" width="1124" height="508" alt="Terminal recording: pnpm-shadow shows a manifest with a literal version, runs pnpm run build with no warning, and prints its version line after pnpm --version.">
</picture>
</a>

## The C library the Linux archive needs

The two GNU Linux archives of this tool (`linux-x64` and `linux-arm64`)
are built on the Ubuntu 24.04 runners of its release job,
so they are linked against glibc 2.39 and start on a host with glibc 2.39 or newer
(`doc/decision/container-base-distro.md`,
section "Shipped release binaries keep their glibc floor",
which records `ldd --version` in `docker.io/library/ubuntu:24.04` printing glibc 2.39).

On Alpine and other musl systems,
use the static `musl` archives for `linux-x64-musl` and `linux-arm64-musl`.
The first release with both static archives is `0.1.3-alpha.10`.
Older versions ship GNU archives only.
If your lock selects one of those versions,
run `chromapm update cargo:monochromatic-pnpm-shadow` before installing.
See [the published versions and checks](../../../doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md).

## Modes

- Started as `pnpm` (a link to the binary,
  such as one in a directory that comes first on `PATH`),
  it is the shadow described above.
- Started under any other name,
  such as `pnpm-shadow`,
  it answers only `--help` and `--version`.
  The artifact is deliberately not named `pnpm`,
  so a `target/release/pnpm` or a tool `bin/pnpm` never shadows pnpm by accident.
  This crate does not link itself as `pnpm`;
  linking it is a toolchain-plan change that is not made here.

## When it warns

The user's rule is that the warning appears only where it makes sense:
when pnpm is about to resolve or change dependencies from `package.json`,
or to write one.
The command word is the first word that is not an option or an option's value,
looking through one `recursive` word.
These commands warn
(read from `pnpm --help` of pnpm 12.29.0,
aliases included):
`add`,
`install` (`i`),
`install-test` (`it`),
`update` (`up`,
`upgrade`),
`remove` (`rm`,
`uninstall`,
`un`,
`uni`),
`dedupe`,
`import`,
`link` (`ln`),
`unlink` (`dislink`),
`ci` (`clean-install`,
`ic`,
`install-clean`),
and `pipeline`,
whose first step is a frozen install.

These three write a `package.json` without resolving the versions it names,
so the warning comes at the moment of the edit,
before a commit exists for the catalog policy to refuse
(the owner chose them on `2026-12-11T11:27:44-05:00`,
`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`):
`pkg`,
`set-script` (`ss`),
and `patch-commit`,
which records the patch it generated in the manifest.
A command that writes a manifest and is not named there stays without a scan,
`patch-remove` and `version` among them,
until the owner names it and it joins `MANIFEST_EDITING_VERBS`.

- Any other command,
  such as `run`,
  `list`,
  `root`,
  `exec`,
  `dlx`,
  `test`,
  `fetch` or `prune`,
  does no scan at all.
- A help or version word before a literal `--` (`--help`,
  `-h`,
  `--version`,
  `-v`) cancels the warning:
  `pnpm install --help` installs nothing.
- Everything after a literal `--` belongs to a script and is never read.
- An option that takes a value (`--dir`,
  `-C`,
  `--filter`,
  `-F`,
  `--registry` and the others listed in `src/verb.rs`) consumes the next word,
  so `pnpm --filter install list` is a `list`.
  A pnpm option that takes a value and is missing from that list would make the next word look like the command;
  the effect is a missed warning,
  never a wrong one,
  and the fix is one line in `VALUE_OPTIONS`.

## What it checks

- The workspace is found like pnpm finds it:
  the nearest directory,
  starting at pnpm's working directory and going up,
  that holds `pnpm-workspace.yaml`.
  By default the scan starts where you ran the command.
  `pnpm --dir ../app install` and `pnpm pkg get name -C ../app` start it in `../app` instead.
  A link is resolved before walking up.
  The shadow leaves the caller's directory and all arguments unchanged.
  A missing,
  repeated or unusable directory leaves the diagnostic to pnpm.
  The workspace file is read for its top-level `storeDir:` setting only;
  no other YAML key is read.
  With no such directory the shadow says nothing,
  sets no store variable and pnpm runs.
- The tree under the workspace root is walked in parallel with the `ignore` crate,
  which honors `.gitignore`,
  even when the workspace is not a git checkout.
  `.git` and `node_modules` are never entered,
  dot-directories are,
  and the user's global ignore file is not read,
  so two people see the same tree.
  Symbolic links are not followed.
  An ignore file is read only when it is a regular file;
  a named pipe or another special file there becomes a note and never waits for a writer.
- Every `package.json` is read and checked by `monochromatic-catalog-specifier`.
  The rule is in that crate's README:
  `dependencies`,
  `devDependencies` and `optionalDependencies` accept `catalog:`,
  `catalog:<name>` or exactly `workspace:*`;
  `peerDependencies` accept `*`,
  `catalog:` or `catalog:<name>`.
- A tracked `package.json5`,
  `package.yaml` or `package.yml` is reported by file name and never read.
- A file or directory that cannot be read becomes a note in the same report,
  never a failure.

## What it prints

One block on standard error,
only when there is something to say:
a first line with the count and the workspace root,
one `warning:` line per finding or note,
and a closing line that states the rule and explains that the warning is advisory.
If pnpm starts,
it receives the original arguments and returns its own exit status.
See [what happens when pnpm cannot start](doc/the-warning-says-what-happens-when-pnpm-cannot-start.md).
The warning lines never name the wrapper:
the wrapper names itself in exactly two places,
after `pnpm --version` or `pnpm -v` (one line on standard error:
`pnpm-shadow <version>, shadowing pnpm at <path of the real pnpm>`) and after `pnpm --help`,
`pnpm -h` or `pnpm help` (a blank line and a short section on standard error with the same line).
Both appear only when the command line is exactly that one word and pnpm succeeded,
and standard output stays byte for byte what pnpm printed,
so `pnpm install --help` prints exactly what pnpm printed.
The same three failures name the wrapper because they are the wrapper's own:
no real pnpm found,
`PATH` not set at all,
and pnpm could not be started.
The first of the three also names every entry it passed over and why (see "The line when no real pnpm is found").
There is no switch to turn the warning off:
the way to silence it is to fix the manifests it names.

## The name the started program shows

A compiled program with no launcher record is started the way every shadow of this family starts one
(a script,
or a program this account may run but not read,
is started by its own path,
with no start folder and no link):
through a symbolic link whose own name is the tool's name,
in a folder made for that one start,
pointing at the open descriptor of the file that was checked.
The kernel names a process after the last segment of the path as written,
so the process is called `pnpm` there (`/proc/<pid>/comm`),
`pgrep pnpm`,
`pkill pnpm` and `killall pnpm` find it,
and a process list shows its name;
the link still opens the checked file,
so the program that runs is the one that was checked.
`argv[0]` is the tool's own name,
`pnpm`,
whatever path the caller typed,
so the program's own messages name it as a person who typed `pnpm` sees it,
and not by the path the lookup found (issue 6779).

A machine that gives the start no folder this account may write in falls back to the descriptor path itself,
which runs the same file and shows the descriptor's number as the name;
the process is then found by its command line
(`pgrep --full --exact "pnpm <the arguments>"`).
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
and the doc of `open_start_folder` in `src/shadow_identity/start_name_directory.rs` says why the open does not refuse it.

What the route gives up against the release before it:
the link is a name in a folder this account owns,
so a process running as the same account could replace it in the instant between its creation and the start.
That instant was measured at 191 to 299 microseconds for a start that replaces the shadow's own process and
324 to 491 microseconds for one that starts the tool as a child,
ten rounds for each under a tracer,
which stops the traced process at every call and so makes each reading longer than it is
(`package/search-shadow/cli/doc/start-names/start-folder-life-arms.txt`).
That release started the tool through `/proc/self/fd/<n>` itself,
which no name can change.
Against another account the route gives up nothing:
a folder that is not this account's own is never used.
The lanes,
the kernels and the cost are measured in `package/search-shadow/cli/doc/start-names/` and explained in
`doc/troubleshooting/a-process-is-named-after-the-last-segment-of-the-path-its-start-was-given.md`;
the code is `src/shadow_identity/start_name_directory.rs`,
one of the nine files this crate carries byte for byte with the other two shadows.

## How it hands over

For every command line except a lone version or help word,
the shadow replaces itself with pnpm (`execve`,
the kernel's own call,
so a file the kernel will not start is refused instead of run by a shell):
no wrapper process stays resident,
and pnpm's exit status and signals are pnpm's own.
For a lone version or help word it waits for pnpm,
because the notice follows pnpm's text.

### What the real `pnpm` receives

The arguments reach pnpm as the caller gave them,
and so does the environment:
the shadow adds two shadow-guard variables at every start and removes nothing else.
When the workspace's `pnpm-workspace.yaml` has a `storeDir:` setting,
the shadow also sets `PNPM_CONFIG_STORE_DIR` to that setting with `${HOME}` replaced by the
canonical spelling of the existing home directory,
overriding an inherited value for the real pnpm (and every shadow between it and the caller).
Canonicalizing only home works before the store exists on a fresh clone,
and keeps pnpm's relative workspace links valid when the home directory is reached through a
symbolic link (`doc/troubleshooting/pnpm-symlinked-store-path.md`).
A workspace with no `storeDir:` setting leaves the variable untouched.
Measured 2026-12-10T13:07:22-05:00 against the release binary built from this branch,
before the store-directory variable was added,
for the two shadow-guard variables:
in a folder of the round's own with a `HOME`,
a `PATH` and an `XDG_RUNTIME_DIR` of its own,
with a stand-in `pnpm` that printed its `argv[0]`,
both variables,
and the whole environment it was given,
and then started a child of its own that printed the same again,
run once through a link named `pnpm` to the shadow,
and once with no shadow in front:

```text
$ PATH=<the shadow's folder>:<the stand-in's folder>:/usr/bin:/bin pnpm list --depth 0
argv[0]=pnpm
PNPM_SHADOW_GUARD<<EOT
e
446603
1
<the resolved stand-in>
<the shadow's own resolved program>
EOT
MONOCHROMATIC_SHADOW_STARTED_BY<<EOT
exec 446603 10818324 monochromatic-pnpm-shadow 0.1.3-alpha.7 hop=1 tool=pnpm
EOT
```

`PNPM_SHADOW_GUARD` is written by the start itself (`guard.rs`,
set at both starts (`src/shim.rs` and `src/shim/running_as_a_child.rs`),
the exec and the waiting child),
one field per line:

- the mode word,
  `e` when the shadow replaces its own process with pnpm,
  which is every command line except a lone version or help word,
  and `s` when it runs pnpm as a child and waits,
  which is that one case;
- the process number of the shadow that wrote it;
- the hop count,
  how many shadow starts this chain of starts has made,
  this one included,
  so `1` at the first shadow;
- the resolved path of the candidate this start chose,
  then the shadow's own resolved program,
  one per line:
  the next shadow in the chain skips every path on that list,
  and the eight-hop limit is in "Launchers and the loop guard".

`MONOCHROMATIC_SHADOW_STARTED_BY` is written at every start by `mark_start`
(`src/shadow_identity/arrival_marker.rs`),
as one line of words:

- the mode word `exec` or `spawn`,
  the same two starts as the guard's `e` and `s`;
- the process number of the shadow that wrote it;
- its birth identity,
  the start time in clock ticks since boot read from `/proc/<pid>/stat`,
  which tells a reused process number apart;
- the identity text of the starting shadow,
  `monochromatic-pnpm-shadow <version>`;
- `hop=<how many shadow starts this chain of starts has made>`,
  and `tool=pnpm`,
  the name of the tool this start looked up.

A shadow that finds the marker decides on those fields,
and section "Never starts a shadow" says what each state stops.

Every child of the real pnpm inherits both variables,
so a script that pnpm runs and that calls `pnpm` again carries them too.
The shadow honours `PNPM_SHADOW_GUARD` only in the process it was written for,
so the guard changes nothing in such a child,
and the count in the marker is what ends a ring that child can make.
Measured in the same fixture:
the stand-in's own child held both values unchanged,
and its environment held exactly the names of the direct control plus these two,
with none removed.

For a compiled `pnpm`,
`argv[0]` is `pnpm`,
the tool's own name,
and never the path the search found the program at.
`Vetted::command` sets that name on every start it builds
(`src/shadow_identity/vetted_program.rs`),
whether the kernel is given the start's link named `pnpm`,
whose route is in "The name the started program shows",
or the program's own path,
which is what a file this account may run but not read is started by.
That is a difference a program can see:
the measured control that started the same stand-in by its absolute path read that path as `argv[0]`,
while the control that found it on `PATH` from a shell read `pnpm`,
as the shadowed start did.

A `pnpm` that is a script is the other case:
the kernel runs the interpreter its first line names,
and gives it the script's own path and then the words the caller gave after it,
so the script reads that path where a compiled program reads `pnpm`,
and the `argv[0]` the shadow set is not passed on.
Measured in the same fixture:
the script read the path the search found it under,
the same path the direct control read.

## Exit codes

- pnpm's own exit code,
  or the signal that killed pnpm (after `exec`,
  the caller sees pnpm's death itself);
  in the waiting case `128` plus the signal number.
- `127`:
  no real `pnpm` found on `PATH`,
  or `PATH` is not set at all;
  one line on standard error says which of the two it was,
  and a `PATH` that was read is followed by one line per entry the search passed over (see below).
- `126`:
  the real `pnpm` was found but could not be started
  (or,
  checked while open,
  turned out to be a shadow).
  A `pnpm` file whose bytes are no program the kernel recognises
  and whose first line names no interpreter,
  such as an empty file of mode `0755`,
  is refused that way on every verb and flag:
  the kernel's own `Exec format error` (`ENOEXEC`) is kept rather than handed to `/bin/sh`,
  so `pnpm list` and `pnpm --version` print the same three parts and end `126`
  (issue 6759).
  Every refused start prints three parts on standard error:
  `pnpm-shadow: could not start <the program>: <what happened>`,
  `pnpm-shadow: what to do: <the repair true of that state>`,
  and `pnpm-shadow: exit status: <what this number means>`,
  which says that the command reports `126` rather than an exit status of pnpm's own,
  and that nothing of pnpm ran
  (see "The three parts of a refused start").
  The loop guard's cap ends a run with the same status,
  and prints the same `pnpm-shadow: exit status: ...` part after its own line
  (see "Launchers and the loop guard").
- `2`:
  this shadow was started by a shadow,
  under its own name,
  at the eighth shadow start of one chain of starts,
  or by a release whose marker names no tool,
  so it stops before running anything.
  A candidate whose identity cannot be read is one way to reach it;
  section "Never starts a shadow" says what a person does about that one.

The real pnpm is the first executable named `pnpm` on `PATH` that does not resolve to this binary
and that no earlier shadow instance in the same chain already picked (see "Launchers and the loop guard").

## The three parts of a refused start

A start that did not happen prints three parts on standard error,
each on its own line,
in that order:

- `pnpm-shadow: could not start <the program>: <what happened>`,
  which names the program the search chose and what the check or the kernel found;
- `pnpm-shadow: what to do: <the repair>`,
  which names the way out of the state the first part describes;
- `pnpm-shadow: exit status: <what the number means>`,
  which says that the command reports `126` rather than an exit status of pnpm's own,
  and that nothing of pnpm ran.

The shape is `chromapm`'s for the same event
(`chromapm: could not start ...` then `chromapm: what to do: ...`,
`package/chromapm/cli/src/toolchain/launcher/starting_it.rs`),
and the third part borrows its words from that same program's longer refusal
(`package/chromapm/cli/src/start_failure.rs`).
The words live in `src/refused_start.rs`,
one arm per state,
so a test can read every line a person meets.

The arms,
each by the state that reaches it:

- a program that is,
  or leads to,
  a shadow:
  put the real `pnpm` before the shadows on `PATH`,
  or remove the program on `PATH` that is or leads to a shadow.
- a program that went between the search and the check,
  or a folder on the way that went:
  the search found this path a moment ago,
  so run the command again,
  and if the line comes back,
  install the real `pnpm` again or put the folder that holds it before this one on `PATH`.
- a script whose first line names an interpreter that is not there:
  name an interpreter that is there on that line,
  or replace the file with a program this machine can run.
- a compiled program whose loader is not there:
  use a build of the program made for this machine,
  or install the loader it was built against.
- a file whose first line this shadow may not read:
  give the file a mode this account can read (`chmod u+r`),
  which lets the next line name the interpreter or loader that is missing,
  or install the real `pnpm` again,
  which writes a whole new copy of the program into place.
- a first line that could not be read for a reason of the system's own,
  such as a shortage of open files or an input/output error:
  read the system's answer above and free or repair what it names.
- a program another process holds open for writing:
  wait for that write to finish,
  which is what an install or an upgrade writing that file does,
  and `lsof` on the path names the process holding it open.
- a start this account may not make (`Permission denied`):
  check the file's own mode,
  every folder on the way to it,
  and,
  when it is a script,
  the interpreter its first line names;
  give whichever denies this account a mode that allows it (`chmod u+x` on that file when it is yours),
  and check that the file system is not mounted `noexec`,
  which refuses every program on it.
- a file the check itself may not open,
  even by path alone:
  let this account search every folder above it and read the file,
  and `ls -ld` on each names the mode that denies it.
- any other answer the system gives,
  such as a shortage of open files or an input/output error:
  read the system's answer above,
  which names what refused,
  and free or repair that before running the command again.

Measured 2026-12-06T10:03:20-05:00 against the release binary built from this branch,
in a folder of the round's own with a `HOME` and a `PATH` of its own,
with a stand-in `pnpm` the measuring process held open for writing
(`Text file busy`,
os error 26,
one of the three states issue 6755 measured):

```text
$ pnpm run task
pnpm-shadow: could not start <the stand-in>: the file is open for writing by another process, so the kernel would not start it (Text file busy (os error 26))
pnpm-shadow: what to do: wait for the write that holds it open to finish, which is what an install or an upgrade writing that file does (`lsof` on <the stand-in> names the process holding it open), then run the command again
pnpm-shadow: exit status: pnpm-shadow exits with 126, the shell convention for a program that was found but could not be started; the command you ran therefore reports 126, not an exit status of pnpm's own, and nothing of pnpm ran
$ echo $?
126
```

In the same measuring run,
with a script whose first line names an interpreter this account may not run,
the repair the second part named (`chmod u+x` on that interpreter) made the same command run the program,
at both start sites:

```text
$ pnpm run task
pnpm-shadow: could not start <the script>: this account may not run the file, or may not run or enter something it needs (Permission denied (os error 13))
pnpm-shadow: what to do: check what this account may run: the file's own mode (`ls -l` on <the script>), every folder on the way to it, and, when it is a script, the interpreter its first line names; give whichever denies this account a mode that allows it (`chmod u+x` on that file when it is yours), and check that the file system it sits on is not mounted `noexec`, which refuses every program on it; then run the command again
pnpm-shadow: exit status: pnpm-shadow exits with 126, the shell convention for a program that was found but could not be started; the command you ran therefore reports 126, not an exit status of pnpm's own, and nothing of pnpm ran
$ echo $?
126
$ chmod u+x <the interpreter>; pnpm run task
interpreter-ran <the script> run task
$ echo $?
0
```

The search normally skips another shadow on `PATH`.
On Linux the start check can still find one when a file stays open after its name disappears.
The test in `tests/what_a_refused_start_says.rs` keeps a copy open and links `pnpm` to its descriptor in `/proc`.
The search cannot resolve the original name.
The start check opens the link,
recognizes the program and refuses to run it.
Both `pnpm run task` and `pnpm --version` print the same three lines and return 126.

Unit tests in `src/refused_start_tests.rs` also cover three states that the command tests do not reproduce.

- A program disappears between the search and the start check.
- A folder on the way to the program denies access to both opens.
- The system reports an error without a specific repair,
  such as a descriptor shortage or an input/output error.

## The list of folders the search reads

`PATH` is read as operating-system text,
never as text:
the value's bytes reach the search as they are,
and the list is cut into entries by the standard library's own reading of this platform's separator
(`std::env::split_paths`).
Three shapes of that value are each a state of their own.

An entry whose bytes are not valid UTF-8 is an entry like any other.
It is looked up,
it is passed over when no folder of that name exists,
and the rest of the list is still searched.
Measured on 2026-12-01 in a folder of the round's own with a `HOME` and a `PATH` of its own,
against the release binary built from this branch:
with `PATH` = an entry ending in the bytes `0xFF 0xFE`,
then the shadow's link,
then a stand-in real pnpm,
the stand-in ran with its own output and status `0`,
where the binary built before the change printed `pnpm-shadow: no real pnpm found on PATH` and ended `127`.
This workstation's file system refuses a folder name holding those bytes,
so that entry names no folder that exists here;
the variable's bytes are the case.

`PATH` not set at all is the state a person is told about:
the shadow prints one line saying the variable is not set and ends `127`,
and it keeps no default path of its own.
A search of folders the person did not name would find a `pnpm` they did not choose.
Measured the same minute:
with the variable taken out of the environment,
the shadow printed

```text
pnpm-shadow: PATH is not set, so there is no list of folders to look for the real `pnpm` on. The shadow keeps no default path of its own; set PATH and run the command again.
```

and ended `127`,
where the binary built before the change printed the line for a missing tool,
which sent the reader to fix a variable that was not there.
A shell does not behave that way:
`env --unset=PATH /bin/sh -c 'command -v ls'` answers `/usr/bin/ls`,
so a shell falls back to a default list of its own.

An empty entry is skipped on purpose,
which is a deliberate difference from a shell.
A shell and `execvp` read an empty entry as the folder they stand in,
so a plain file named `pnpm` there would become the program that runs;
the shadow's rule would then be chosen by the folder a command was pointed at.
The one case this loses is a pnpm reachable only through the empty entry.
Measured the same minute:
with `PATH=:<stand-in folder>` and a script named `pnpm` in the folder the command stood in,
`/bin/sh -c 'pnpm list'` ran that script and the shadow ran the stand-in behind the entry.

### A candidate this account may not execute

The search asks the system whether this account may execute a candidate,
never whether any of the file's three execute bits is set
(`euidaccess` with `X_OK` in `src/lookup_skip.rs`,
which is the system's `faccessat` with `X_OK` and its "use the effective account" flag).
A mode names three classes of user,
and the kernel reads only the class the account asking belongs to:
a file of mode `0010` sets the execute bit for its group,
so a test of "any execute bit is set" accepts it where the kernel refuses it to the file's owner.
When this account may not execute the candidate,
the search passes it over and goes on to the next `pnpm` on `PATH`,
which is what a shell's own search does over the same list.
The lookup never starts a candidate to find out:
the question is asked about the file,
so no program the search is still deciding about is run.

Measured 2026-12-06T07:56:38-05:00 in a folder of the round's own with a `HOME` and a `PATH` of its own,
against the release binary built from this branch:
with `PATH` = a link named `pnpm` to that binary,
then a `pnpm` of mode `0010`,
then a stand-in for the real `pnpm`,
`pnpm run task` ran the stand-in,
printed its own line and ended `0` with nothing on standard error,
where the binary built before the change ended `126` in the same fixture
(measured 2026-12-06T07:48:42-05:00) with

```text
pnpm-shadow: could not start <the masked file>: Permission denied (os error 13)
```

The same `PATH` without the stand-in ended `127` (measured 2026-12-06T07:56:49-05:00),
and the entry it passed over is named with what stands there and what ends it:

```text
pnpm-shadow: "<the masked file>" is a file this account may not execute, although its mode holds an execute bit: run `chmod +x` on it if this account owns the file, and if that changes nothing put the real pnpm behind it on PATH
```

`chmod +x` is named because it is the repair for a file this account owns,
and the second repair is there for the two states where that `chmod` changes nothing:
a file this account does not own,
and a file on a folder whose file system records no execution at all.
The sentence says the mode holds an execute bit rather than whose bit it is,
because the system's refusal covers both states and names neither.

The answer can go stale between the question and the start,
because the system decides again when the program is started.
A start the system then refuses is reported in the three parts every refused start prints,
with status `126` (see "The three parts of a refused start"),
and `src/lookup_skip.rs` asks about the file only,
never by starting it.

The identity and loop rules still win over every entry:
a candidate that resolves to this binary,
carries the shadow identity,
or leads to a shadow through a launcher record is passed over without being started
(see "Never starts a shadow").

## The line when no real pnpm is found

A search that ends without a program prints its line and then names every entry it passed over,
one line each,
with the path as this crate shows a path and the reason in plain words a person can act on.
Measured 2026-12-01T09:19:43-05:00 in a folder of the round's own with a `HOME` and a `PATH` of its own,
against the release binary built from this branch,
the dangling link the only candidate behind the shadow's own link:

```text
$ pnpm run task
pnpm-shadow: no real pnpm found on PATH
pnpm-shadow: the search passed over 2 entries on PATH:
pnpm-shadow: "/…/bin/pnpm" is this shadow's own program, which stands on PATH so that the shadow runs at all, and it is not the real pnpm: keep it, and put the folder that holds the real pnpm on PATH behind it
pnpm-shadow: "/…/entry/pnpm" is a symbolic link that leads to no file, which an upgrade in progress leaves behind: point it at the real pnpm, or remove it and install pnpm again
pnpm-shadow: a folder that holds no `pnpm` at all is left out of this list: it holds nothing named `pnpm`
$ echo $?
127
```

The reasons come from `src/lookup_skip.rs` and their words from `src/passed_over_line.rs`:

- a direct link or launcher that reaches this shadow's own program.
  Keep this entry first and put the folder holding the real `pnpm` behind it on `PATH`.
- a symbolic link that leads to no file,
  which is what an upgrade in progress leaves behind;
- a folder,
  or a link that leads to one;
- a file with no execute bit,
  with `chmod +x` named as the repair;
- a file this account may not execute,
  although its mode holds an execute bit,
  with `chmod +x` named for an account that owns the file
  and the real `pnpm` behind it named for the case where that changes nothing;
- a socket,
  a pipe or a device,
  which no shell can run;
- a path the system itself will not describe,
  with the system's own sentence after it:
  `Too many levels of symbolic links`,
  `Permission denied`;
- an entry of `PATH` that is empty,
  which a shell reads as the folder the command stands in;
- an entry an earlier start of this shadow already picked and that came back to the shadow;
- a file that is or leads to a shadow,
  named with the identity text it carries.

A chromapm launcher has a `.launch` record beside it.
The search follows up to eight records and compares the resolved program with the running shadow.
A separate copy can report the same version and still be another program.
Only the entry that leads to the running shadow gets the advice to keep it.
A ninth record ends the search through that entry without identifying a final program.

One state stays out of the list on purpose,
and the closing line says so.
A `PATH` folder that holds no `pnpm` at all is no entry named after the tool,
and naming it would fill the line with `No such file or directory` for every ordinary entry,
which would bury the entries the person has to act on.

A search that finds the real `pnpm` prints nothing of what it walked past:
these lines appear only when the search ends without a program.
Measured 2026-12-01T09:19:43-05:00 with the same binary:
with a stand-in `pnpm` behind a dangling link,
`pnpm run task` printed the stand-in's own output and its own status,
and nothing on standard error.

Every path in the block comes through `path_text` (`src/shadow_identity/arrival_stops.rs`),
the rule this crate shows a path with everywhere it prints one,
so a folder whose name holds a newline,
a quote or a control character cannot add a line to what the shadow prints.
A control over the built binary holds it,
in `tests/the_line_when_no_real_pnpm_is_found.rs`,
under the name `an_entry_whose_name_holds_a_newline_is_shown_escaped_on_one_line`:
a folder named `entry-new`,
a newline and `line` costs the same one line for its entry as any other name,
and the newline arrives as `\n` inside the quoted path.

## Never starts a shadow

A shadow never starts a shadow of any version as its real tool,
whatever the path or the version of the candidate
(owner,
2026-11-07:
"We should never invoke ourselves recursively.
That's bad design.").
Every shadow program (`cargo-shadow`,
`pnpm-shadow` and `search-shadow`) carries the same identity text in the ELF section `.monochromatic_shadow_identity`
(`src/shadow_identity.rs` and its parts under `src/shadow_identity/`,
byte-identical copies in each crate,
and `tests/shadow_identity_copies.rs` is one of the copies;
each crate's copy of that test reads its own `src/shadow_identity/`
and the same folder in each other crate,
so a part added to one crate alone,
a part renamed there,
and a part whose bytes differ each fail,
and a change to any crate's copy fails all three suites).
The lookup skips a candidate that carries it,
or a launcher whose record leads to one,
without starting it,
and the start checks the open file again.
A shadow that finds `MONOCHROMATIC_SHADOW_STARTED_BY` left for its own process or its direct parent
was started by a shadow,
and what it does next depends on what the marker says.
It stops with one line on standard error and exit status 2 when the marker names the name it runs as,
because the lookup of the real `pnpm` would reach this very program again;
when the chain has already made eight shadow starts,
which is what ends a chain of programs that keep handing the call to one another;
and when the marker comes from a release that did not say which name it looked up,
whose shape cannot be told apart from a loop.
A marker that names another tool below that count means another tool's shadow handed the call to this one,
as a script of the family does when its last line runs `pnpm`,
so the shadow runs the real `pnpm` and writes the next start of the same chain.
That one state ran no `pnpm` in `0.1.3-alpha.2` and runs it here.
A fourth state ends a start whatever the marker's name says:
a marker handed on through a program this shadow's chain started,
whose count has reached those eight shadow starts,
stops the start that reaches it,
because a `pnpm` script on `PATH` that runs this shadow as a child of its own is a process the marker does not name,
and the count is what ends the ring it makes.
Measured 2026-11-30T21:12:58-05:00 against the built shadow,
in a scope with a process limit so a ring the rule does not end was cut short by the scope:
that script made the shadow start itself 62 times,
every start's marker counting `hop=1`,
and with the count carried the same script ends the ring at the eighth start of the program on `PATH`,
where the shadow that start began prints one line and exits with status 2:
"monochromatic-pnpm-shadow 0.1.3-alpha.3:
stopped at once,
before doing anything,
because a program in between handed it the marker written by monochromatic-pnpm-shadow 0.1.3-alpha.3 (process 3465364) for the real `pnpm`;
a shadow never starts a shadow,
and this chain of starts has made as many shadow starts as one chain of starts may,
and a program between its shadows handed the marker on."
The count a marker holds is continued by every start that inherits it,
whoever it was written for,
so a chain that hands itself on through the programs it starts reaches no ninth shadow.
That quote is what `0.1.3-alpha.3` printed;
the line has changed since,
and a stop at the cap now says more:
it names the tool the marker was written for as well as the name this shadow runs as,
it lists the programs of both names,
and it says that a count of starts reached the cap,
that the count rides in `MONOCHROMATIC_SHADOW_STARTED_BY`,
and what a chain a person meant to run does about it
(`doc/the-stop-at-the-cap-names-the-tool-the-count-and-the-way-out.md`).
Two states read alike in the first part of that line
(issue 6766):
an execute-only copy of this shadow that came second on `PATH`,
and a wrapper script that narrows `PATH` and execs `pnpm` by name onto this shadow's link.
The same crate and version then stand on both sides,
and the name `pnpm` names several files,
so the line adds two sentences.
The first of them names this shadow's own program file,
which is the file `/proc/self/exe` names:
the file the kernel started,
not the word anyone typed.
The second lists every program called `pnpm` that the `PATH` this shadow was given holds,
in that `PATH`'s order,
because the entry a person has to remove is not the file the first sentence names.
A `PATH` that holds no program of that name is said as well.
The full description,
the measurement and the cost are in `package/search-shadow/cli/README.md`,
section "Never starts a shadow",
and the incident in `doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md`.

### A candidate whose identity cannot be read

The identity check answers with a shadow's identity,
or with nothing,
and "nothing" covers two different files:
one that carries no identity text,
and one the check could not open.
The second is no verdict on the file at all (issue 6767).
`shadow_behind` opens the candidate to read the section that carries the identity
(`src/shadow_identity/launcher_chain.rs`),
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
That program is a `pnpm` again,
and it inherits the start marker the instance above it wrote,
so it stops itself before doing anything:
one line on standard error,
exit status `2`,
and the real `pnpm` behind it never runs.
The stop is the backstop,
never a verdict the lookup reached.

The line the copy prints now names the cause.
Since the round of 2026-12-01 the stopped copy asks whether the account that ran it can open its own file,
with the very call the lookup makes on a candidate,
and when it cannot the line gains one sentence
(`unreadable_file_sentence` in `src/shadow_identity/arrival_stops.rs`):
the program's own file cannot be read by the account that ran it,
a search meeting a file it cannot read cannot see what that file is,
and that is one way to reach this stop,
with the three ways out below in it.
The sentence never says that a search chose this copy,
because a wrapper script that narrows `PATH` and starts `pnpm` by name reaches the same stop with no search having
chosen anything (issue 6766),
and a copy whose file can be read prints exactly the line it printed before.
The decision behind it is the coordinating session's,
with the owner's veto open
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
the section "A lookup candidate whose identity cannot be read"),
and the one way the owner may still choose instead is in `doc/handover/questions-for-the-owner.md`.

Measured 2026-12-01T08:49:32-05:00 against the binary built from this branch,
in a folder of the round's own with a `HOME` and a `PATH` of its own:
`PATH` = a link named `pnpm` to that binary,
then a copy of it at mode `0100` named `pnpm`,
then a stand-in for the real `pnpm`.
`pnpm list` and `pnpm --version` each ended at status `2` with nothing on standard output,
each printed one line on standard error,
the same line but for the process number it names,
and the stand-in never ran.
The same `PATH` without the copy ran the stand-in and ended `0`.

A person has three ways out of that stop:

- Remove that program,
  or the `PATH` entry that holds it,
  from whatever put it there.
  The sentence saying which program this shadow is names the file that stopped,
  by the path the kernel started it from,
  and the sentence after it lists every program called `pnpm` on the `PATH` the stopped shadow was given,
  so the entry to remove is on the line.
- Make that file readable,
  with `chmod u+r` and the path the line gives.
  Measured 2026-12-01T08:50:30-05:00:
  the same copy at mode `0500` in the same place was skipped by the lookup as the shadow it is,
  and the same `pnpm list` ran the stand-in at status `0`.
- Put the real `pnpm` before that entry on `PATH`,
  which is what the line itself says.
  Measured 2026-12-01T08:52:21-05:00:
  with the stand-in's folder moved in front of the copy's the same `pnpm list` ran the stand-in at status `0`,
  and the copy was never started.

A readable candidate that carries no identity is the other case and has no such line:
it is a real tool,
and it is started.

A marker that names no tool is the one stop this release cannot classify.
An older `pnpm-shadow` wrote that shape for every start,
so it may be a loop under this shadow's own name or a chain from an older shadow of another tool.
The line names the shadow that started this one,
and the repair for the second source is to update that shadow:
a release that names the tool it looked up lets this chain run.
This release's line says that sentence itself,
after the PATH advice.
The repair for the first source is the one the line's PATH advice gives.

The loop guard below is older and stays:
the marker decides the stops above,
and the guard still bounds anything the marker cannot see,
such as a link whose next instance the marker does not name.
A launcher script that leads back to the shadow and has no `.launch` record beside it
used to be run once and skipped by the second instance;
now the second instance stops with exit status 2 and the one line when the marker names its own name,
and runs the real `pnpm` when a script handed it another tool's name,
so the guard sees a second hop again.
The toolchain's own launchers always have a record and are skipped before they are run.

## Launchers and the loop guard

The toolchain links `pnpm` through a launcher:
a separate executable that starts the shadow under the name `pnpm`.
That link resolves to the launcher,
not to the shadow's own executable,
so comparing resolved paths alone cannot tell that the first `pnpm` on `PATH` is the shadow itself.
The first release did exactly that
(found by the toolchain session on 2026-11-01):
it ran its own link as the real pnpm without end,
and on `--version` it started children until the process limit.

- Each instance records in the environment value `PNPM_SHADOW_GUARD`
  its own resolved program and the resolved path of the candidate it picks,
  and the instance that candidate starts skips every recorded path,
  so each hop shrinks the candidate list and the chain ends at the real pnpm.
  A hard limit of eight hops stops anything else with a message,
  and that message ends with the same `pnpm-shadow: exit status: ...` part a refused start prints,
  because the cap ends the run with status `126`.
- The value is bound to a process:
  after `exec` the process id is unchanged,
  so an exec guard counts only for the process with that id;
  a spawn guard counts only for the direct child of the process that wrote it.
  A script that the real pnpm runs,
  and that calls `pnpm` again,
  therefore never inherits it and finds the real pnpm.
- An instance started by another instance does not warn again.
- For `--version` and `--help` through a launcher,
  only the innermost instance knows which pnpm really ran,
  so it prints the notice and leaves a marker file named for the outer instance's process id in `XDG_RUNTIME_DIR`;
  the outer instance claims the marker after pnpm finishes and stays silent.
  Without `XDG_RUNTIME_DIR` there is no handshake and a launcher chain prints the notice twice,
  the outer one naming the launcher link.

### A shadow older than 0.1.3-alpha.1 on PATH

A release before `0.1.3-alpha.1` carries no `.monochromatic_shadow_identity` section,
so no reading of its bytes recognizes it as a shadow.
Releases from `0.1.1` read `PNPM_SHADOW_GUARD`,
so this release writes its own resolved program onto that list as well as the candidate it chose (issue 6750).
A copy of such a release standing behind this shadow's `pnpm` on `PATH`
therefore passes over this shadow and runs the next `pnpm`,
which is the real one:
`pnpm list` reaches pnpm,
and `pnpm --version` reaches the real pnpm after one start of this shadow instead of two.
With a runtime folder for the notice handshake the older release prints the one notice;
without one both instances print,
as any chain without a handshake does.
The guard arrived in `0.1.1`.
A copy of `0.1.0` ignores the value,
chooses this shadow's `pnpm` again,
and the start ends at status `2` with the arrival line,
so update or remove such a copy.
The control for both routes is `tests/never_start_another_shadow/a_copy_that_carries_no_identity.rs`.

## Cost

Measured on 2026-12-10T12:50:40-05:00 on this host,
against pnpm 12.28.0 and the `pnpm-shadow` 0.1.3-alpha.7 release binary built from this branch,
as 101 interleaved pairs per command.
The control arm is the real pnpm started by its path,
the candidate arm is the shadow reached through a link named `pnpm`,
and the two run back to back,
swapping order every pair,
so both members of a pair meet the load of the same moment.

- `pnpm --version`:
  a median paired difference of 1.41 ms,
  which is 1.13 times the real pnpm's own time,
  over arm medians of 13.64 ms against 11.89 ms.
- `pnpm root`:
  0.31 ms,
  1.02 times,
  over 19.20 ms against 19.32 ms.
- `pnpm install --help`:
  1.65 ms,
  1.15 times,
  over 13.65 ms against 12.64 ms.

The arm medians drift with this host's load,
and the control median of `pnpm root` caught a slow phase,
so the paired difference is the number read here.
A shadowed call costs up to 1.6 ms more than the same call to the real pnpm,
1.41 ms at the median of the three,
near the 1.40 ms that starting `/usr/bin/true` takes here.
The pair-to-pair ratios spread far wider than those differences do,
0.38 to 5.35 over the three commands,
because this host stalls a process for tens of milliseconds now and then:
a positive control in the same round,
the real pnpm against itself,
had a median paired difference of -0.33 ms and a median paired ratio of 0.97,
with its own pairs from 0.41 to 2.61.
So the smallest difference this method resolves on this host is about half a millisecond.

A command that warns pays for the walk and the scan before pnpm starts.
Over 33 interleaved pairs,
`pnpm add` with no package name stops in pnpm's own argument check.
In this worktree it took 43.17 ms,
against 15.28 ms through the same binary in a folder with no workspace above it:
a median paired difference of 26.93 ms and a median paired ratio of 2.96.
The same binary against itself in that folder gave a median paired difference of 0.15 ms,
with a median paired ratio of 1.01.
This worktree holds 38,534 files,
274 of them `package.json` manifests,
and no finding.
The walk is the parallel one,
chosen on 2026-11-01 after it measured 10.0 ms against 78.9 ms for the serial walk on the tree of that day
(30 alternating rounds,
`doc/handover/catalog-specifier-policy.md`).
The method and the per-arm times are in `doc/what-a-shadowed-pnpm-call-costs-of-2026-12-10.md`,
with the positive controls that make them readable.

## Limits

- Unix only.
  The build fails on any other platform on purpose;
  a cross-platform version is a later change.
- For `--dir` and `-C` the scan needs a single directory it can resolve.
  See [how the selected workspace is checked](doc/the-workspace-pnpm-selects-with-the-directory-option.md)
  for the old warning,
  a workaround and the checks on the built shadow.
- It reads the worktree,
  not the index,
  so unstaged edits are checked and a deleted-but-tracked file is not.
  The cli-git policy and the CI workflow are the checks of record.

## Checks

```bash
pants --no-pantsd run //package/pnpm-shadow/cli:format.rust
pants --no-pantsd export-codegen //package/pnpm-shadow/cli:lint
pants --no-pantsd export-codegen //package/pnpm-shadow/cli:lint.clippy
pants --no-pantsd export-codegen //package/pnpm-shadow/cli:test
```

`format:rust` lays the crate's Rust out as the root `rustfmt.toml` says,
and `pants --no-pantsd run //package/pnpm-shadow/cli:format.rust -- --check` prints every file it would rewrite,
changing nothing.
As of 25f292e3c8 the crate's Rust is laid out by it:
that commit holds the formatter's output for 12 files and 73 hunks.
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
