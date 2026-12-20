# Evidence on GNU readline kept, with a repaint of our own, for independent prompt segments (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is scored in this file.
This file holds one candidate's ledger row,
its outcome at each screening hard gate,
and targeted source evidence,
each as evidence records for the choosing-technology skill.
The vet report links this file,
and this file does not create or edit the vet report or any other evidence file.
Only the project declares work complete (rule `SGO`).

## What was done, checked and left open

- Done:
  read the Pi brief rules,
  the governing skill,
  the owner requirement record,
  the `before-enter` design record,
  the owner answer record,
  the handover,
  and the Flyline run's notes on this candidate;
  cloned GNU Bash at tag `bash-5.3` from Savannah under a scratch folder;
  applied the official Bash 5.3 patches to patch level `20`;
  read the bundled `lib/readline` and Bash prompt,
  signal and binding source;
  read the installed package metadata and ELF dynamic links;
  read the official patch lists,
  Savannah bug sample and `bug-bash` archive sample;
  measured the source surface and counts;
  and read whole the repaint prototype record at commits `e3531a5443f` and `bd6b52a9545`,
  then reread the grown owner requirement record.
- Checked:
  every cited source line against the patched source tree;
  every cited repository line against the `main` checkout;
  patch checksums and the patch-level file;
  the license texts and repository license;
  the installed Bash binary's shared libraries;
  the Flyline run's readings against source,
  with rejected readings named in section "Other readings checked against source";
  the repaint prototype's screen captures against the source readings;
  and the screening gates and evidence-record fields the skill asks for.
- Left open:
  no candidate build,
  installer,
  test or interactive script was run by this evidence task;
  the execution manifest written here was not run by this task;
  the repaint prototype ran later in a separate task and its record is cited in section "Runtime evidence:
  repaint of a prompt's first line under plain readline";
  the repaint has no implementation in this repository;
  the declarative prompt layout the owner asks for is not shown by the prototype;
  the full `before-enter` path under the repaint was not run;
  the installed Bash package links the system readline 8.3.6 library,
  not the bundled `lib/readline` copy;
  the system readline 8.3.6 source was not read;
  OdyTTY 0.17.5 terminal compatibility was not probed;
  and no score or recommendation was produced.
- Who did and checked:
  this Pi run wrote and checked this file;
  no second reviewer or independent check ran.
  The only direct invocation of the installed Bash binary was `bash --version` to read its release string,
  as the brief names that command for the release;
  no candidate build,
  test or experiment binary was run.

## Shared evidence fields

Every evidence record in this file inherits these fields unless it states otherwise.

- Candidate and version:
  GNU readline as Bash ships it,
  kept,
  with a repaint of this repository's own,
  on this machine's incumbent shell.
  Installed package records:
  `bash 5.3.20-3` and `readline 8.3.6-1.1`,
  both `GPL-3.0-or-later`,
  from `cachyos-znver4` and `cachyos` packages.
  `bash --version` printed `GNU bash, version 5.3.20(1)-release (x86_64-pc-linux-gnu)`.
  The upstream source copy read is GNU Bash tag `bash-5.3`,
  commit `b8c60bc9ca365f8261fa97900b6fa939f6ebc303`,
  with official Bash patches `bash53-001` to `bash53-020` applied.
  That tree bundles `lib/readline` version 8.3
  (`lib/readline/readline.h:42-44`).
- Clone origin and path:
  `https://git.savannah.gnu.org/git/bash.git`,
  cloned with `--depth 1 --branch bash-5.3`
  into `~/temp/agent/pi-vet-readline-kept-for-independent-prompt-segments-1-scratch/bash-5.3-source`.
  The clone path is a process record of where the read-only inspection ran,
  not a source reference.
  In this file,
  upstream source references such as `parse.y:6158` or
  `lib/readline/display.c:898` are relative to that source-tree root at the tag plus patches;
  repository references begin with `doc/`,
  `package/` or `.agents/`.
- Access date and host:
  2026-12-20,
  on CachyOS Linux,
  kernel `7.3.9-2-cachyos`,
  `x86_64`,
  in `~/Monochromatic`.
  No container or VM was used for this evidence task.
  Commands were read-only apart from the clone,
  installed patch copies and saved upstream snapshots under the scratch folder.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Claim and evidence labels:
  source-read claims are marked "source read";
  command-output claims name the command and exit status;
  runtime repaint claims are marked "runtime experiment record";
  untested behavior is marked "untested";
  no behavior claim rests on a stand-in string or fixture,
  and this evidence task measured no repaint runtime itself.

## Candidate ledger row

### GNU readline as bash ships it, kept, with a repaint of this repository's own

- Candidate:
  GNU readline as Bash ships it,
  kept,
  with a repaint of this repository's own.
  In the installed machine context that is Bash `5.3.20-3`,
  linking `readline 8.3.6-1.1`,
  and the upstream bundled source is GNU Readline 8.3 in GNU Bash tag `bash-5.3`.
- Discovery source:
  the incumbent named by the owner requirement record
  [`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md),
  section "What the owner requires",
  and the owner answer record
  [`doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md`](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  section "Which requirement gives way".
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement;
  high-trust execution inside the interactive shell;
  native and prebuilt binary boundary;
  human-auditability overlay for code that runs inside the shell.
  Sensitive-data,
  multi-platform,
  managed-service and proprietary-vendor overlays are not applicable,
  for the reasons in section "Overlays and gates not applicable".
- Screening result:
  no screening hard gate is proven failed by the source,
  metadata and runtime evidence;
  category fit,
  license,
  source availability,
  inspectability,
  security boundary,
  platform and the existence of a validation path pass;
  hard-constraint fit is pass with recorded limits from the runtime repaint experiment;
  the repaint worked in the plain reserved-row case,
  and whole-segment wrap worked when the prompt reserved two rows;
  the experiment's wrong display cases and unshown declarative layout remain recorded limits;
  native and build provenance pass on the upstream source mapping
  with the distro binary's build recipe recorded as unverified;
  the owner resolved `before-enter` to work in full under a replaced readline,
  while the full hook path under the repaint was not run.
  Targeted source and runtime evidence are recorded in this file.
  Lifecycle:
  screened with targeted evidence recorded,
  not scored and not recommended.

## Screening hard gates

### Category fit

- Candidate and version:
  GNU readline 8.3 bundled in GNU Bash 5.3 at tag `bash-5.3`,
  installed as Bash `5.3.20-3` with `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the subject is a line editor for Bash that can let prompt segments be computed and displayed independently;
  the candidate is the incumbent editor and a repaint of this repository's own.
- Base gate and status:
  screening hard gate,
  category mismatch;
  pass.
- Primary source:
  `README:4-8` in the upstream source tree,
  which describes Bash's interactive command line editing,
  and `lib/readline/README:1-6`,
  which identifies the GNU Readline distribution.
- Source excerpt:

```text
// README:4-8
This is GNU Bash, version 5.3.  Bash is the GNU Project's Bourne
Again SHell, a complete implementation of the POSIX shell spec,
but also with interactive command line editing, job control on
architectures that support it, csh-like features such as history
substitution and brace expansion, and a slew of other features.
```

- Counterevidence and corroboration:
  none;
  no other candidate responsibility is required for the line-editor category.
- Outcome:
  pass;
  the candidate is an inspectable local line editor,
  not a category mismatch.

### Hard-constraint fit

- Candidate and version:
  GNU readline 8.3 bundled in Bash 5.3 plus the proposed repository repaint;
  installed context Bash `5.3.20-3`,
  `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the owner keeps Bash,
  allows replacing readline,
  and requires each prompt segment to be asynchronous against the others
  and displayed asynchronously against the others.
  The owner accepts a broken display for asynchronous rendering,
  expects a segment that does not fit to move as a whole,
  requires a declarative layout when wrapping a whole segment,
  and requires `before-enter` to keep working in full under a replaced readline.
- Base gate and status:
  screening hard gate,
  hard-constraint failure;
  pass with recorded limits from the runtime repaint experiment.
- Primary source:
  owner requirement record,
  section "What the owner requires",
  lines 13 to 55,
  the repaint prototype record,
  section "Answer",
  and the owner answer record,
  section "Which requirement gives way".
- Source excerpts:

```text
# doc/planning/bash-prompt-to-replace-starship.md:13-18
- Asynchronous rendering:
  "A prompt should be (almost) completely async,
  even if displayed weirdly."
  And:
  "It's fine if the display is very broken - I know there has to be some sacrifices
  and I'm willing to sacrifice that for async."
```

```text
# doc/planning/bash-prompt-to-replace-starship.md:29-37
- A segment that does not fit moves as a whole:
  "I would expect a better prompt to be able to intelligently wrap the entire clock."
- bash stays:
  "I'm not moving to fish and I'm not changing anything other than the prompt."
  The owner's later answer on readline narrows the second half.
- A replacement for readline is allowed,
  and segments are independent of each other:
  "Allow replacing readline,
  but each segment needs to be async vs each other and displayed async vs each other too."
```

```text
# doc/planning/bash-prompt-to-replace-starship.md:41-55
- Wrapping a whole segment binds the finished prompt,
  and the layout is to be declared:
  "Finished prompt,
  but surely we can do more declaratively?
  flexbox does this perfectly on web."
  Flexbox is the inspiration,
  not the model to copy:
  "I was saying flexbox only as an inspiration..."
- `before-enter` keeps working in full under a replaced readline:
  the owner chose "In full",
  which covers rewriting,
  warning,
  asking and refusing.
- Nothing ready-made is expected to fit:
  "We've seen enough and we can conclude there's no such thing ready-made."
```

- Runtime evidence excerpt:

```text
# doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md:1047-1059
Yes:
a process other than bash can repaint the first line of a two-line prompt
one segment at a time while readline waits on the second line and the user types,
...
In the recorded run:
every segment appeared when its own result arrived,
typing on the second line kept working,
history search kept both lines,
and whole-segment wrapping to a reserved second row moved the clock segment as a whole.
```

- Source and runtime findings that bear on each constraint:
  - Bash stays:
    pass;
    the installed shell is GNU Bash `5.3.20-3`,
    and the candidate keeps Bash.
  - Readline replacement is allowed:
    the owner answer record,
    section "Which requirement gives way",
    quotes "Allow replacing readline,
    but each segment needs to be async vs each other and displayed async vs each other too."
    The candidate keeps readline under a repaint,
    which this answer permits.
  - Segment computation and display independence:
    readline as shipped does not supply independent segment computation or independent display;
    `PS1` expands synchronously through one `decode_prompt_string` call,
    command substitutions wait before returning,
    and readline redraws its cached prompt string after key dispatch.
    The runtime experiment showed a separate process repainting reserved first-line rows
    one segment at a time while readline waited and the user typed;
    it also showed wrong display cases when the cursor left the prompt row,
    when readline added or dropped a row,
    when a row was wider than the window,
    and when a segment arrived after Enter.
    See sections "Prompt computation,
    screen delivery and segment independence",
    "Readline state for a drawn prompt",
    "External writes while readline waits",
    "Traps and hooks while readline waits",
    "PS1 re-expansion and changed-prompt redraw" and "Runtime evidence:
    repaint of a prompt's first line under plain readline".
  - Broken display is accepted:
    the owner explicitly accepts a very broken display for asynchronous
    rendering in the owner record at lines 17 to 18;
    the runtime experiment's wrong displays all mended at the next prompt,
    with corrupted rows left in scrollback,
    and the owner's words accept that display cost for asynchronous rendering.
  - Whole-segment wrap and declarative layout:
    readline has no right-aligned region or segment-level overflow policy;
    visible prompt text wraps at the terminal width by character columns.
    The owner requires whole-segment wrapping on the finished prompt
    and a declarative layout,
    with flexbox as inspiration and not a model to copy.
    The runtime experiment's whole-segment wrap was right with two reserved rows:
    row 1 held `USER` and `GIT`,
    row 2 held the entire clock segment,
    and prompt row 3 and typed text stayed intact.
    The same wrap was wrong with one reserved row,
    a single segment wider than the window was truncated,
    and the prototype layout is Python code rather than a declarative layout.
    See sections "Right-aligned part when it does not fit" and "Runtime evidence:
    repaint of a prompt's first line under plain readline".
  - `before-enter`:
    the owner chose "In full" for `before-enter` under a replaced readline,
    covering rewriting,
    warning,
    asking and refusing,
    at owner requirement record lines 49 to 53.
    The candidate keeps readline,
    so the existing `bind -x` hook path remains present;
    the runtime experiment did not run the hook,
    but its synthetic `bind -x` command returning 0 left both rows intact
    and one returning 124 shifted the prompt row.
    See section "Shell function before an accepted line and before-enter".
- Corroboration and counterevidence:
  the source evidence confirms that the incumbent has no asynchronous segment facility;
  the runtime experiment confirms the repaint works in the plain case and with reserved rows,
  while recording wrong cases and limits;
  no hard-constraint failure is proven.
- Outcome:
  hard gate,
  pass with recorded limits;
  the repaint's plain async segment display and whole-segment wrap with reserved rows are shown,
  the owner accepts the broken display cases,
  and the declarative layout,
  full `before-enter` under the repaint and OdyTTY behavior are not shown.
  This is not a full validation and is not scored.

### License and terms

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3,
  installed as `bash 5.3.20-3` and `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the candidate must have a license compatible with the repository's
  LGPL-3.0-or-later license and terms that allow inspection and use.
- Base gate and status:
  screening hard gate,
  incompatible license or terms;
  pass.
- Primary source:
  `README:22-25` and `COPYING:1-4` in the upstream source tree,
  `lib/readline/COPYING:1-4`,
  repository `LICENSE:1-5`,
  `package/linter/monochromatic-lint/Cargo.toml:6`,
  and `doc/decision/music-player-third-party-licenses.md:77-81`.
- Source excerpts:

```text
# README:22-25
Bash is free software, distributed under the terms of the [GNU] General
Public License as published by the Free Software Foundation,
version 3 of the License (or any later version).  For more information,
see the file COPYING.
```

```text
# COPYING:1-4
                    GNU GENERAL PUBLIC LICENSE
                       Version 3, 29 June 2007

 Copyright (C) 2007 Free Software Foundation, Inc. <http://fsf.org/>
```

```text
# LICENSE:1-5
                   GNU LESSER GENERAL PUBLIC LICENSE
                       Version 3, 29 June 2007

 Copyright (C) 2007 Free Software Foundation, Inc. <http://fsf.org/>
 Everyone is permitted to copy and distribute verbatim copies
```

- Corroboration and counterevidence:
  `pacman -Qi bash` and `pacman -Qi readline` both report `Licenses : GPL-3.0-or-later`;
  the repository's own license file is LGPL-3.0-or-later
  (`LICENSE:1-3`,
  `package/linter/monochromatic-lint/Cargo.toml:6`).
  The repository decision record at lines 77 to 81 states that
  LGPL-3.0-or-later code may be combined with GPL-3.0 code,
  and the combined program is distributed under GPL version 3.
  This candidate keeps the installed GPL program as the shell;
  no Bash or readline source is copied or linked into repository code,
  and the repository repaint would be a separate program or script.
- Outcome:
  pass.
  If a future change links readline or copies its source into the repository,
  GPL-3.0-or-later obligations would need their own review;
  that is not the screened change.

### Required source availability

- Candidate and version:
  GNU Bash 5.3 tag `bash-5.3`,
  commit `b8c60bc9ca365f8261fa97900b6fa939f6ebc303`,
  plus official Bash patches `bash53-001` to `bash53-020`;
  installed Bash `5.3.20-3`,
  `readline 8.3.6-1.1`.
- Claim and decision relevance:
  required source must be available for the line editor and its prompt display.
- Base gate and status:
  screening hard gate,
  required source unavailable;
  pass on the specified bundled source,
  with the installed library's source boundary recorded as a limit.
- Primary source:
  `https://git.savannah.gnu.org/git/bash.git`,
  tag `bash-5.3`,
  and `https://ftp.gnu.org/gnu/bash/bash-5.3-patches/`,
  patches `bash53-001` to `bash53-020`.
  Readline patch list for the installed standalone library:
  `https://ftp.gnu.org/gnu/readline/readline-8.3-patches/`,
  patches `readline83-001` to `readline83-006`.
- Clone path,
  tag and commands:
  clone path `~/temp/agent/pi-vet-readline-kept-for-independent-prompt-segments-1-scratch/bash-5.3-source`;
  clone command run from the scratch parent directory exited 0:

```bash
# command run from the scratch parent directory
git clone --depth 1 --branch bash-5.3 \
  https://git.savannah.gnu.org/git/bash.git bash-5.3-source
```

The clone HEAD is `b8c60bc9ca365f8261fa97900b6fa939f6ebc303`,
dated `2025-07-03T16:15:36-04:00`,
subject "Bash-5.3 distribution sources and documentation";
`git describe --tags --exact-match` printed `bash-5.3`.
Patches were fetched with `curl` from the FTP directory,
their checksums were saved in the scratch patch folder,
and they were applied with `patch --strip=0 --batch --forward --input=../bash-5.3.20-patches/bash53-NNN`.
`patchlevel.h:28` in the patched tree reads `#define PATCHLEVEL 20`.
The individual patch SHA-256 values are in section "Upstream source and patch provenance".
- Counterevidence and corroboration:
  the installed Bash package depends on the separate `readline` package,
  and `readelf --dynamic /usr/bin/bash` lists `libreadline.so.8`,
  so the installed binary does not use the bundled copy.
  The task's requested source is the bundled copy at the Bash release tag;
  that source is available and was read.
  The standalone readline 8.3.6 source was not read;
  only its official patch files were fetched to establish its patch level.
- Outcome:
  pass for the source requested by the task;
  exact source of the installed system readline 8.3.6 remains unread
  and is recorded as a limit in section "Release identity and installed linkage".

### High-trust inspectability

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3;
  installed context Bash `5.3.20-3` with `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the line editor runs inside the interactive shell,
  so its relevant source must be inspectable and not proprietary.
- Base gate and status:
  screening hard gate,
  high-trust code proprietary or uninspectable;
  pass.
- Primary source:
  the Savannah Git repository and the live interface `https://git.savannah.gnu.org/git/bash.git`;
  the upstream tree contains the C source in `lib/readline/*.c`,
  `lib/readline/*.h`,
  and top-level Bash files such as `parse.y`,
  `bashline.c`,
  `eval.c`,
  `subst.c` and `sig.c`.
  The public license texts are `COPYING:1-4` and `lib/readline/COPYING:1-4`.
- Counterevidence and corroboration:
  the distro package metadata reports `GPL-3.0-or-later`,
  and the source archive,
  Git tags and official patches are public.
  No proprietary component is required for the screening path.
- Outcome:
  pass;
  all relevant prompt,
  display,
  signal and binding paths are readable C and shell source.

### Native and prebuilt provenance

- Candidate and version:
  upstream GNU Bash 5.3 with bundled GNU Readline 8.3;
  installed package `bash 5.3.20-3`,
  `readline 8.3.6-1.1`,
  architecture `x86_64_v4`.
- Claim and decision relevance:
  the candidate is native C code and the installed shell is a prebuilt distro package;
  source-to-artifact mapping is required.
- Base gate and status:
  screening hard gate,
  native,
  Wasm or prebuilt provenance not mappable;
  pass on upstream source mapping,
  with the distro build recipe unverified.
- Primary source:
  upstream tag `bash-5.3` commit `b8c60bc9ca365f8261fa97900b6fa939f6ebc303`;
  official patches `bash53-001` to `bash53-020`;
  `pacman -Qi bash` metadata:

```text
# pacman -Qi bash (selected fields)
Name            : bash
Version         : 5.3.20-3
Architecture    : x86_64_v4
Licenses        : GPL-3.0-or-later
Depends On      : readline  libreadline.so=8-64  glibc  ncurses
Installed From  : cachyos-znver4
Build Date      : Sun Dec  6 04:47:04 2026
```

`readelf --dynamic /usr/bin/bash` exited 0 and listed:

```text
# readelf --dynamic /usr/bin/bash
Shared library: [libreadline.so.8]
Shared library: [libc.so.6]
```

`pacman -Qi readline` reports `readline 8.3.6-1.1`,
`Depends On : glibc  libncursesw.so=6-64  ncurses`,
and `readelf --dynamic /usr/lib/libreadline.so.8.3` lists `libncursesw.so.6` and `libc.so.6`.
- Counterevidence and corroboration:
  `configure.ac:579-612` accepts `--with-installed-readline` and links `-lreadline` instead of the bundled library;
  the installed ELF proves that route was used for this package.
  The distro package's build recipe and any distro-only patches were not read.
  The installed binary's reported release is `5.3.20(1)`,
  which matches upstream patchlevel `20`.
- Outcome:
  pass on the upstream source mapping;
  the distro rebuild recipe and standalone readline 8.3.6 source are a recorded provenance limit,
  not an unknown upstream source.

### Build provenance

- Candidate and version:
  GNU Bash 5.3 plus official patches `bash53-001` to `bash53-020`;
  installed `bash 5.3.20-3`.
- Claim and decision relevance:
  build provenance must be known for a native candidate and for any execution manifest built from it.
- Base gate and status:
  screening hard gate,
  build provenance unknown;
  pass on upstream release provenance,
  with the distro build recipe unverified.
- Primary source:
  official GNU FTP release and patch directory `https://ftp.gnu.org/gnu/bash/bash-5.3-patches/`;
  Savannah tag `bash-5.3`;
  `README:30-43` describes the configure and make build;
  `patchlevel.h:28` records patchlevel 20;
  package metadata from `pacman -Qi bash`.
- Source excerpt:

```text
# README:30-33
To compile Bash, type `./configure', then `make'.  Bash auto-configures
the build process, so no further intervention should be necessary. Bash
builds with `gcc' by default if it is available.  If you want to use `cc'
instead, type
```

- Counterevidence and corroboration:
  the official patch directory publishes the twenty patch files used,
  and the upstream tree carries `configure` and `configure.ac`;
  the distro package's own build script was not inspected.
  The exact SHA-256 of the twenty official patch files is recorded in section "Upstream source and patch provenance".
- Outcome:
  pass on upstream provenance;
  the distro rebuild recipe remains a named limit for any future binary validation.

### Security boundary

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3;
  installed `bash 5.3.20-3`,
  `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the line editor executes inside the user's interactive shell and reads a terminal;
  its security boundary must be establishable for this use.
- Base gate and status:
  screening hard gate,
  security boundary required by the use cannot be established;
  pass.
- Primary source:
  the installed binary is not setuid
  (`ls -l /usr/bin/bash` prints `-rwxr-xr-x`);
  readline's prompt-display path in `lib/readline/display.c` and `lib/readline/readline.c` performs terminal output;
  `lib/readline/bind.c:963-980` reads optional inputrc files with `open` `O_RDONLY`;
  Bash prompt command substitutions execute under the shell's normal user
  privileges through `subst.c:7258` and `subst.c:7449`.
  `lib/readline/util.c:519-545` contains an optional Linux audit TTY netlink
  socket guarded by `HAVE_DECL_AUDIT_USER_TTY`,
  `HAVE_LIBAUDIT_H` and `ENABLE_TTY_AUDIT_SUPPORT`.
- Counterevidence and corroboration:
  readline's core prompt path has no credential store,
  network client or process execution in the prompt display functions;
  Bash itself executes user commands by design,
  and the prompt command substitution path forks a child as the user.
  No privileged service or credential boundary is added by keeping readline.
- Outcome:
  pass;
  the trust boundary is the user's own interactive shell and terminal,
  with source available for audit.

### Reproducible validation path

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3;
  installed context Bash `5.3.20-3`.
- Claim and decision relevance:
  there must be an inspectable path to reproduce the candidate's build and behavior validation.
- Base gate and status:
  screening hard gate,
  reproducible validation has no inspectable path;
  pass on the existence of an inspectable path;
  the repaint prototype's pty stage ran later in a separate task and is recorded in section "Runtime evidence:
  repaint of a prompt's first line under plain readline";
  full upstream build and test validation was not run.
- Primary source:
  `README:30-43` gives configure and make;
  `Makefile.in:1079-1083` gives the test target;
  `tests/README:1` names `sh run-all`;
  `tests/run-all:61-68` runs the `run-*` scripts.
- Source excerpts:

```text
# Makefile.in:1079-1083
test tests check:	force $(Program) $(TESTS_SUPPORT)
	@-test -d tests || mkdir tests
	@cp $(TESTS_SUPPORT) tests
	@( cd $(srcdir)/tests && \
		BUILD_DIR=$(BUILD_DIR) PATH=$(BUILD_DIR)/tests:$$PATH THIS_SH=$(THIS_SH) $(SHELL) ${TESTSCRIPT} )
```

```text
# tests/run-all:61-68
for x in run-*
do
	case $x in
	$0|run-minimal|run-gprof)	;;
	*.orig|*~) ;;
	*)	echo $x ; sh $x ; rm -f ${BASH_TSTOUT} ;;
	esac
done
```

- Counterevidence and corroboration:
  no execution was authorized by this evidence task;
  the manifest in section "Execution manifest written and not run" records
  the command tree and its open isolation fields;
  the separate repaint run used its own container limits and image digest
  and did not run the upstream test suite.
- Outcome:
  pass on an inspectable validation path;
  the repaint prototype's pty stage has a separate runtime record,
  and full build and test validation is unrun.

### Required platform

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3 on Linux x86-64;
  installed packages are `x86_64_v4`.
- Claim and decision relevance:
  the measured deployment context is Linux x86-64 (CachyOS) with one user
  and OdyTTY 0.17.5.
- Base gate and status:
  screening hard gate,
  required platform or browser unsupported;
  pass on the required Linux x86-64 platform,
  with the terminal emulator unprobed.
- Primary source:
  `pacman -Qi bash` reports architecture `x86_64_v4`;
  `uname --machine` printed `x86_64`;
  `configure.ac:115-117` and `configure.ac:579-612` show termcap or curses
  and installed-readline build choices;
  `lib/readline/rltty.c:514-552` uses POSIX termios;
  `lib/readline/terminal.c:275-335` uses window-size ioctls with environment fallback.
- Counterevidence and corroboration:
  Windows and macOS are outside this task's scope;
  OdyTTY 0.17.5 was not run or probed,
  so terminal emulator compatibility is not claimed.
- Outcome:
  pass on Linux x86-64;
  OdyTTY compatibility remains untested.

## Overlays and gates not applicable

- Managed service and SaaS gates:
  not applicable;
  Bash and readline are local software with no hosted service component.
- Proprietary local technology:
  not applicable;
  the candidate is GPL open source with inspectable C source.
- Sensitive data,
  privacy,
  compliance,
  residency,
  retention and geography:
  not applicable to the readline component;
  readline receives already-rendered terminal text and has no credential,
  network or persistent prompt store in the prompt display path.
  The masked email is produced by a future prompt computation,
  not by readline.
- Multi-platform and browser baseline:
  not applicable to this task's Linux x86-64 deployment context;
  Windows and macOS are out of scope.
- NDA-only evidence:
  not used;
  primary source,
  official patches and public tracker pages were read.

## Upstream source and patch provenance

- Candidate and version:
  GNU Bash 5.3 tag `bash-5.3`,
  commit `b8c60bc9ca365f8261fa97900b6fa939f6ebc303`,
  plus official patches `bash53-001` to `bash53-020`.
- Clone path:
  `~/temp/agent/pi-vet-readline-kept-for-independent-prompt-segments-1-scratch/bash-5.3-source`.
- Revision records:

```text
# git log -1 in the clone
b8c60bc9ca365f8261fa97900b6fa939f6ebc303 2025-07-03T16:15:36-04:00 Bash-5.3 distribution sources and documentation
```

`git describe --tags --exact-match` exited 0 and printed `bash-5.3`.
The patched tree's `patchlevel.h:28` printed `#define PATCHLEVEL 20`.
The bundled readline version is `lib/readline/readline.h:42-44`:

```c
// lib/readline/readline.h:42-44
#define RL_READLINE_VERSION	0x0803		/* Readline 8.3 */
#define RL_VERSION_MAJOR	8
#define RL_VERSION_MINOR	3
```

- Official Bash 5.3 patch checksums:

```text
# https://ftp.gnu.org/gnu/bash/bash-5.3-patches/
1f608434364af86b9b45c8b0ea3fb3b165fb830d27697e6cdfc7ac17dee3287f  bash53-001
e385548a00130765ec7938a56fbdca52447ab41fabc95a25f19ade527e282001  bash53-002
f245d9c7dc3f5a20d84b53d249334747940936f09dc97e1dcb89fc3ab37d60ed  bash53-003
9591d245045529f32f0812f94180b9d9ce9023f5a765c039b852e5dfc99747d0  bash53-004
cca1ef52dbbf433bc98e33269b64b2c814028efe2538be1e2c9a377da90bc99d  bash53-005
29119addefed8eff91ae37fd51822c31780ee30d4a28376e96002706c995ff10  bash53-006
c0976bbfffa1453c7cfdd62058f206a318568ff2d690f5d4fa048793fa3eb299  bash53-007
097cd723cbfb8907674ac32214063a3fd85282657ec5b4e544d2c0f719653fb4  bash53-008
eee30fe78a4b0cb2fe20e010e00308899cfc613e0774ebb3c8557a1552f24f8c  bash53-009
cf76f1cce2ea300c18bff9f002d21f280cc931acd17c28518110b93fe6e72569  bash53-010
0298df8f5ea2a31d3be43ed7d269c5b3c7c342dd5b570bea7f64d66dcbbe7531  bash53-011
d71379b39bebaedaf123414414e77fb458a0a43b9ad3116594c6df7ca6754573  bash53-012
042f9cda967e24bf4211944697441e93d06ff42b4b998629a98a1b249279f200  bash53-013
bd4360b401d38507e358783dcad8536a99c6789f0d3a5bd0cfb8c4a34144696c  bash53-014
55b79ceee2fc27f6767eed697e939a7eb2fe2a28c01556bd75f18d581014f46e  bash53-015
9ea29b266b7d24cb34d0ff3f1c4631e4d527bfe2d1ef15d17cdb924bf31ef767  bash53-016
443b927b45c1558ca72052410f8b8f6e5152b617ed707061a2781d4375b0d1c3  bash53-017
ae715d76c50341d7d7095e9a8d2eeed1ca9546152c2ac7289206f90cf30ac697  bash53-018
a25c581e4d0057dea3833918438a930e2e86ee4c6dc17fe15267b7f04cbc4e3d  bash53-019
df217ed3a9122aa2286d9b67bbe348661b6a9db262b580c29150dae55d532896  bash53-020
```

- Standalone readline 8.3 patch checksums fetched for the installed package's version check:

```text
# https://ftp.gnu.org/gnu/readline/readline-8.3-patches/
21f0a03106dbe697337cd25c70eb0edbaa2bdb6d595b45f83285cdd35bac84de  readline83-001
e27364396ba9f6debf7cbaaf1a669e2b2854241ae07f7eca74ca8a8ba0c97472  readline83-002
72dee13601ce38f6746eb15239999a7c56f8e1ff5eb1ec8153a1f213e4acdb29  readline83-003
1f189c4566aa35950964647b9ec3be1a821e42b86048129c63eb7f9d4d2f5a74  readline83-004
5481adbe161c9f6ba972c74db9e18c7aa351d3df3035cc4a673a1aa06247d1c6  readline83-005
4ebd261a608287796e171af0ea9af5a1e3122e46672accda2484b6698c47c1a4  readline83-006
```

- Counterevidence and corroboration:
  the clone came from the official Savannah repository;
  the patch files came from the official GNU FTP directory.
  The SHA-256 of the saved Bash patch manifest was `51df03a9d332cc2a069701a0c786b01632b1726a106a1af7a13cf6210c205e64`,
  and the SHA-256 of the saved readline patch manifest was
  `4152b7e109a693aead4e5187126d031fd4961da5c03eefceaca351bd9a5baa46`.
  The installed Bash package is `5.3.20-3`,
  which matches patchlevel 20,
  but it links the system `readline 8.3.6-1.1` package.
  Bash patches `bash53-009`,
  `bash53-017`,
  `bash53-018` and `bash53-020` touch bundled readline files,
  and the standalone readline patches touch `display.c`,
  `input.c` and `isearch.c` too.
  The exact installed `readline 8.3.6` source tree was not read.
- Outcome:
  source provenance is recorded;
  the installed library's exact patch-level source remains an explicit limit.

## Release identity and installed linkage

- Candidate and version:
  GNU readline as Bash ships it,
  with installed Bash `5.3.20-3` and installed readline `8.3.6-1.1`.
- Claim and decision relevance:
  the brief calls the candidate the incumbent with Bash's bundled readline;
  the installed binary's actual readline linkage decides which binary runs
  when the repaint is used.
- Base gate or overlay:
  native/prebuilt provenance and build-provenance evidence record.
- Status:
  pass with the limits named in section "Required source availability".
- Primary source:
  `pacman -Qi bash`,
  `pacman -Qi readline`,
  `readelf --dynamic /usr/bin/bash`,
  and `bash --version`.
- Command record:

```text
# command and output summary on 2026-12-20
bash --version
GNU bash, version 5.3.20(1)-release (x86_64-pc-linux-gnu)

pacman -Qi bash
Name            : bash
Version         : 5.3.20-3
Architecture    : x86_64_v4
Licenses        : GPL-3.0-or-later
Depends On      : readline  libreadline.so=8-64  glibc  ncurses
Installed From  : cachyos-znver4
Build Date      : Sun Dec  6 04:47:04 2026

pacman -Qi readline
Name            : readline
Version         : 8.3.6-1.1
Depends On      : glibc  libncursesw.so=6-64  ncurses

readelf --dynamic /usr/bin/bash
Shared library: [libreadline.so.8]
Shared library: [libc.so.6]
```

- Command context:
  working directory `~/Monochromatic`,
  Linux `7.3.9-2-cachyos`,
  `x86_64`,
  no container or VM,
  exit status 0 for each command,
  elapsed time not recorded because these are metadata reads.
- Source excerpt:

```c
// configure.ac:579-612
dnl prepare to allow bash to be linked against an already-installed readline
...
		READLINE_DEP=
		READLINE_LIB=-lreadline
```

- Counterevidence and corroboration:
  the installed Bash package's `readelf` dependency is `libreadline.so.8`,
  and `pacman -Qi` shows the separate `readline` package;
  the installed Bash binary is not using the bundled copy in `lib/readline` from the Bash source tree.
  The bundled copy read in this file still identifies as Readline 8.3,
  and the official readline 8.3.6 package version is derived from the readline 8.3 patches.
- Outcome:
  the brief's "bundled readline,
  as installed" reading is rejected;
  the installed Bash binary uses the system readline library.
  Source findings are from the bundled Bash 5.3 source as the task requests,
  and the mismatch is a limit on exact binary provenance.

## Prompt computation, screen delivery and segment independence

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3;
  installed context Bash `5.3.20-3`,
  `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the central hard constraint is independent asynchronous computation and display of prompt segments;
  this record establishes how a prompt segment is computed,
  how its result reaches the terminal,
  and whether one slow segment can delay or redraw another.
- Base gate or overlay:
  hard-constraint fit,
  and targeted source evidence for the owner's asynchronous prompt requirement.
- Status:
  source read;
  shipped readline fails independent per-segment computation and display;
  the repaint remedy has runtime evidence in section "Runtime evidence:
  repaint of a prompt's first line under plain readline".
- Primary source:
  upstream `parse.y`,
  `eval.c`,
  `subst.c`,
  `lib/readline/readline.c`,
  `lib/readline/display.c` and `lib/readline/input.c` at tag `bash-5.3`
  plus patches `001` to `020`.
- Source excerpts:

```c
// parse.y:6155-6176
  if (!prompt_string_pointer)
    prompt_string_pointer = &ps1_prompt;

  temp_prompt = *prompt_string_pointer
			? decode_prompt_string (*prompt_string_pointer, 1)
			: (char *)NULL;
...
  current_prompt_string = *prompt_string_pointer;
  prompt_string_pointer = &ps2_prompt;

#if defined (READLINE)
  if (!no_line_editing)
    {
      FREE (current_readline_prompt);
      current_readline_prompt = temp_prompt;
    }
```

```c
// parse.y:6683-6692
  if (promptvars || posixly_correct)
    {
...
      list = expand_prompt_string (result, Q_DOUBLE_QUOTES, 0);
      free (result);
      result = string_list (list);
```

```c
// subst.c:4401-4414
expand_prompt_string (const char *string, int quoted, int wflags)
{
...
  td.flags = wflags;
  td.word = savestring (string);

  no_longjmp_on_fatal_error = 1;
  value = expand_word_internal (&td, quoted, 0, (int *)NULL, (int *)NULL);
```

```c
// subst.c:7440-7449
      BLOCK_SIGNAL (SIGINT, set, oset);
      tflag = 0;
      istring = read_comsub (fildes[0], quoted, flags, &tflag);

      close (fildes[0]);
      discard_unwind_frame ("read-comsub");
      UNBLOCK_SIGNAL (oset);

      last_command_subst_status = wait_for (pid, JWAIT_NOTERM);
```

```c
// parse.y:1680-1681
      current_readline_line = readline (current_readline_prompt ?
      					  current_readline_prompt : "");
```

```c
// lib/readline/readline.c:341-348
int
rl_set_prompt (const char *prompt)
{
  FREE (rl_prompt);
  rl_prompt = prompt ? savestring (prompt) : (char *)NULL;
  rl_display_prompt = rl_prompt ? rl_prompt : "";

  rl_visible_prompt_length = rl_expand_prompt (rl_prompt);
  return 0;
}
```

- Findings:
  - Bash computes the prompt synchronously before each prompt.
    `prompt_again` reads `PS1`,
    `PS2` and `PS0` and calls `decode_prompt_string` in `parse.y:6158-6160`.
    `yy_readline_get` passes the resulting `current_readline_prompt` to `readline` at `parse.y:1680-1681`.
    The prompt is decoded before readline receives it.
  - `promptvars` defaults to `1` at `parse.y:271`.
    With the default,
    `decode_prompt_string` calls `expand_prompt_string` at `parse.y:6689`;
    `expand_prompt_string` calls `expand_word_internal` at `subst.c:4413`.
    A command substitution in a prompt reaches `command_substitute`
    (`subst.c:10901`) and its parent reads the pipe and waits at `subst.c:7443-7449`.
    Each command substitution therefore runs and completes during prompt decoding,
    before readline draws the prompt.
  - `PROMPT_COMMAND` is also synchronous.
    `parse_command` calls `execute_prompt_command` at `eval.c:337-360`
    before parsing and before the prompt.
    `execute_prompt_command` runs a string command or each array element in order at `eval.c:305-331`,
    and `execute_array_command` loops over the elements at `eval.c:295-299`.
    A slow `PROMPT_COMMAND` action delays the whole prompt.
  - The decoded prompt is painted once at readline entry.
    `readline` calls `rl_set_prompt` at `lib/readline/readline.c:377`;
    `rl_set_prompt` calls `rl_expand_prompt` at `lib/readline/readline.c:347`;
    `readline_internal_setup` calls the redisplay function at `lib/readline/readline.c:468`.
    The result does not stream to the screen as segments finish;
    it is a single prompt string delivered before the wait for a key.
  - One slow segment delays every other segment:
    all command substitutions in the `PS1` are expanded by one `expand_prompt_string` call,
    and each parent waits at `subst.c:7449` before the prompt finishes.
    There is no per-segment start or completion path in readline or Bash.
  - Readline redraw does not compute segments independently:
    after each key dispatch,
    `_rl_internal_char_cleanup` calls `rl_redisplay_function` at `lib/readline/readline.c:557-560`;
    `rl_redisplay` rebuilds the line from cached prompt data and the line buffer and compares its two buffers.
    It does not call `decode_prompt_string`,
    `prompt_again` or a per-segment callback.
  - The repaint of our own is the only proposed path for independent computation and display.
    It has no implementation in this repository;
    its runtime record is in section "Runtime evidence:
    repaint of a prompt's first line under plain readline";
    the source findings here establish what readline does not do.
- Outcome:
  source read;
  the shipped candidate does not satisfy independent asynchronous segment computation or display;
  the proposed repaint's runtime evidence supplies the plain reserved-row case with limits,
  and the hard-constraint gate outcome is recorded in section "Hard-constraint fit".

## Readline state for a drawn prompt

- Candidate and version:
  GNU Readline 8.3 bundled in GNU Bash 5.3.
- Claim and decision relevance:
  a repaint of the first prompt line depends on what readline remembers about its drawn prompt,
  its line buffers,
  widths and cursor row.
- Base gate or overlay:
  hard-constraint evidence record for the proposed repaint.
- Status:
  source read;
  the repaint prototype's runtime record is in section "Runtime evidence:
  repaint of a prompt's first line under plain readline".
- Primary source:
  `lib/readline/display.c` and `lib/readline/terminal.c`.
- Source excerpts:

```c
// lib/readline/display.c:153-158
/* Keep two buffers; one which reflects the current contents of the
   screen, and the other to draw what we think the new contents should
   be.  Then compare the buffers, and make whatever changes to the
   screen itself that we should.  Finally, make the buffer that we
   just drew into be the one which reflects the current contents of the
   screen, and place the cursor where it belongs.
```

```c
// lib/readline/display.c:191-201
int _rl_last_c_pos = 0;
int _rl_last_v_pos = 0;

/* Number of physical lines consumed by the current line buffer currently
  on screen minus 1. */
int _rl_vis_botlin = 0;
```

```c
// lib/readline/display.c:243-273
static char *local_prompt, *local_prompt_prefix;
static int local_prompt_len;
static int prompt_prefix_length;
...
static int prompt_visible_length;
...
static int prompt_last_invisible;
...
static int prompt_invis_chars_first_line;

static int prompt_last_screen_line;

static int prompt_physical_chars;
```

```c
// lib/readline/display.c:625-657
  p = strrchr (prompt, '\n');
  if (p == 0)
    {
      /* The prompt is only one logical line, though it might wrap. */
      local_prompt = expand_prompt (prompt, 0, &prompt_visible_length,
					       &prompt_last_invisible,
					       &prompt_invis_chars_first_line,
					       &prompt_physical_chars);
      local_prompt_prefix = (char *)0;
      local_prompt_len = local_prompt ? strlen (local_prompt) : 0;
      return (prompt_visible_length);
    }
  else
    {
      /* The prompt spans multiple lines. */
      t = ++p;
      c = *t; *t = '\0';
      /* The portion of the prompt string up to and including the
	 final newline is now null-terminated. */
      local_prompt_prefix = expand_prompt (prompt, PMT_MULTILINE,
						   &prompt_prefix_length,
						   (int *)NULL,
						   (int *)NULL,
						   (int *)NULL);
      *t = c;

      local_prompt = expand_prompt (p, PMT_MULTILINE,
				       &prompt_visible_length,
				       &prompt_last_invisible,
				       &prompt_invis_chars_first_line,
				       &prompt_physical_chars);
      local_prompt_len = local_prompt ? strlen (local_prompt) : 0;
      return (prompt_prefix_length);
    }
```

```c
// lib/readline/display.c:896-904
  if (rl_display_prompt == rl_prompt || local_prompt)
    {
      if (local_prompt_prefix && forced_display)
	_rl_output_some_chars (local_prompt_prefix, strlen (local_prompt_prefix));

      if (local_prompt_len > 0)
	invis_adds (&out, local_prompt, local_prompt_len, cur_face);
      invis_nul (&out);
      wrap_offset = local_prompt_len - prompt_visible_length;
    }
```

```c
// lib/readline/display.c:3020-3026
void
_rl_move_vert (int to)
{
  register int delta, i;

  if (_rl_last_v_pos == to)
    return;
```

- Findings:
  - Readline splits a multi-line prompt at its final newline.
    `local_prompt_prefix` holds the portion through the final newline,
    and `local_prompt` holds the last prompt line
    (`lib/readline/display.c:625-657`).
    The brief's two-line idea maps line one to `local_prompt_prefix` and line two to `local_prompt`;
    that mapping is source-derived,
    and its runtime record is in section "Runtime evidence:
    repaint of a prompt's first line under plain readline".
  - Readline remembers widths and invisible-character offsets in `prompt_visible_length`,
    `prompt_physical_chars`,
    `prompt_last_invisible`,
    `prompt_invis_chars_first_line`,
    `local_prompt_len`,
    `prompt_prefix_length`,
    `local_prompt_newlines` and `local_prompt_invis_chars`
    (`lib/readline/display.c:275-283` and `:417-425`).
  - Readline remembers lines in `visible_line` and `invisible_line` buffers,
    their face arrays,
    line-break arrays `vis_lbreaks` and `inv_lbreaks`,
    and the count `_rl_vis_botlin` of physical lines used by the current
    line buffer (`lib/readline/display.c:153-158` and `:191-201`).
  - Readline remembers the cursor position as `_rl_last_c_pos` and `_rl_last_v_pos` (`lib/readline/display.c:191-197`).
    These are relative display coordinates,
    not an absolute terminal row read back from the terminal.
    `_rl_move_vert` uses newline characters to go downward and the terminfo `up` capability to go upward by a delta
    (`lib/readline/display.c:3045-3068`).
  - `local_prompt_prefix` is emitted only when `forced_display` is nonzero
    (`lib/readline/display.c:898-899`).
    The normal per-key redisplay builds the line buffer and compares `visible_line` with `invisible_line`;
    it does not recompute the prompt prefix on every key.
    `forced_display` is set by `rl_reset_line_state` at `lib/readline/display.c:3196-3202`,
    by `rl_forced_update_display` at `lib/readline/display.c:2840-2847`,
    and cleared during a redisplay.
  - A `bind -x` command path may call `rl_redraw_prompt_last_line` when the terminal has the `ce` capability
    and the command status is not 124,
    and otherwise calls `rl_forced_update_display`
    (`bashline.c:4706-4713`).
    `rl_redraw_prompt_last_line` redraws the last prompt line
    (`lib/readline/display.c:2851-2862`),
    while `rl_forced_update_display` can reprint `local_prompt_prefix`.
- Outcome:
  source read;
  readline's prompt ownership and cached state are recorded;
  the repaint prototype's runtime captures are in section "Runtime evidence:
  repaint of a prompt's first line under plain readline".
  The prototype confirmed that normal redisplay did not touch the first line
  and that a forced display reprinted the cached prompt prefix.

## External writes while readline waits

- Candidate and version:
  GNU Readline 8.3 bundled in GNU Bash 5.3.
- Claim and decision relevance:
  the two-line repaint idea has a background process write the first prompt
  line while readline waits for a key on the second line.
  Readline's state and terminal behavior decide whether that can work.
- Base gate or overlay:
  hard-constraint evidence record for the proposed repaint.
- Status:
  source read;
  runtime evidence in section "Runtime evidence:
  repaint of a prompt's first line under plain readline";
  the terminal was a tmux screen buffer,
  not OdyTTY.
- Primary source:
  `lib/readline/input.c`,
  `lib/readline/display.c`,
  `lib/readline/terminal.c` and `lib/readline/signals.c`.
- Source excerpts:

```c
// lib/readline/input.c:968-973
postproc_signal:
      /* POSIX says read(2)/pselect(2)/select(2) don't return EINTR for any
	 reason other than being interrupted by a signal, so we can safely
	 call the application's signal event hook. */
      if (rl_signal_event_hook)
	(*rl_signal_event_hook) ();
```

```c
// lib/readline/input.c:797-825
      /* If the user has an event function, then call it periodically. */
      if (rl_event_hook)
	{
	  while (rl_event_hook)
	    {
...
	      (*rl_event_hook) ();
	    }
	}
      else
	{
	  if (rl_get_char (&c) == 0)
	    c = (*rl_getc_function) (rl_instream);
	  RL_CHECK_SIGNALS ();
	}
```

```c
// lib/readline/input.c:869-888
#if defined(HAVE_PSELECT) || defined(HAVE_SELECT)
      FD_ZERO (&readfds);
      FD_SET (fd, &readfds);
...
      result = _rl_timeout_select (fd + 1, &readfds, NULL, NULL, NULL, &_rl_orig_sigset);
...
      if (result >= 0)
	result = read (fd, &c, sizeof (unsigned char));

      if (result == sizeof (unsigned char))
	return (c);
```

- Findings:
  - Readline waits for input in `rl_getc` through `select` or `pselect`
    and `read` (`lib/readline/input.c:832-979`).
    `rl_event_hook` is checked only when set;
    Bash does not set it.
    There is no periodic display callback during this wait.
  - Readline has no terminal cursor position query in its redisplay path.
    The `terminal.c` capability table at `lib/readline/terminal.c:452-493`
    has no `sc` or `rc` save/restore capability entry,
    and `_rl_last_c_pos` and `_rl_last_v_pos` are maintained from readline's own output model.
  - Readline records what it drew in `visible_line`,
    `invisible_line`,
    their line break arrays and cursor counters
    (`lib/readline/display.c:103-111`,
    `:153-158` and `:191-201`).
    A write to the terminal by another process while readline waits does not update those buffers.
    A key press causes `rl_redisplay` to compare the new `invisible_line`
    with the stale `visible_line` and emit relative cursor movements,
    overwrites or clears based on that model
    (`lib/readline/display.c:1269-1278`,
    `:1460-1491` and `:1588-1685`).
  - If another process writes line one with the cursor saved and restored and
    leaves row and column positions unchanged,
    readline's cached line two and cursor offsets can remain aligned;
    this is the basis of the repaint idea,
    and the runtime record shows it right in the plain reserved-row case.
  - If another process scrolls the terminal or changes the row count,
    readline's relative row model no longer matches the screen.
    `_rl_move_vert` goes up or down by deltas from `_rl_last_v_pos`
    (`lib/readline/display.c:3045-3068`),
    and `rl_redisplay` clears rows according to `_rl_vis_botlin`
    (`lib/readline/display.c:1460-1468`).
    No source path tells readline that another process moved its rows.
  - `rl_redisplay` is called after key dispatch
    (`lib/readline/readline.c:557-560`);
    the first initial display is in `readline_internal_setup`
    (`lib/readline/readline.c:462-469`).
    Nothing triggers a redraw merely because another process wrote to the terminal.
  - The SIGWINCH path calls `_rl_redisplay_after_sigwinch` at `lib/readline/terminal.c:429-442`,
    and `_rl_redisplay_after_sigwinch` redraws the last prompt line at `lib/readline/display.c:3506-3535`.
    `redraw_prompt` sets `local_prompt_prefix` to NULL at `lib/readline/display.c:3492-3497`,
    so the SIGWINCH redraw in this source does not reprint the prefix line.
    The runtime record at experiment record lines 731 to 736 kept the first line and `$ typed`
    while readline redrew its last line and tmux showed no reflow of row 1;
    a terminal-side reflow on OdyTTY remains unprobed.
  - `rl_forced_update_display` and `rl_reset_line_state` do have
    `local_prompt_prefix` available and can reprint the cached prefix line
    when called;
    the `bind -x` fallback at `bashline.c:4712-4713` is one such path.
- Outcome:
  source read and runtime evidence recorded;
  the cursor-save/restore repaint worked in the plain reserved-row case,
  while the experiment recorded wrong cases when rows were added or dropped,
  when a row was wider than the window,
  and when the cursor left the prompt row;
  the cache,
  redraw,
  scroll and overwrite cases now have runtime results in section "Runtime evidence:
  repaint of a prompt's first line under plain readline".
  The candidate repaint must handle those cases or accept broken display as the owner permits.

## Traps and hooks while readline waits

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3.
- Claim and decision relevance:
  a background segment completion could run Bash or readline hooks only if
  Bash runs a trap or hook while readline waits.
  This record settles what can run in that wait.
- Base gate or overlay:
  hard-constraint evidence record for asynchronous prompt work.
- Status:
  source read.
- Primary source:
  `bashline.c:655-665`,
  `bashline.c:4972-5021`,
  `sig.c:573-584`,
  `sig.c:731-739`,
  `trap.c:552-628`,
  `trap.c:669-684`,
  `lib/readline/input.c:95-101`,
  `lib/readline/input.c:780-825`,
  `lib/readline/signals.c:129-146`.
- Source excerpts:

```c
// bashline.c:655-665
void
bashline_set_event_hook (void)
{
  rl_signal_event_hook = bash_event_hook;
}

void
bashline_reset_event_hook (void)
{
  rl_signal_event_hook = 0;
}
```

```c
// sig.c:573-584
#if defined (READLINE)
  /* Set the event hook so readline will call it after the signal handlers
     finish executing, so if this interrupted character input we can get
     quick response. ... */
  if (RL_ISSTATE (RL_STATE_SIGHANDLER) || RL_ISSTATE (RL_STATE_TERMPREPPED))
    bashline_set_event_hook ();
  else if (RL_ISSTATE (RL_STATE_COMPLETING|RL_STATE_DISPATCHING))
    bashline_set_event_hook ();
#endif
```

```c
// trap.c:612-622
#if defined (READLINE)
      /* Set the event hook so readline will call it after the signal handlers
	 finish executing, so if this interrupted character input we can get
	 quick response. */
#if 1
      if (RL_ISSTATE (RL_STATE_SIGHANDLER))
#else
      if (RL_ISSTATE (RL_STATE_SIGHANDLER) || RL_ISSTATE (RL_STATE_TERMPREPPED))
#endif
        bashline_set_event_hook ();
#endif
```

```c
// trap.c:669-684
void
check_signals (void)
{
  /* Add any other shell timeouts here */
  check_read_timeout ();	/* set by the read builtin */
  QUIT;
}

void
check_signals_and_traps (void)
{
  check_signals ();

  run_pending_traps ();
}
```

```c
// lib/readline/input.c:95-101
rl_hook_func_t *rl_event_hook = (rl_hook_func_t *)NULL;
rl_hook_func_t *rl_signal_event_hook = (rl_hook_func_t *)NULL;
rl_hook_func_t *rl_timeout_event_hook = (rl_hook_func_t *)NULL;
```

- Findings:
  - Bash sets `rl_signal_event_hook` to its internal `bash_event_hook` at `bashline.c:658`.
    Bash does not set `rl_event_hook` or `rl_timeout_event_hook`;
    the source search found only their definitions in `lib/readline/input.c:95-101` and readline's own use of them.
    `rl_event_hook` would call a function periodically in `rl_read_key`
    (`lib/readline/input.c:798-818`),
    but Bash leaves it NULL.
  - `bash_event_hook` is installed by signal handlers at `sig.c:580-583`,
    `sig.c:735-738` and `trap.c:617-621`.
    Readline calls `rl_signal_event_hook` after an interrupted read at `lib/readline/input.c:968-973`,
    and for a SIGWINCH at `lib/readline/signals.c:144-145`.
    `bash_event_hook` calls `check_signals_and_traps` at `bashline.c:5019`,
    which can call `run_pending_traps` at `trap.c:683`.
  - Therefore Bash runs no hook and no trap on its own while readline waits.
    A trapped signal can cause Bash's signal handler to set the event hook,
    after which a pending trap can run through `bash_event_hook`.
    A SIGWINCH can also cause readline's own `rl_resize_terminal`
    and a last-line redraw (`lib/readline/signals.c:129-146`,
    `lib/readline/terminal.c:429-442`).
  - `bash_event_hook` checks terminating signals,
    interrupt state,
    read timeout and `first_pending_trap`
    (`bashline.c:4973-5020`).
    `TMOUT` sets a SIGALRM handler in `eval.c:396-409` and
    `alrm_catcher` writes the timeout message and calls `bash_logout` at `eval.c:255-266`;
    that is a shell timeout path,
    not a generic prompt-segment hook.
  - Bash sets `rl_startup_hook` only for line re-editing at `bashline.c:711-723`,
    and the read builtin sets it at `builtins/read.def:1308`.
    Readline runs `rl_startup_hook` at setup (`lib/readline/readline.c:408-416`,
    `:437`) and `rl_pre_input_hook` at `lib/readline/readline.c:471-472`.
    Bash leaves `rl_pre_input_hook` unset for the normal prompt.
    These are setup hooks,
    not hooks during the key wait.
- Outcome:
  source read;
  no timer or completion hook exists for prompt segments while readline waits.
  Only a signal path can reach a Bash trap or the readline signal event hook.

## PS1 re-expansion and changed-prompt redraw

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3.
- Claim and decision relevance:
  if a background process computes a segment,
  nothing may re-expand `PS1` or redraw readline's cached prompt with a changed prompt short of a new prompt.
- Base gate or overlay:
  hard-constraint evidence record for asynchronous segments.
- Status:
  source read.
- Primary source:
  `parse.y`,
  `eval.c`,
  `print_cmd.c`,
  `subst.c`,
  `lib/readline/readline.c`,
  `lib/readline/callback.c`,
  `lib/readline/display.c`.
- Source excerpts:

```text
# parse.y:1689-1693
#if 0
      /* Reset the prompt to the decoded value of prompt_string_pointer. */
      reset_readline_prompt ();
#endif
```

```text
# parse.y:5969-5996
#if 0
#if defined (READLINE)
static void
reset_readline_prompt (void)
{
...
}
#endif /* READLINE */
#endif /* 0 */
```

```c
// lib/readline/readline.c:377
  rl_set_prompt (prompt);
```

```c
// lib/readline/display.c:3506-3535
/* Redisplay the current line after a SIGWINCH is received. */
void
_rl_redisplay_after_sigwinch (void)
{
...
  /* Redraw only the last line of a multi-line prompt. */
  t = strrchr (rl_display_prompt, '\n');
  if (t)
    redraw_prompt (++t);
  else
    rl_forced_update_display ();
}
```

- Findings:
  - `prompt_again` is the only path that decodes the current prompt from `PS1` at `parse.y:6143-6183`.
    The `rg -n 'prompt_again \(' parse.y` search found call sites only at parser prompt points and `handle_ignoreeof`:
    `parse.y:2329`,
    `:2723`,
    `:2845`,
    `:3072`,
    `:3920`,
    `:5071`,
    `:5713`,
    `:6962` and `:7145`.
    No signal handler,
    redisplay function or input hook calls it.
  - `decode_prompt_string` has callers for `PS1`,
    `PS2`,
    `PS0` and `PS4` prompt decoding (`parse.y:6159`,
    `eval.c:168`,
    `print_cmd.c:463`) and for `${var@P}` at `subst.c:8769`.
    `PS0` is decoded after a line is accepted and before execution,
    not while the user types (`eval.c:159-176`).
  - The disabled `reset_readline_prompt` block is behind `#if 0`
    (`parse.y:5969-5996`),
    and its call is also behind `#if 0` (`parse.y:1689-1693`).
    Nothing re-decodes `PS1` after readline starts waiting.
  - `rl_set_prompt` is called by `readline()` at `lib/readline/readline.c:377`;
    Bash calls `readline` per input line at `parse.y:1680`.
    `rl_set_prompt` is also called by readline's callback handler at `lib/readline/callback.c:108`;
    Bash does not use readline callback mode for the prompt.
    No Bash path calls `rl_set_prompt` while the key wait is active.
  - SIGWINCH redraw uses cached `rl_display_prompt` and the last prompt line
    (`lib/readline/display.c:3506-3535`);
    `redraw_prompt` sets `local_prompt_prefix` to NULL at `lib/readline/display.c:3484-3503`.
    It does not re-run `decode_prompt_string`.
  - A shell function cannot call readline's C redisplay functions directly.
    A `bind -x` command can cause the shell to redraw after the function returns (`bashline.c:4706-4713`),
    but with the cached prompt string.
    A `redraw-current-line` key binding also uses the cached display state.
- Outcome:
  source read;
  nothing short of a new prompt re-expands `PS1`,
  and readline redraws with a changed prompt only when a new prompt string
  is supplied or a future repaint writes the terminal itself.
  The runtime record shows forced redisplay and completion listing reprinting the cached prompt
  and Ctrl+L clearing the screen to the last line
  (experiment record lines 504 to 512,
  553 to 562 and 1028 to 1038).

## Right-aligned part when it does not fit

- Candidate and version:
  GNU Readline 8.3 bundled in GNU Bash 5.3.
- Claim and decision relevance:
  the owner expects a segment that does not fit to move as a whole,
  asks for the layout to be declared,
  and mentions wrapping the entire clock.
- Base gate or overlay:
  hard-constraint fit and replacement parity evidence.
- Status:
  source read;
  runtime evidence in section "Runtime evidence:
  repaint of a prompt's first line under plain readline";
  declarative layout is not shown.
- Primary source:
  `lib/readline/display.c`,
  `parse.y` and `bashline.c`.
- Search record:
  the search command

```bash
# run in the upstream source root
rg -n -i '\b(rprompt|right[ _-]?prompt|right[ _-]?align|rightmargin)\b' \
  lib/readline parse.y bashline.c --glob '!*.orig' --glob '!doc/**'
```

exited with no matches.
Bash prompt variables read by `prompt_again` are only `PS1`,
`PS2` and `PS0` at `parse.y:6147-6153`.
- Source excerpts:

```c
// lib/readline/display.c:1017-1039
  /* what if lpos is already >= _rl_screenwidth before we start drawing the
     contents of the command line? */
  if (lpos >= _rl_screenwidth)
    {
      temp = 0;

      /* first copy the linebreaks array we computed in expand_prompt */
      while (local_prompt_newlines[newlines+1] != -1)
	{
	  temp = local_prompt_newlines[newlines+1];
	  CHECK_INV_LBREAKS ();
	  inv_lbreaks[++newlines] = temp;
	}  
...
      lpos -= (_rl_screenwidth * newlines);
    }
```

```c
// lib/readline/display.c:501-525
	  if (invflset == 0 && physchars >= _rl_screenwidth)
	    {
	      invfl = ninvis;
	      invflset = 1;
	    }

	  if (physchars >= (bound = (newlines + 1) * _rl_screenwidth) && local_prompt_newlines[newlines+1] == -1)
	    {
	      int new;
	      if (physchars > bound)		/* should rarely happen */
		{
...
		  new = r - ret - (physchars - bound);	/* XXX */
		}
	      else
	        new = r - ret;
	      local_prompt_newlines[++newlines] = new;
	      local_prompt_invis_chars[newlines - 1] = ninvis - lastinvis;
	      lastinvis = ninvis;
	    }
```

```c
// lib/readline/display.c:1278-1280
  if (_rl_horizontal_scroll_mode == 0 && _rl_term_up && *_rl_term_up)
    {
      int nleft, pos, changed_screen_line, tx;
```

- Findings:
  - Readline has no right-aligned prompt field,
    segment identifier or whole-segment overflow policy.
    The prompt is one string,
    and the readline prompt state has only a prefix and last line
    (`local_prompt_prefix` and `local_prompt`,
    `lib/readline/display.c:625-657`).
  - A right-aligned part built from spaces in `PS1` is ordinary visible prompt text.
    `expand_prompt` counts its visible characters and records breakpoints at
    `_rl_screenwidth` at `lib/readline/display.c:501-525`.
    `rl_redisplay` copies those breakpoints into `inv_lbreaks` at `lib/readline/display.c:1017-1039`,
    and wraps ordinary text by `CHECK_LPOS` at `lib/readline/display.c:958-993` and `:1172-1180`.
  - The prefix before the final newline is emitted as raw bytes at `lib/readline/display.c:898-899`;
    readline does not apply segment placement,
    hiding or whole-segment relocation to it.
  - With `_rl_term_up` absent,
    readline enters horizontal-scroll display at `lib/readline/display.c:1278` and `:1588-1685`;
    that scrolls the line rather than aligning or moving a right segment.
  - A repaint of our own would have to compute terminal width and place or wrap each segment as a unit.
    Readline's own code does not expose a segment list or right-prompt layout;
    this repaint has no implementation in this repository.
- Outcome:
  source read;
  the shipped candidate does not move a non-fitting right-aligned part as a whole and has no right-prompt feature;
  the runtime prototype moved a clock segment whole to a reserved second row
  and truncated a single segment wider than the window,
  while its layout is Python code rather than the declarative layout the owner asks for;
  see section "Runtime evidence:
  repaint of a prompt's first line under plain readline".
  This is not a full pass for the declarative layout.

## Runtime evidence: repaint of a prompt's first line under plain readline

- Candidate and version:
  installed context Bash `5.3.20-3` linked to system readline `8.3.6-1.1`;
  the experiment container recorded the same `bash 5.3.20-3`,
  `GNU bash, version 5.3.20(1)-release (x86_64-pc-linux-gnu)`,
  `readline 8.3.6-1.1`,
  `/usr/bin/bash` linked to `libreadline.so.8`,
  `tmux 3.8a`,
  and `TERM=screen-256color`.
- Claim and decision relevance:
  this is the runtime answer to the repaint question the source evidence left pending;
  it decides the hard-constraint fit for independent asynchronous segments,
  whole-segment wrap,
  the owner's acceptance of broken display,
  and the limits of the line editor kept with a repaint of our own.
- Base gate or overlay and status:
  hard-constraint fit,
  runtime evidence record;
  the gate outcome is pass with recorded limits in section "Hard-constraint fit".
- Primary source:
  [`doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md`](../planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md),
  read whole on 2026-12-20,
  at commits `e3531a5443f` and `bd6b52a9545`.
  This evidence task did not run the prototype;
  the runtime record is the source.
- Experiment provenance and command context:
  the experiment ran in a container with `podman run` limits of one CPU,
  one GiB of memory,
  a process limit,
  and `--rm`,
  on image `docker.io/cachyos/cachyos-v4:latest`
  with image ID `0ea3e31874ba3bbdb924f792f5bbd4499b315e454b1d05984966fe8b49021c8d`
  (experiment record lines 26 to 31).
  It started each case in its own tmux server and pane,
  with a throwaway `HOME`,
  a two-line `PS1`,
  and a background Python writer or direct per-segment writers;
  it sent keys with `tmux send-keys` and read screens with `tmux capture-pane`
  (experiment record lines 38 to 43).
  Command fragments are recorded at experiment record lines 262 to 271;
  the host working directory,
  per-command exit statuses and total elapsed time are not stated in that record,
  while each case records relative times and its capture.
  The experiment states that it touched no host shell file,
  installed nothing on the host,
  ran no interactive shell in the owner's session,
  and left no live prototype process or tmux session after each case
  (experiment record lines 54 to 58).
- Runtime results by case:
  - Segments finishing at different times while typing:
    right;
    each segment appeared when its result file appeared,
    without disturbing the typed line or cursor,
    and typing continued
    (experiment record lines 286 to 326).
  - Direct per-segment writers at fixed columns:
    right for fixed precomputed columns;
    the two simultaneous writers did not garble each other in one `os.write` call,
    and this shape has no layout owner
    (experiment record lines 328 to 357).
  - Segment finishing after Enter and after the next prompt:
    wrong and mending at the next prompt;
    the old writer painted old values on the new prompt's first line at row 4,
    with its prompt at row 5,
    while typing still worked on row 5;
    the next prompt had clean rows 6 and 7,
    and a per-prompt design must cancel or clear the old writer
    (experiment record lines 359 to 416).
  - Segment finishing while a command prints output:
    wrong and mending at the next prompt;
    the writer replaced `out-2` with the old first line plus the late segment
    and lost `out-2` permanently,
    while output continued on the rows after it
    (experiment record lines 418 to 478).
  - Clear screen through Ctrl+L:
    wrong and mending itself;
    Ctrl+L cleared the screen and readline redrew only its last prompt line at row 2,
    so the first line vanished while row 2 kept `$`;
    a later segment repainted row 1,
    and without another result row 1 would stay blank until the next prompt
    (experiment record lines 480 to 514).
  - Completion listing through Tab twice:
    wrong and mending itself;
    the listing made readline reprint its multiline prompt:
    old first line stayed at row 1,
    the list sat at row 3,
    row 4 was the blank reserved row,
    and the redrawn prompt sat at row 5;
    a later segment repainted row 4 with `LEFT | RIGHT`,
    restoring its attachment to the new prompt at row 5
    (experiment record lines 516 to 565).
  - History search through Ctrl+R:
    right;
    history search replaced only row 2,
    the writer repainted row 1 without disturbing it,
    and the new prompt had a blank first line and `$`
    (experiment record lines 567 to 603).
  - Typed line long enough to wrap:
    wrong and mending at Ctrl+U and at the next prompt;
    the writer's cursor was on continuation row 3,
    it moved up one row to prompt row 2,
    and painted the segment line over the typed line instead of row 1;
    Ctrl+U cleared the line and erased the misplaced segment text,
    while row 1 retained only `LEFT`
    (experiment record lines 605 to 648).
  - Multi-line command and PS2 continuation:
    wrong and mending at the next prompt;
    the writer moved from PS2 row 3 up to row 2
    and replaced the displayed command text with the segment line;
    the shell input buffer was unaffected and the command printed `one` and `two`
    (experiment record lines 650 to 698).
  - Change of window size:
    wrong after the second segment and mending at the next prompt;
    the resize itself kept the first line and `$ typed` intact at 30 columns,
    readline redrew its last line,
    and tmux showed no reflow of row 1;
    the writer wrote a joined 32-character row raw,
    wrapped `89` into prompt row 2,
    and erased `$ typed`
    (experiment record lines 700 to 745).
  - Prompt at the bottom row:
    wrong and mending at the next prompt;
    the short first segment painted on row 7 without scrolling,
    the 95-character segment wrapped into prompt row 8 and erased the prompt,
    and the 205-character segment wrapped through both bottom rows and scrolled the screen
    (experiment record lines 747 to 829).
  - First line wider than the window in raw single layout:
    wrong and mending at the next prompt;
    the raw row wrapped onto prompt row 2,
    erased `$`,
    and later typing inserted into wrapped text
    (experiment record lines 830 to 875).
  - Whole-segment wrap with two reserved rows:
    right;
    row 1 held `USER` and `GIT`,
    row 2 held the entire clock segment on its own line,
    prompt row 3 and typed `echo ok` stayed intact,
    and the next prompt reserved rows 5 and 6 blank with `$` at row 7
    (experiment record lines 876 to 920).
  - Whole-segment wrap with one reserved row:
    wrong and mending at the next prompt;
    the second layout row landed on readline's prompt row 2 and erased `$`,
    and typing inserted into `CLOCK`
    (experiment record lines 921 to 962).
  - Single segment wider than the window:
    wrong and mending at the next prompt;
    the writer truncated a 58-character segment to 39 characters
    and lost the last 19 characters,
    because a whole-segment layout cannot fit a segment wider than a row
    (experiment record lines 964 to 994).
  - Forced redisplay through `bind -x`:
    returning 0 was right and left both rows intact;
    returning 124 was wrong and mended at the next prompt;
    the forced redisplay reprinted the cached multiline prompt prefix,
    a newline,
    created blank row 2 and pushed `$` to row 3,
    while the first line `LEFT` stayed at row 1,
    separated from the prompt by blank row 2;
    the next prompt had a clean blank first line at row 4 and `$` at row 5
    (experiment record lines 996 to 1043).
- Answer excerpt:

```text
# doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md:1061-1079
What breaks it:
- Any cursor away from the prompt row,
  such as a wrapped input line or a PS2 continuation prompt,
  makes the relative move up hit the wrong row.
- Any extra line inserted or removed by readline,
  such as a completion listing or a forced redisplay,
  detaches the first line from the prompt row.
- Printing a first-line row wider than the window wraps into the prompt row
  or scrolls the screen at the bottom,
  and readline does not know its rows moved.
- Ctrl+L clears the first line and readline redraws only its last line;
  the first line returns on the next segment repaint or next prompt.
- After Enter,
  the writer still anchors to the cursor during command output or on the new prompt,
  so a late old segment overwrites output or paints stale values on the new prompt.
- `bind -x` returning 124 takes the forced redisplay path,
  reprinting the cached prefix newline and shifting the prompt row.
- A single segment wider than the window cannot be moved whole to any row;
  the prototype truncated it.
```

- Corroboration and counterevidence:
  the runtime record confirms the plain asynchronous segment case,
  the history-search case,
  the two-reserved-row whole-segment wrap,
  and the limits named in the experiment record.
  Its limits are real limits of this evidence:
  `tmux` capture is not OdyTTY 0.17.5;
  only Bash `5.3.20-3` with system readline `8.3.6-1.1` was run;
  the writer polls result files every 10 ms and does not handle `SIGWINCH` itself;
  each writer writes in one `os.write` call and concurrent keystroke echoes were not stress-tested;
  segment results arrived in configured order;
  the `before-enter` hook was not run and the `bind -x` test used a synthetic function returning 124;
  and the question was tested with a Python process on the same pty,
  not with a shell function or replacement line editor
  (experiment record lines 71 to 95).
  The owner's new words at owner requirement record lines 41 to 53
  add that wrapping a whole segment binds the finished prompt,
  that the layout is to be declared with flexbox as inspiration and not a model to copy,
  and that `before-enter` keeps working in full under a replaced readline;
  the prototype's layout is Python code and the `before-enter` hook was not run,
  so those two items are not shown by the runtime record.
- Where the runtime record disagrees with the source reading:
  the source reading said a forced redisplay can reprint `local_prompt_prefix`
  and could overwrite a background mutation of line one.
  The runtime record reports that a forced display through `bind -x` returning 124
  reprinted the cached multiline prompt prefix newline,
  created blank reserved rows and shifted the prompt row down,
  while the painted first line `LEFT` stayed at row 1,
  separated from the prompt by a blank row;
  it did not report a stale first line replacing `LEFT`.
  The experiment itself explains the difference at experiment record lines 64 to 66:
  its blank newline prefix made a forced redisplay shift the prompt row,
  while a prefix holding placeholder text would reprint that placeholder.
  The completion listing showed the same multiline prompt reprint with a blank reserved row
  and a moved prompt row
  (experiment record lines 553 to 562).
  The source reading's SIGWINCH statement agreed:
  the resize redrew the last prompt line and kept the first line in tmux
  (experiment record lines 731 to 736).
  The source reading did not record Ctrl+L behavior;
  the runtime record shows it clears the screen and redraws only the last prompt line
  (experiment record lines 504 to 512).
- Outcome:
  runtime experiment record read;
  independent asynchronous segment repaint works for the plain reserved-row case,
  whole-segment wrap works with enough reserved rows,
  and the wrong display cases are recorded with their limits;
  the declarative layout and full `before-enter` path remain unshown.
  No heavy execution was run by this evidence task itself.

## Shell function before an accepted line and before-enter

- Candidate and version:
  GNU Bash 5.3 with bundled GNU Readline 8.3;
  repository `before-enter` hook at
  `package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash`.
- Claim and decision relevance:
  `before-enter` currently warns about or rewrites a typed command before acceptance through readline's `bind -x`;
  the owner now requires `before-enter` to keep working in full under a replaced readline,
  covering rewriting,
  warning,
  asking and refusing.
- Base gate or overlay:
  replacement parity evidence;
  owner requirement resolved at owner requirement record lines 49 to 53.
- Status:
  source read;
  owner requirement resolved;
  the hook was not executed by the runtime experiment.
- Primary source:
  `bash.1:9157-9193`,
  `bashline.c:4603-4715`,
  `bashline.c:4897-4906`,
  repository hook file,
  and
  [`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md`](../planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md),
  section "The hooks".
- Source excerpts:

```text
# bash.1:9157-9193
.B \-x \fIkeyseq\fP[: ]\fIshell\-command\fP
Cause \fIshell\-command\fP to be executed whenever \fIkeyseq\fP is
entered.
...
When \fIshell\-command\fP is executed, the shell sets the
...
.B READLINE_LINE
variable to the contents of the \fBreadline\fP line buffer and the
...
If the executed command changes the value of any of
.BR READLINE_LINE ,
.BR READLINE_POINT ,
or
.BR READLINE_MARK ,
those new values will be reflected in the editing state.
```

```c
// bashline.c:4656-4697
  v = bind_variable ("READLINE_LINE", rl_line_buffer, 0);
...
  v = bind_int_variable ("READLINE_POINT", value, 0);
...
  r = parse_and_execute (savestring (cmd), "bash_execute_unix_command", pflags);
...
  v = find_variable ("READLINE_LINE");
  maybe_make_readline_line (v ? value_cell (v) : 0);

  v = find_variable ("READLINE_POINT");
  if (v && valid_number (value_cell (v), &mi))
    readline_set_char_offset (mi, &rl_point);
```

```c
// bashline.c:4710-4713
  if (ce && r != 124)
    rl_redraw_prompt_last_line ();
  else
    rl_forced_update_display ();
```

```bash
# package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:152-160
  # Enter now types two keys nobody has:
  # the first runs the check,
  # and the second does what the check decided.
  # bash remembers the last argument of a command in `$_`,
  # and the check hands it back by having it as its own last argument.
  for index in "${!__before_enter_maps[@]}"; do
    bind -m "${__before_enter_maps[index]}" -x "\"\\e[99$index;0~\": __before_enter_check $index \"\$_\""
    bind -m "${__before_enter_maps[index]}" "\"${__before_enter_keys[index]}\": \"\\e[99$index;0~\\e[99$index;1~\""
  done
```

- Findings:
  - The pre-accept mechanism is `bind -x`.
    The `bind` builtin saves a shell command in the command keymap at
    `bashline.c:4897-4906` and binds its key sequence to `bash_execute_unix_command`.
    When the key sequence is entered,
    Bash sets `READLINE_LINE`,
    `READLINE_POINT`,
    `READLINE_MARK` and optionally `READLINE_ARGUMENT` at `bashline.c:4656-4678`,
    runs the shell command with `parse_and_execute` at `bashline.c:4688`,
    and reads the variables back into readline's line buffer and point at `bashline.c:4692-4701`.
  - A shell function bound with `bind -x` can replace the line by setting `READLINE_LINE` and `READLINE_POINT`;
    the `bash.1:9185-9193` documentation states that those changes are reflected in the editing state.
  - The function cannot accept the line by setting a return value.
    Acceptance is the readline `accept-line` command,
    normally bound to Enter.
    Bash's own `before-enter` hook therefore binds Enter and Ctrl+J to a two-key readline macro:
    the first key runs the check through `bind -x`,
    and the second key is bound to the saved accept command or to redraw.
    The key maps and keys are at hook lines 18 to 21,
    the check function is at lines 57 to 65,
    the macro binding is at lines 152 to 160,
    `README_LINE` replacement and run/drop cases are at lines 107 to 116,
    and `PROMPT_COMMAND` and `PS0` setup is at lines 163 to 173.
  - To refuse a line,
    the hook keeps the line at the prompt by having the second key draw the
    line again at hook line 60 and lines 110 to 116;
    it does not run the typed line in that case.
    A blank line or the `drop` case stays at the prompt.
    The hook records no line state between commands;
    `__before_enter_prior` and prompt flags are shell variables at lines 5 to 17 and 137 to 140.
  - No Bash or readline API for a generic pre-accept shell function with a refusal return was found.
    `rl_signal_event_hook` is a signal path,
    not an accept hook.
  - The owner answered `before-enter` under a replaced readline with "In full",
    which covers rewriting,
    warning,
    asking and refusing,
    at owner requirement record lines 49 to 53.
    The candidate keeps readline,
    so the repository's existing `bind -x` hook path and its two-key macro remain present;
    the runtime experiment did not run that hook,
    and used a synthetic `bind -x` function instead
    (experiment record lines 92 to 93).
    The synthetic function returning 0 left both prompt rows intact;
    one returning 124 took the forced redisplay path and shifted the prompt row
    (experiment record lines 1028 to 1043).
    The full `before-enter` path under the repaint was not shown by the experiment.
- Outcome:
  source read;
  `bind -x` can replace a line and a two-key readline macro can accept,
  redraw or refuse it;
  no generic pre-accept shell API exists beyond key bindings;
  the owner requires `before-enter` in full under a replaced readline,
  the candidate keeps readline and its `bind -x` path,
  and the runtime experiment did not run the hook.

## Terminal features

- Candidate and version:
  GNU Readline 8.3 bundled in GNU Bash 5.3;
  installed context Bash `5.3.20-3`,
  `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the line editor and the proposed repaint both depend on terminal features;
  the deployment terminal is OdyTTY 0.17.5.
- Base gate or overlay:
  platform and terminal evidence record.
- Status:
  source read;
  OdyTTY 0.17.5 and the repaint not probed.
- Primary source:
  `lib/readline/terminal.c`,
  `lib/readline/rltty.c`,
  `lib/readline/signals.c`,
  `lib/readline/display.c`,
  `lib/readline/rlprivate.h` and `lib/readline/readline.c`.
- Source excerpts:

```c
// lib/readline/terminal.c:452-493
static const struct _tc_string tc_strings[] =
{
...
  { "ce", &_rl_term_clreol },
  { "cl", &_rl_term_clrpag },
  { "cr", &_rl_term_cr },
...
  { "nd", &_rl_term_forward_char },
...
  { "up", &_rl_term_up },
...
};
```

```c
// lib/readline/terminal.c:706
  _rl_term_autowrap = TGETFLAG ("am") && TGETFLAG ("xn");
```

```c
// lib/readline/rltty.c:520-552
  _rl_echoing_p = (oldtio.c_lflag & ECHO);
...
  tiop->c_lflag &= ~(ICANON | ECHO);
...
  tiop->c_cc[VMIN] = 1;
  tiop->c_cc[VTIME] = 0;
```

```c
// lib/readline/rltty.c:676-680
  if (_rl_enable_bracketed_paste)
    {
      fprintf (rl_outstream, BRACK_PASTE_INIT);
      nprep |= TPX_BRACKPASTE;
    }
```

```c
// lib/readline/rlprivate.h:361-372
#ifndef BRACKETED_PASTE_DEFAULT
#  define BRACKETED_PASTE_DEFAULT	1	/* XXX - for now */
#endif
...
#define BRACK_PASTE_INIT	"\033[?2004h"
#define BRACK_PASTE_FINI	"\033[?2004l\r"
```

- Findings:
  - Readline needs a terminal file descriptor and POSIX termios handling.
    `prepare_terminal_settings` changes canonical and echo flags and sets
    `VMIN` and `VTIME` at `lib/readline/rltty.c:520-552`;
    `rl_prep_terminal` writes the prepared settings at `lib/readline/rltty.c:663-684`,
    and `rl_deprep_terminal` restores them at `lib/readline/rltty.c:691-729`.
  - Readline reads terminfo or termcap through `tgetent` and `tgetstr` at
    `lib/readline/terminal.c:445-520` and `:627-695`.
    Its capability table includes `ce`,
    `cl`,
    `cr`,
    `ho`,
    `up`,
    `nd`,
    `le`,
    insert and delete character controls,
    keypad and arrow-key strings
    (`lib/readline/terminal.c:452-493`).
    If terminal lookup fails,
    it falls back to 79 by 24 dimensions and a carriage return at `lib/readline/terminal.c:630-691`.
  - Normal multi-line display requires the `up` cursor-movement capability;
    `rl_redisplay` checks `_rl_term_up` at `lib/readline/display.c:1278` and otherwise enters horizontal scroll.
    It uses `cr` for column zero and `ce` for clearing in places such as `bashline.c:4647-4654`.
    The autowrap capability is `am` and `xn` at `lib/readline/terminal.c:706`.
  - Readline reads terminal dimensions through `TIOCGWINSZ` or `tcgetwinsize` at `lib/readline/terminal.c:288-335`,
    with `COLUMNS` and `LINES` fallback when the kernel dimension is zero.
    It catches SIGWINCH by default (`rl_catch_sigwinch = 1` at `lib/readline/signals.c:84`) and resizes through
    `lib/readline/terminal.c:428-442`.
  - Readline enables bracketed paste by default on terminals it classifies
    as ANSI:
    `BRACKETED_PASTE_DEFAULT` is 1 at `lib/readline/rlprivate.h:361-362`,
    initialized at `lib/readline/readline.c:326`,
    written at `lib/readline/rltty.c:676-680` and `:703-712`,
    and disabled for a non-ANSI terminal at `lib/readline/terminal.c:736-743`.
    A terminal without bracketed paste does not prevent editing,
    but readline still emits `\033[?2004h` and `\033[?2004l\r` unless `enable-bracketed-paste` is turned off
    (`lib/readline/bind.c:1887`).
  - Readline's capability table does not include cursor save or restore
    (`sc` or `rc`),
    and the source search found no `sc` or `rc` capability use in the display code.
    The repaint's cursor save and restore sequence is an additional terminal dependency supplied by our own code;
    the runtime experiment used DEC save and restore in tmux,
    and OdyTTY was not probed.
  - The installed terminal OdyTTY 0.17.5 was not run or probed;
    no compatibility claim is made from this readme or from a README snapshot.
- Outcome:
  source read;
  readline needs a termios tty,
  window-size reporting and SIGWINCH,
  terminfo capabilities for cursor movement and clearing,
  and by default emits bracketed-paste control sequences.
  The runtime experiment tested DEC save and restore in tmux only;
  OdyTTY compatibility remains untested.

## License, dependency surface and provenance details

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3;
  installed `bash 5.3.20-3`,
  `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the skill's open-source gates ask for license text,
  runtime and transitive dependencies,
  lifecycle scripts,
  native artifacts,
  and same-author packages.
- Base gate or overlay:
  open-source technology gate,
  license and dependency surface.
- Status:
  source and package metadata read;
  pass with the limits already named.
- Primary source:
  `README:22-25`,
  `COPYING:1-4`,
  `lib/readline/COPYING:1-4`,
  `configure.ac:115-117`,
  `configure.ac:579-635`,
  `lib/readline/Makefile.in:1-120`,
  repository `LICENSE:1-5`,
  `package/linter/monochromatic-lint/Cargo.toml:6`,
  `pacman -Qi bash`,
  `pacman -Qi readline`,
  and `readelf --dynamic` outputs.
- Findings:
  - License:
    GPL-3.0-or-later for Bash and readline
    (`README:22-25`,
    `COPYING:1-4`,
    `lib/readline/COPYING:1-4`);
    repository license LGPL-3.0-or-later
    (`LICENSE:1-3`,
    `package/linter/monochromatic-lint/Cargo.toml:6`);
    the repository decision record at lines 77 to 81 states the combination rule.
  - Installed dependency surface:
    Bash depends on `readline`,
    `libreadline.so=8-64`,
    `glibc` and `ncurses`;
    readline depends on `glibc`,
    `libncursesw.so=6-64` and `ncurses`;
    Bash ELF lists `libreadline.so.8` and `libc.so.6`;
    readline ELF lists `libncursesw.so.6` and `libc.so.6`.
    No other package dependency appears in those metadata records.
  - Upstream build dependency surface:
    `configure.ac:115-117` offers `--with-curses` or termcap;
    `configure.ac:579-612` offers `--with-installed-readline` or the bundled `lib/readline`.
    `lib/readline/Makefile.in:73-78` compiles the C sources with the normal compiler variables.
    No npm,
    Python,
    Wasm or downloaded artifact dependency exists in the readline source build path.
  - Lifecycle scripts:
    no `package.json`,
    npm lifecycle or downloaded binary step exists in the upstream Bash tree.
    `configure` and `make` are autotools build steps,
    not lifecycle scripts of a package manager.
  - Same-author dependency:
    bundled readline is part of the same GNU Bash source tree and has the same maintainer;
    the installed `readline` package is a separate distro package of the same GNU project.
  - Optional security/audit code:
    readline contains a conditional Linux audit TTY socket at `lib/readline/util.c:519-545`,
    guarded by compile-time macros;
    no credential or ordinary network client path is in the prompt display path.
- Outcome:
  pass on license and dependency surface,
  with the installed-library source and distro build recipe limits recorded.

## Production source, tests and CI

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3.
- Claim and decision relevance:
  the skill asks for production source paths,
  unit,
  integration,
  end-to-end,
  property,
  fuzz and mutation evidence,
  platform and feature matrices,
  CI jobs and coverage.
- Base gate or overlay:
  open-source technology gates,
  tests and CI.
- Status:
  source and tree read;
  no tests or CI jobs executed.
- Primary source:
  upstream `tests/` tree,
  `Makefile.in:1079-1083`,
  `tests/README:1`,
  `tests/run-all:61-68`,
  and the upstream tree file list.
- Source excerpts:

```text
# tests/README:1
Type `sh run-all'.
```

- Findings:
  - The test tree has 726 files:
    83 `*.tests` scripts,
    87 `*.right` expected outputs and 451 `*.sub` fragments.
    `make test` copies test support programs and runs `tests/run-all`
    (`Makefile.in:1079-1083`);
    `tests/run-all` runs every `run-*` script (`tests/run-all:61-68`).
  - The test scripts cover shell parsing,
    expansion,
    builtins,
    traps,
    history and read builtin behavior;
    `tests/new-exp10.sub` includes prompt expansion via `${NPS1@P}`.
    A search for `bind -x`,
    `READLINE_LINE`,
    `PROMPT_COMMAND` and a readline display prompt test found no interactive display test in `tests/`:
    `tests/new-exp10.sub` tests prompt decoding,
    and `tests/array.tests`,
    `tests/history7.sub` and `tests/read7.sub` only use `PS1` or readline timeouts.
    There is no test in `tests/` for a two-line prompt repaint or a background write to the terminal.
  - `lib/readline` has no dedicated test directory in the Bash tree;
    the `rg --files lib/readline | rg -i 'test|fuzz|bench'` search found
    only `lib/readline/examples/rl-callbacktest.c` and `lib/readline/examples/rltest.c`.
  - No CI configuration files were found in the upstream tree:
    a `rg --files --hidden` search for `.github`,
    `.gitlab`,
    `.cirrus`,
    `.travis`,
    Azure Pipelines,
    Jenkinsfile and Buildkite paths returned no matches.
    The test harness is the shell test target in `Makefile.in`.
  - Fuzzing and mutation search:
    a targeted search for fuzz,
    afl,
    libfuzzer,
    mutation,
    sanitizer,
    proptest and quickcheck found no harness in the shell source;
    the only matches were unrelated `-fuzz` image flags in `examples/complete/bash_completion`.
    Upstream commit messages mention bugs found through fuzzing,
    including the 2025-12-30 commit in section "Maintenance sample";
    those are history,
    not a fuzz harness or CI wiring in this tree.
  - Coverage configuration and published coverage reports were not found in the tree;
    no coverage report was read.
- Outcome:
  tests and test harness source are inspectable;
  no test or CI job was run,
  and no test covers the proposed repaint.
  This is a gap for runtime validation,
  not a hard-gate failure.

## Source quality

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3.
- Claim and decision relevance:
  the skill asks for source quality,
  module and file size,
  type strictness,
  lint policy,
  generated-code boundaries,
  native safety boundaries,
  syntax-boundary tests,
  unreachable-state handling and error propagation.
- Base gate or overlay:
  open-source technology gate,
  source quality.
- Status:
  source read.
- Primary source:
  `Makefile.in:194-201`,
  `lib/readline/*.c`,
  `lib/readline/*.h`,
  `lib/readline/display.c`,
  `lib/readline/input.c`,
  `lib/readline/signals.c`,
  `parse.y`.
- Findings:
  - Language and type strictness:
    the relevant readline and Bash code is C,
    not TypeScript or Rust;
    there is no TypeScript type system or strict compiler mode.
    Bash's `Makefile.in:194-201` defines `GCC_LINT_FLAGS` with `-Wall`,
    `-Wshadow`,
    `-Wpointer-arith`,
    `-Wcast-qual`,
    `-Wcast-align`,
    `-Wstrict-prototypes`,
    `-Wconversion`,
    `-Wformat`,
    `-Wformat-security`,
    `-pedantic` and `-Werror=incompatible-pointer-types`.
    No separate repository lint policy applies to upstream C.
  - Module and file size:
    the prompt display path is `lib/readline/display.c` at 3,705 lines;
    the whole bundled readline core has 62 `.c` and `.h` files
    and 38,326 lines,
    with 37 `.c` files totaling 34,261 lines and 25 `.h` files totaling 4,065 lines.
  - Control-flow shape:
    a single-threaded C input and display state machine,
    with global line and prompt buffers,
    a keymap dispatcher,
    signal handlers,
    and 32 `goto` tokens across `lib/readline/*.c`.
    `lib/readline/display.c:153-162` describes the two-buffer screen model;
    `lib/readline/readline.c:570-728` is the key loop;
    `lib/readline/display.c:807-1709` is the redisplay function.
  - Error propagation and unreachable state:
    readline uses `xmalloc` and `xfree` wrappers,
    checks `(char *)NULL` returns around terminal lookup,
    and has `abort` or `assert` calls in C source;
    no language-level exception or result-type system is present.
    Bash error paths use its own `internal_error`,
    `sys_error`,
    `programming_error` and longjmp machinery;
    the exact counts are not a gate score here.
  - Generated-code boundary:
    Bash's parser `y.tab.c` is generated from `parse.y`
    and both `parse.y` and `y.tab.c` appear in `Makefile.in:480-487`;
    `configure` is a generated autotools script with `configure.ac` as source.
    The readline core has hand-written C files;
    no generated-code boundary was found inside the prompt display path.
  - Native safety boundary:
    readline is C code compiled into or linked with Bash;
    manual memory and pointer handling is used;
    no Wasm or interpreter sandbox exists in the prompt path.
    The candidate's repaint source does not exist,
    so its safety boundary cannot be measured.
- Outcome:
  source quality is inspectable,
  with manual C memory management and a large display state machine;
  the repaint's source quality is unknown because it has no source.

## Maintenance sample

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3;
  installed context Bash `5.3.20-3`,
  `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the skill asks for recent issues,
  pull requests,
  maintainer actions,
  review,
  releases,
  stale bugs and security reports.
- Base gate or overlay:
  maintenance audit.
- Status:
  upstream history,
  release patches,
  Savannah bug sample and `bug-bash` archive sample read;
  no candidate test run.
- Primary source:
  Savannah Git refs at `https://git.savannah.gnu.org/git/bash.git`;
  `https://ftp.gnu.org/gnu/bash/bash-5.3-patches/`;
  `https://savannah.gnu.org/bugs/?group=bash`;
  `https://lists.gnu.org/archive/html/bug-bash/2026-12/`;
  and `README:52-60`.
- Command and result records:

```text
# git log on fetched origin/devel, 2026-12-20
37 commits since 2025-12-20
37 authored by Chet Ramey
22 of those commits touched lib/readline, parse.y or bashline.c
latest commit 2026-12-11T17:42:21-05:00 by Chet Ramey
```

```text
# git log on fetched origin/master, 2026-12-20
11 commits since 2025-12-20
11 authored by Chet Ramey
latest commit 2026-09-15T11:19:22-04:00
tag bash-5.3 date 2025-07-03T16:15:36-04:00
```

```text
# Savannah bug browse page, accessed 2026-12-20
48 matching items on the default group=bash page
first ten bug pages:
68989 Works For Me, comments 2, chet and bakers
68886 Fixed, comments 5, chet
68885 Wont Fix, comments 3, chet
68814 Wont Fix, comments 2, chet and cubernetes
68745 Fixed, comments 2, chet
68742 Fixed, comments 1, chet
68735 In Progress, comments 1, chet and cubernetes
68734 Wont Fix, comments 4, chet and cubernetes
68722 Wont Fix, comments 5, chet, dearvoid and luckman212
68650 Fixed, comments 7, chet and ilya_the_human
```

```text
# bug-bash archive, 2026-12 index, accessed 2026-12-20
115 messages in the December 2026 archive
28 authored by Chet Ramey
the ten most recent messages include Chet Ramey as author on 4
```

- Findings:
  - Upstream development is active:
    the `devel` branch had 37 commits since 2025-12-20
    and 22 of those touched readline or prompt paths;
    the latest fetched commit is dated 2026-12-11.
    All 37 recent `devel` commits and all 11 recent `master` commits were authored by Chet Ramey.
  - Release maintenance is active:
    Bash 5.3 was tagged 2025-07-03,
    and official patches `bash53-001` to `bash53-020` exist at the GNU FTP directory;
    patch `bash53-020` has an FTP Last-Modified date of 2026-09-14,
    and the installed package was built 2026-12-06.
  - Bug sample:
    the Savannah browse page displayed 48 matching items at access date.
    The first ten bug pages had a maintainer comment by `chet` on every page;
    their statuses were four Fixed,
    four Wont Fix,
    one Works For Me and one In Progress.
    Bug 68989 is a double-free report with a maintainer reply,
    and bug 68742 is an out-of-bounds read report with a Fixed status.
    The tracker is therefore responsive in the sample,
    not abandoned;
    the sample is ten pages and does not establish every older item.
  - Mailing list sample:
    the December 2026 `bug-bash` archive had 115 messages,
    with Chet Ramey on 28;
    the ten most recent messages include him on four.
    The sample is one month and is not a full year count.
  - Security reports and compatibility failures:
    no dedicated security advisory list was searched;
    the Savannah sample includes memory-safety reports and fixes,
    and the upstream commit log includes fuzzing-found fixes.
    The sample does not establish absence of old security reports.
  - Releases:
    no GitHub release or package registry was used;
    the official tag,
    FTP patch set and installed distro package are the release records.
    The installed package is newer than the tag due to distribution patch application.
- Outcome:
  active maintenance with very high maintainer concentration;
  responsive sample on the official Savannah tracker and mailing list;
  no abandonment signal.
  This is a maintenance finding,
  not a hard-gate failure.

## Human-auditability measurements for code running inside the shell

- Candidate and version:
  GNU Bash 5.3 and bundled GNU Readline 8.3;
  installed `bash 5.3.20-3`,
  `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the human-auditability overlay applies to code that runs inside another tool or shell;
  the skill asks for source line counts,
  dependency counts,
  control-flow shape and event or plugin boundaries.
- Base gate or overlay:
  human-auditability overlay.
- Status:
  measured from source;
  pass as an auditability measurement,
  with the repaint unmeasured because it has no source.
- Primary source and commands:
  upstream source tree at tag `bash-5.3` plus patches;
  measurements run with `wc -l` and `find` over named source paths,
  no symlink following,
  working directory the source root.
- Measurement records:

```text
# bundled lib/readline source surface
62 .c and .h files total, 38,326 lines
37 .c files, 34,261 lines
25 .h files, 4,065 lines
largest files: display.c 3,705 lines, bind.c 3,096 lines,
complete.c 3,089 lines, vi_mode.c 2,471 lines, text.c 2,392 lines
```

```text
# Bash prompt and binding path files
parse.y 7,530 lines
subst.c 13,279 lines
bashline.c 5,023 lines
eval.c 423 lines
sig.c 862 lines
builtins/bind.def 428 lines
trap.c 1,676 lines
```

```text
# Installed dependency records
bash ELF shared libraries: libreadline.so.8, libc.so.6
readline ELF shared libraries: libncursesw.so.6, libc.so.6
bash package dependencies: readline, libreadline.so=8-64, glibc, ncurses
readline package dependencies: glibc, libncursesw.so=6-64, ncurses
```

- Findings:
  - Non-test source size:
    bundled readline core is 37 C files and 25 headers,
    38,326 lines;
    the Bash prompt path named in this record adds large files
    (`parse.y`,
    `subst.c`,
    `bashline.c`,
    `eval.c`,
    `sig.c`,
    `builtins/bind.def` and `trap.c`),
    with `parse.y` and `subst.c` alone accounting for 20,809 lines.
    These counts count C and header source,
    not `doc/`,
    `examples/`,
    tests,
    `ChangeLog`,
    `CHANGES` or `NEWS`.
  - Runtime dependency count:
    the installed Bash binary has two direct shared library entries
    (`libreadline.so.8`,
    `libc.so.6`);
    the readline shared library has two direct entries
    (`libncursesw.so.6`,
    `libc.so.6`);
    the package runtime dependency lists are small and shown in the record.
  - Same-author dependency count:
    one same-project dependency for the bundled copy
    (readline inside Bash);
    the installed readline package is the same GNU project,
    distributed as a separate CachyOS package.
  - Event and plugin surface:
    readline exposes global hook function pointers in `lib/readline/readline.h:603-627` and `:701`:
    `rl_startup_hook`,
    `rl_pre_input_hook`,
    `rl_event_hook`,
    `rl_signal_event_hook`,
    `rl_timeout_event_hook`,
    `rl_redisplay_function` and `rl_attempted_completion_function`.
    Bash sets only `rl_signal_event_hook` for its signal path
    and `rl_startup_hook` for line re-editing/read;
    no event bus or per-segment plugin handshake exists in the prompt path.
  - Control-flow shape:
    a global-state C key dispatch and display state machine;
    `lib/readline/display.c` is 3,705 lines,
    and the display function `rl_redisplay` spans `lib/readline/display.c:807` to `:1709`;
    the C source contains 32 `goto` tokens in `lib/readline/*.c`.
  - Credential,
    network,
    filesystem and process concentration:
    readline prompt and display code writes to `rl_outstream` and reads keys from `rl_instream`;
    it reads optional inputrc files at `lib/readline/bind.c:963-980`;
    it contains one conditional Linux audit TTY netlink socket at `lib/readline/util.c:519-545`;
    Bash prompt command substitution forks a child at `subst.c:7258`
    and waits at `subst.c:7449`.
    No credential store or ordinary network client is in readline's prompt display path.
  - Platform and TUI surface:
    readline depends on POSIX termios,
    terminfo/termcap strings,
    `TIOCGWINSZ`-style window size,
    SIGWINCH and terminal escape strings;
    the display state machine is terminal-wide rather than a component tree.
  - Feature breadth versus verifiability:
    readline's feature breadth includes editing modes,
    history,
    completion,
    keymaps,
    macros,
    search,
    undo and terminal display;
    this audit measures the prompt path,
    while the whole readline core is 38,326 lines.
    The candidate repaint would add new source with unknown size.
- Outcome:
  measured;
  the prompt path is inspectable but large and global-state C;
  runtime behavior and repaint code remain unmeasured.

## Replacement parity overlap

- Candidate and version:
  GNU readline 8.3 bundled in GNU Bash 5.3;
  installed context Bash `5.3.20-3` and `readline 8.3.6-1.1`.
- Claim and decision relevance:
  the replacement parity overlay asks for every consumed incumbent responsibility,
  its owner,
  parity checks and retired behavior.
- Base gate or overlay:
  incumbent dependency replacement overlay.
- Status:
  source inventory recorded;
  the repaint runtime experiment is recorded in section "Runtime evidence:
  repaint of a prompt's first line under plain readline";
  no full parity run was performed.
- Primary source:
  upstream Bash and readline source,
  repository `before-enter` hook,
  and owner requirement record.
- Consumed responsibilities:
  - Interactive line editing:
    readline owns the line buffer,
    keymaps,
    insertion,
    deletion,
    movement and editing modes
    (`lib/readline/readline.c`,
    `lib/readline/display.c`,
    `lib/readline/vi_mode.c`).
    Keeping readline preserves this path.
  - Prompt display from `PS1` and `PS2`:
    Bash decodes prompt strings at `parse.y:6143-6183`;
    readline splits the decoded prompt at the final newline into `local_prompt_prefix` and `local_prompt`
    (`lib/readline/display.c:625-657`) and paints it.
    Keeping readline preserves current multiline rendering,
    but not asynchronous per-segment rendering.
  - Right prompt and whole-segment wrap:
    no right-prompt state exists in Bash or readline
    (section "Right-aligned part when it does not fit");
    the current prompt has no right-aligned segment feature;
    the runtime prototype wrapped a clock segment whole to a reserved second row
    and truncated a single segment wider than the window,
    and its layout is not declarative.
  - `before-enter`:
    it depends on readline `bind -x` and a two-key readline macro
    (`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_bash.bash:18-21`
    and `:152-160`);
    keeping readline preserves that mechanism;
    the owner requires `before-enter` to keep working in full under a replaced readline,
    and the runtime experiment did not run the hook.
  - History and completion:
    readline history and completion are part of the kept library;
    Bash owns the history file and completion integration
    (`bashhist.c`,
    `bashline.c`,
    `lib/readline/histfile.c`,
    `lib/readline/complete.c`).
    No parity defect is found in source for keeping them.
  - Terminal interaction:
    readline needs termios,
    terminfo capabilities,
    SIGWINCH and terminfo `up`,
    `ce`,
    `cr`,
    `cl`;
    the proposed repaint adds a cursor save/restore requirement.
  - Security boundary:
    Bash executes user commands by design;
    readline reads and writes the user's terminal;
    no credential or network responsibility is transferred.
- Retired behavior:
  none;
  this candidate keeps Bash and its readline-based line editing.
- Outcome:
  parity inventory recorded;
  no replacement removal is proposed;
  the repaint's runtime limits and the unrun full `before-enter` path remain open;
  no score or recommendation is produced.

## Other readings checked against source

### Flyline run's notes

The Flyline run's notes named `readline-kept-with-a-repaint-of-our-own.md`
were read and checked against the source records in this file.
These readings are rejected or corrected:

- Source counts:
  the note reports 38 `.c` files and 25 `.h` files for readline 8.3 and a total of 38,457 lines.
  In the Bash 5.3 bundled source read here,
  `find` and `wc -l` over the top-level `lib/readline` source files
  (excluding `*.orig`,
  `examples`,
  `doc`,
  `ChangeLog` and data files) give 37 `.c` files and 25 `.h` files,
  38,326 lines total.
  The standalone readline tarball count was not reproduced here;
  the two figures were not combined with the same file set in this evidence.
- Window-size redraw:
  the note says a window-size change rewrites the prompt prefix.
  In `lib/readline/display.c:3506-3535`,
  `_rl_redisplay_after_sigwinch` calls `redraw_prompt` on the text after the final newline;
  `redraw_prompt` sets `local_prompt_prefix = NULL` at `lib/readline/display.c:3492-3497`
  and calls `rl_forced_update_display`.
  The SIGWINCH path therefore redraws the last prompt line and does not print the prefix in this source.
  A terminal-side reflow on resize is still not measured.
  Other forced redisplay callers with `local_prompt_prefix` set,
  such as the `bind -x` fallback at `bashline.c:4712-4713`,
  do reprint the cached prefix.
- Bracketed paste:
  the note says readline does not use bracketed paste.
  Readline enables bracketed paste by default on ANSI terminals:
  `BRACKETED_PASTE_DEFAULT` is 1 at `lib/readline/rlprivate.h:361-362`,
  initialized at `lib/readline/readline.c:326`,
  and `rl_prep_terminal` writes `BRACKET_PASTE_INIT` at `lib/readline/rltty.c:676-680`;
  `rl_deprep_terminal` writes `BRACKET_PASTE_FINI` at `lib/readline/rltty.c:703-712`.
  Terminal support for the mode is not required for basic editing,
  but the sequences are emitted unless `enable-bracketed-paste` is turned off.
- Before-enter line ranges:
  the note cites hook lines 8 to 16 and 115 to 159 for the macro.
  In the current repository file,
  lines 8 to 16 are comments and variables,
  the key arrays are at lines 18 to 21,
  the check function is at lines 57 to 65,
  the macro binding is at lines 152 to 160,
  and `PROMPT_COMMAND` and `PS0` setup is at lines 163 to 173.
  The mechanism claim is correct;
  the cited ranges are rejected.
- Readline line numbers:
  the note cites unpatched Bash 5.3 and standalone readline 8.3 line numbers,
  such as `display.c:3509-3539` and `parse.y:5991-5992`.
  This file cites the patched Bash 5.3 tree at patchlevel 20,
  where `display.c:3506-3535` and the disabled `reset_readline_prompt`
  block at `parse.y:5969-5996` are the checked lines.
  The installed binary links readline 8.3.6,
  not the bundled copy;
  no exact line match to the standalone 8.3.6 source is claimed here.
- Filesystem and network absence:
  the note says there are no process execution,
  network or filesystem writes in the prompt/redisplay path except optional inputrc or history reads.
  The prompt display path does only terminal writes,
  but readline also contains a conditional Linux audit TTY netlink socket at `lib/readline/util.c:519-545`
  and a DEBUG trace file path at `lib/readline/util.c:482-497`.
  Both are conditional code,
  not reached by ordinary prompt drawing,
  so the blanket absence claim is corrected.
- The note's claims that readline splits a multiline prompt into `local_prompt_prefix` and `local_prompt`,
  that readline does not notice external terminal writes,
  that PS1 expansion is synchronous,
  that there is no right prompt,
  that `bind -x` can replace but not accept a line,
  and that `rl_signal_event_hook` is a signal path,
  agree with the source records in this file.

### Brief readings

- Bundled readline as installed:
  the brief says the candidate is Bash with its bundled readline as installed.
  `readelf --dynamic /usr/bin/bash` shows `libreadline.so.8`,
  and `pacman -Qi bash` shows a dependency on the separate `readline` package.
  The installed binary uses system readline `8.3.6-1.1`,
  not the bundled tree.
  This is a rejected premise for the binary;
  the bundled source was still read because the task requests it.
- The two-line repaint idea:
  the source supports line one in `local_prompt_prefix` and line two in `local_prompt`,
  and normal redraw does not print the prefix.
  The runtime record now shows the plain reserved-row case right,
  and records wrong cases when the cursor leaves the prompt row,
  when rows are added or dropped,
  when a row is wider than the window,
  and when a segment arrives after Enter;
  the source reading's forced-display expectation is corrected in section "Runtime record against source reading".
- Starship and Oh My Posh statements:
  this file did not fetch the Starship issue or Oh My Posh documentation,
  so those external statements were not independently verified here.
  The source findings show why readline has no timer or prompt-segment hook
  while waiting;
  they are consistent with the statements' conclusion without treating them
  as primary evidence.
- No source read by the brief's writer:
  this is a statement about the writer;
  this file supplies the source readings and rejects only factual source readings named in the other notes.

## Runtime record against source reading

- Candidate and version:
  installed context Bash `5.3.20-3` with system readline `8.3.6-1.1`.
- Claim and decision relevance:
  the runtime record tests the source reading in this file and reports where the two differ.
- Base gate or overlay:
  hard-constraint fit and runtime corroboration.
- Status:
  runtime experiment record read;
  source reading checked against its captures.
- Primary source:
  [`doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md`](../planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md),
  sections "What was done and checked",
  "Limits",
  "Case results",
  and "Answer".
- Disagreement on forced display:
  the source reading in section "External writes while readline waits"
  said a forced redisplay can reprint `local_prompt_prefix`
  and could overwrite a background mutation of line one.
  The runtime record reports that a forced display through `bind -x` returning 124
  reprinted the cached multiline prompt prefix,
  a newline,
  creating blank row 2 and pushing `$` to row 3,
  while the painted first line `LEFT` stayed at row 1,
  separated from the prompt by the blank row
  (experiment record lines 1028 to 1038).
  That is a blank reserved row reprinted and a prompt shift,
  not a stale first line replacing the painted row.
  The experiment explains the difference at experiment record lines 64 to 66:
  its blank newline prefix made a forced redisplay shift the prompt row,
  while a prefix holding placeholder text would reprint that placeholder.
  The source reading did not distinguish a blank newline prefix from text in the prefix.
- Agreement and extension on completion listing:
  the runtime record shows a completion listing made readline reprint its multiline prompt,
  with the old first line at row 1,
  the list at row 3,
  the blank reserved row 4,
  and the redrawn prompt at row 5
  (experiment record lines 553 to 562).
  The source reading in section "External writes while readline waits" did not name the completion listing,
  and it agrees that readline reprints the cached multiline prompt.
- Agreement on SIGWINCH:
  the source reading in section "External writes while readline waits"
  said the SIGWINCH path redraws the last prompt line and does not reprint the prefix.
  The runtime record reports that the resize at 30 columns kept the first line and `$ typed`,
  that readline redrew its last line,
  and that tmux showed no reflow of row 1
  (experiment record lines 731 to 736).
  The break after the resize came from the writer's raw wrapped row,
  not from a prefix reprint.
- Extension on Ctrl+L:
  the source reading did not cover Ctrl+L;
  the runtime record shows Ctrl+L cleared the screen and readline redrew only its last prompt line,
  so the first line vanished until a later segment repaint or the next prompt
  (experiment record lines 504 to 512).
- Agreement on normal redisplay and history search:
  the source reading in section "Readline state for a drawn prompt" said the prefix is printed only on forced display,
  and the runtime record shows normal redisplay did not touch the first line
  and history search kept both lines
  (experiment record lines 59 to 63 and 597 to 603).
- Agreement on `bind -x` return status:
  the source reading at `bashline.c:4710-4713`
  says a `bind -x` command with `ce` and status not 124 redraws the last line,
  and otherwise calls `rl_forced_update_display`.
  The runtime record shows returning 0 left both rows intact
  and returning 124 shifted the prompt row
  (experiment record lines 1028 to 1043).
- Extension on row movement and late segments:
  the source reading expected the row model to break when rows moved or scrolled;
  the runtime record shows bottom-row wrapping scrolled the screen,
  erased the prompt row,
  and caused typing to enter wrapped text
  (experiment record lines 815 to 828).
  The runtime record also shows that a writer still anchored after Enter overwrote output
  or painted old values on the new prompt
  (experiment record lines 406 to 416 and 468 to 477).
- Outcome:
  the source reading is corrected on forced display:
  the observed effect was reprinted blank reserved rows and a shifted prompt,
  not a stale first line.
  The SIGWINCH,
  normal redisplay,
  history search and `bind -x` return-status readings agree with the runtime record.

## Execution manifest written and not run

This manifest is the external execution gate record for a separate task.
It is written and unapproved;
nothing in it was executed for this evidence file.
The pty stage this manifest proposed was later run in a separate task and is recorded in section "Runtime evidence:
repaint of a prompt's first line under plain readline".
That run used image `docker.io/cachyos/cachyos-v4:latest` with image ID
`0ea3e31874ba3bbdb924f792f5bbd4499b315e454b1d05984966fe8b49021c8d`,
with one CPU,
one GiB of memory,
a process limit,
and `--rm`,
and it ran Bash `5.3.20-3` with system readline `8.3.6-1.1`,
tmux `3.8a`,
and `TERM=screen-256color`.
This evidence task did not execute that run.

- Candidate and pinned revision:
  GNU Bash tag `bash-5.3`,
  commit `b8c60bc9ca365f8261fa97900b6fa939f6ebc303`,
  plus official patches `bash53-001` to `bash53-020`;
  installed context Bash `5.3.20-3`,
  with `readline 8.3.6-1.1` as the installed shared library.
  Clone origin:
  `https://git.savannah.gnu.org/git/bash.git`.
  Artifact checksums:
  the tag commit and the patch SHA-256 values in section "Upstream source and patch provenance".
- Exact top-level command proposed:
  not yet approved.
  The build stage would run `./configure` and `make` from a fresh copy of
  the patched source tree in a disposable resource-bounded boundary,
  followed by `make test` or `sh tests/run-all` for the upstream suite.
  The pty stage would start a disposable Bash child with a disposable home,
  send keys,
  run a test script that writes prompt line one,
  and capture terminal bytes and screen state.
  The exact command string must be written into this manifest after the
  container image digest and build inputs are pinned.
- Statically discovered command tree:
  upstream `configure` is a generated shell script from `configure.ac`;
  `make` invokes the compiler,
  archiver,
  linker,
  `yacc` or parser generation,
  test support helpers (`recho`,
  `zecho`,
  `printenv`,
  `xcase`),
  and scripts under `tests/run-*`.
  The source files inspected to establish that tree are `README:30-43`,
  `configure.ac`,
  `Makefile.in` and `lib/readline/Makefile.in`.
  `configure` itself was listed and not read line by line;
  the manifest is not approved until that generated script is inspected.
- Expected reads:
  source tree,
  system compiler and libraries,
  terminfo database,
  disposable home's optional inputrc and history files.
- Expected writes:
  build objects and test binaries inside the disposable copy,
  test temporary files inside the disposable scratch volume,
  and no writes to the repository or real home.
- Expected subprocesses:
  `./configure`,
  `make`,
  compiler and linker,
  test shell scripts,
  built Bash child and the pty harness process.
  No service manager,
  system bus,
  container runtime outside the chosen isolation boundary,
  or network client is expected after dependency setup.
- Expected network endpoints:
  none during build or pty validation after source and toolchain are present;
  any dependency fetch is a separate inspected phase before network is disabled.
- Expected outputs:
  build logs,
  test output and exit statuses,
  terminal capture bytes,
  screen state before and after line-one writes,
  and a log of any undeclared command or endpoint.
- Isolation boundary,
  image and digest:
  proposed as a disposable container or VM with a pinned image and digest
  before approval;
  the image and digest are not selected or fetched here.
  Default isolation to apply unless a deviation is recorded and justified:
  2 GiB memory,
  2 CPUs,
  no ambient credentials,
  no real home-directory mount,
  read-only repository mount,
  private scratch write volume,
  and network disabled after the separately inspected dependency phase.
- Proposed ceilings:
  memory 2 GiB,
  CPUs 2,
  processes 256,
  open file descriptors 1024,
  disposable disk 4 GiB,
  build and test wall-clock ceiling 600 seconds,
  pty experiment wall-clock ceiling 60 seconds.
  These ceilings are proposed for approval and are not measurements.
  The process or container boundary enforces wall-clock limits rather than an external routine timeout command.
- Credential and environment policy:
  no ambient credentials,
  no repository credential file,
  disposable `HOME` and `XDG_RUNTIME_DIR`,
  and no inherited session bus address;
  the harness gives each run one scratch folder under `${HOME}/temp/agent` and keeps only a named `keep/`.
- Success conditions:
  build exits 0;
  upstream tests exit 0 and the expected suite and test names appear in output;
  the pty stage shows line-one repaint while readline waits on line two,
  with recorded behavior for cursor save and restore,
  line wrapping,
  forced redisplay,
  SIGWINCH and scroll.
- Failure conditions:
  any undeclared command,
  write,
  network endpoint or native boundary stops the run and requires a manifest update and inspection before continuing;
  any relevant test failure stops validation;
  any terminal behavior that corrupts typed line two is recorded rather than hidden.
- Cleanup conditions:
  stop processes the run started by recorded process number;
  remove the disposable container or VM through its own tool;
  remove the disposable scratch tree except its named evidence files;
  leave repository files and real home untouched.
- Status:
  written by this evidence task for the external execution gate and not run by it;
  the pty experiment ran later in a separate task and is recorded in section "Runtime evidence:
  repaint of a prompt's first line under plain readline".
  Execution remains a separate task from this evidence task.
