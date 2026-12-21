# Which programs a prompt test drives emit CSI s, CSI u, CSI a or CSI e (2026-12-20)

Not final and not approved.
No recommendation is made in this record.
Done and checked by one Pi run on 2026-12-20;
no second reviewer checked it.
Only the project declares work complete (rule `SGO`).

## Question, basis and status

This record answers one question:
do the programs a prompt test drives emit `CSI s` (`ESC [ s`,
save cursor),
`CSI u` (`ESC [ u`,
restore cursor),
`CSI a` (`ESC [ <n> a`,
cursor forward,
`HPR`),
or `CSI e` (`ESC [ <n> e`,
cursor down,
`VPR`),
and when?

The question comes from the vet report
[the vt100 vet](tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md).
Its hard constraint H3 lists `CSI s` and `CSI u` among cursor save and restore
at `doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md:148`
and `:264-268`.
Its source evidence records both as missing in released `vt100` `0.18.1` at `:740-757`,
and records `CSI a` and `CSI e` as missing at `:788-789`.
The report calls the sequence surface "from the brief" at `:192-199`,
and asks at `:362-368` whether `CSI s`,
`CSI u`,
`CSI a` and `CSI e` are required shell output.
This record reports evidence only and recommends nothing.

The programs read are:
bash 5.3 with readline 8.3,
zsh 5.9,
fish 4.9.3,
PowerShell 7.7.1 with PSReadLine 2.4.5,
the prompt program's painter described in the planning record,
and `before-enter`'s question drawing under `package/before-enter/cli/src/answering_the_shell_and_the_person/`.

Claim basis:

- Source claims are marked "source read" and cite a clone folder prefix with the upstream path and line.
- Capability values rest on `infocmp` run on this machine on 2026-12-20;
  both invocations exited 0.
- Captured-output claims rest on a read-only scan of the kept files
  of the prototype runs under `~/temp/agent/pi-prototype-*-scratch/keep/`.
- No shell session,
  shell binary or prototype writer was run for this record;
  no stand-in string carries a behaviour claim.

## Terminal capability values on this machine

`infocmp -1 xterm-256color` and `infocmp -1 tmux-256color` give the same values
for the named capabilities:

- `sc`:
  `\E7`,
  which is `ESC 7`,
  save cursor.
- `rc`:
  `\E8`,
  which is `ESC 8`,
  restore cursor.
- `cuf`:
  `\E[%p1%dC`,
  which is `CSI <n> C`,
  cursor forward;
  `cuf1` is `\E[C`.
- `cud`:
  `\E[%p1%dB`,
  which is `CSI <n> B`,
  cursor down;
  `cud1` is `\n`.

In `infocmp` notation `\E` is ESC and `%p1%d` is the count.
None of `sc`,
`rc`,
`cuf` or `cud` gives `CSI s`,
`CSI u`,
`CSI a` or `CSI e` on either terminal type.

The termcap view from `infocmp -C` gives,
for both types,
`sc=\E7`,
`rc=\E8`,
`nd=\E[C`,
`do=\n`,
`DO=\E[%dB` and `RI=\E[%dC`.
`up` is `\E[A` for `xterm-256color` and `\EM` for `tmux-256color`.
None of those values is `CSI s`,
`CSI u`,
`CSI a` or `CSI e`.

The existing `before-enter` hook tests set `TERM=xterm-256color`
at `package/before-enter/cli/tests/common/hooks.rs:494`.

## Source snapshots read

Every reference beginning with a clone folder name in this record
is relative to that folder under the run's scratch folder.
The paths are process records of the read,
not lasting source references.

- `bash-5.3`:
  `salewski/bash-mirror` at tag `bash-5.3`,
  commit `b8c60bc9ca365f8261fa97900b6fa939f6ebc303`,
  committed 2025-07-03T16:15:36-04:00,
  subject `Bash-5.3 distribution sources and documentation`.
  `bash-5.3/lib/readline/readline.h:42-44` reports readline 8.3
  (`RL_READLINE_VERSION` `0x0803`).
- `zsh-5.9`:
  `zsh-users/zsh` at tag `zsh-5.9`,
  commit `73d317384c9225e46d66444f93b46f0fbe7084ef`,
  committed 2022-05-14T13:59:21-05:00,
  subject `unposted: Release 5.9`.
- `fish-4.9.3`:
  `fish-shell/fish-shell` at tag `4.9.3`,
  commit `6cf31373e9468f1a261319aceb8730e5d1c47e58`,
  committed 2026-09-08T20:53:36+02:00,
  subject `Release 4.9.3`.
- `psreadline-2.4.5`:
  `PowerShell/PSReadLine` at tag `v2.4.5`,
  commit `98d5610f7210924b79f553d982e10a9bd64dd52f`,
  committed 2025-10-22T12:12:04-07:00,
  subject `Prepare for the v2.4.5 release of PSReadLine`.
- `powershell-7.7.1`:
  `PowerShell/PowerShell` at tag `v7.7.1`,
  commit `abbce1456961d285e94183bc2e0a243a5cf3fa79`,
  committed 2026-12-08T11:24:30-05:00,
  subject `Update 7.7 changelog for v7.7.1 (#28591)`.
- .NET runtime source for the Linux console backend:
  read through the GitHub contents API at tag `v11.0.1`,
  commit `ee358105ac01d75539f3b08a5afd8230664af4ff`,
  from `dotnet/runtime`.
  It was not cloned.

The prototype record says `pwsh 7.7.1` runs on `.NET 11.0.1` with `PSReadLine 2.4.5`
at `doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-linux-2026-12-20.md:58-60`.

## bash 5.3 with readline 8.3

Source read at `bash-5.3`.

Readline's terminal capability table is `bash-5.3/lib/readline/terminal.c:452-493`.
It loads `ce`,
`cl`,
`cr`,
`ho`,
`le`,
`nd`,
`up` and other strings,
and it has no entry for `sc`,
`rc`,
`do`,
`cuf` or `cud`.
It maps `nd` to `_rl_term_forward_char` at `:485`
and `up` to `_rl_term_up` at `:489`.

Readline's display movement is in `bash-5.3/lib/readline/display.c`:

- Vertical movement:
  `_rl_move_vert` at `:3023-3072` moves down with `putc('\n', rl_outstream)` at `:3048-3053`
  and moves up with `_rl_term_up` at `:3065-3067`.
- Forward movement:
  the multibyte display path writes `_rl_term_forward_char` at `:2994-3000`.
  On both terminal types `nd` is `\E[C`,
  which is `CSI C`,
  not `CSI a`.
- Line and screen clearing use `_rl_term_clreol` at `:3318-3328`
  and `_rl_term_clrpag` at `:3345-3358`.
- Readline's hardcoded escape strings for terminal output are the bracketed
  paste markers at `bash-5.3/lib/readline/rlprivate.h:365-372`.
  They are `\033[200~`,
  `\033[201~`,
  `\033[?2004h` and `\033[?2004l\r`.
- A search of `bash-5.3/lib/readline` for the literal target sequences found none.

Answers for bash with readline,
source read:

- `CSI s` (save cursor):
  no.
  Readline neither loads `sc` nor writes `ESC [ s`.
  It does not use terminal cursor save at all.
- `CSI u` (restore cursor):
  no.
  Readline neither loads `rc` nor writes `ESC [ u`.
- `CSI a` (cursor forward):
  no.
  Forward movement uses termcap `nd`,
  which is `\E[C` (`CSI C`) on both terminal types.
- `CSI e` (cursor down):
  no.
  Downward movement writes `\n`,
  and readline never loads `cud`.

## zsh 5.9

Source read at `zsh-5.9`.

Zsh's capability index list is `zsh-5.9/Src/zsh.h:2642-2676`.
The capability names list is `zsh-5.9/Src/init.c:747-752`,
and it includes `"sc"` and `"rc"` at indices 29 and 30
(`TCSAVECURSOR` and `TCRESTRCURSOR` at `Src/zsh.h:2671-2672`).
All entries are loaded with `tgetstr` at `Src/init.c:804-815`.

Zsh never emits the save and restore capabilities.
A search of the zsh 5.9 source for `TCSAVECURSOR` and `TCRESTRCURSOR`
finds only their definitions and the check at `zsh-5.9/Src/init.c:852-856`,
which drops `sc` when `rc` is absent.
No `tcout` call uses either index.

Zsh's refresh movement is in `zsh-5.9/Src/Zle/zle_refresh.c`:

- `moveto` at `:2211-2266` moves up through `tc_upcurs`
  and down through `tc_downcurs`.
- `tc_downcurs` at `:2368-2380` uses `tcmultout` with `TCDOWN` and `TCMULTDOWN`.
  `TCDOWN` is `do`,
  which is `\n` on both terminal types
  and is cleared by zsh at `Src/init.c:858-863`.
  `TCMULTDOWN` is `DO`,
  which is `\E[%dB` (`CSI <n> B`) on both types.
- `tc_rightcurs` at `:2286-2366` uses `TCMULTRIGHT` (`RI`),
  `TCHORIZPOS` (`ch`),
  prompt text and spaces.
  `TCRIGHT` is `nd`,
  which is `\E[C` (`CSI C`) on both types.
- `tcmultout` at `:2270-2282` sends the termcap string through `tcout` or `tcoutarg` at `:2446-2470`,
  so output follows the capability values from `infocmp`.
- Zsh's hardcoded output sequences include bracketed paste
  `\033[?2004h` and `\033[?2004l` at `Src/Zle/zle_main.c:2244-2248`,
  and `\033[201~` at `Src/Zle/zle_misc.c:749`.
  A search of the zsh 5.9 source for the literal target sequences found none.

Answers for zsh,
source read:

- `CSI s` (save cursor):
  no.
  `sc` is loaded into the capability table but never sent.
- `CSI u` (restore cursor):
  no.
  `rc` is loaded into the capability table but never sent.
- `CSI a` (cursor forward):
  no.
  Horizontal movement uses `nd` (`\E[C`) or other capabilities,
  and on both terminal types those are not `CSI a`.
- `CSI e` (cursor down):
  no.
  Downward movement uses `DO` (`\E[%dB`) or newlines,
  not `CSI e`.
- A user-defined `zle -T tc` function can print its own strings through
  `tcout_via_func` at `Src/Zle/zle_refresh.c:2399-2444`;
  that is a user function,
  not zsh's own output.

## fish 4.9.3

Source read at `fish-4.9.3`.

Fish writes hardcoded byte strings for screen commands in `fish-4.9.3/src/terminal.rs`:

- `CursorUp` writes `\x1b[A` at `:301`.
- `CursorDown` writes `\n` at `:302`.
- `CursorLeft` writes `\x08` at `:303`.
- `CursorRight` writes `\x1b[C` at `:304`.
- `CursorMove` calls `cursor_move` at `:305`.
  `cursor_move` at `:134-145` writes `\x1b[{steps}{A|D|C}`:
  `A` for up,
  `D` for left and `C` for right.
  It has no down direction.
- `ClearToEndOfLine` writes `\x1b[K` at `:299`,
  `ClearToEndOfScreen` writes `\x1b[J` at `:300`,
  and `ClearScreen` writes `\x1b[H\x1b[2J` at `:298`.
- Scroll content up writes `\x1b[{lines}S` at `:230`.

Fish's screen movement in `fish-4.9.3/src/screen.rs:865-944` sends those commands and newlines:
`CursorUp` and `CursorDown` at `:889-911`,
`CursorLeft`,
`CursorRight` and `CursorMove` at `:922-940`.
It issues no cursor save or restore sequence.

Fish does write escape sequences ending in `u`,
but none is bare `CSI u`:

- `query_kitty_progressive_enhancements` writes `\x1b[?u` at `fish-4.9.3/src/terminal.rs:163-172`.
  The reader sends it in its initial queries at `fish-4.9.3/src/reader/reader.rs:272-281`.
- The Kitty keyboard commands write `\x1b[=5u` to enable
  and `\x1b[=0u` to disable at `fish-4.9.3/src/terminal.rs:311-312`.
  They are chained when entering and leaving a mode at `fish-4.9.3/src/tty_handoff.rs:198-212`.
- Fish's input decoder tests contain key strings such as `\x1b[97;1u` at `fish-4.9.3/src/input/decode.rs:904-909`;
  those are input fixtures,
  not emitted output.

The `?` and `=` are intermediates in `CSI ? u` and `CSI = 5 u`,
so they are not `CSI u` (`ESC [ u`,
restore cursor) the way the question defines it,
and they save or restore no cursor.

Answers for fish,
source read:

- `CSI s` (save cursor):
  no.
- `CSI u` (restore cursor):
  no.
  Fish sends `\x1b[?u`,
  `\x1b[=5u` and `\x1b[=0u`,
  which are different CSI sequences and serve keyboard protocol queries
  or mode changes.
- `CSI a` (cursor forward):
  no.
  Forward movement uses `\x1b[C` or `\x1b[{steps}C` (`CSI C`),
  not `CSI a`.
- `CSI e` (cursor down):
  no.
  Downward movement uses `\n`.

## PowerShell 7.7.1 with PSReadLine 2.4.5

Source read at `powershell-7.7.1` and `psreadline-2.4.5`.

### PSReadLine render code

PSReadLine's render code is `psreadline-2.4.5/PSReadLine/Render.cs`.
Its direct escape writes are:

- `\x1b[0J` at `:339` and `:359`.
- `\x1b[2J` at `:878`.
- `\x1b[K` in `BlankRestOfLine` at `psreadline-2.4.5/PSReadLine/ConsoleLib.cs:154`.
- Cursor shape `\x1b[1 q` or `\x1b[3 q` at `psreadline-2.4.5/PSReadLine/ConsoleLib.cs:56`.
- Color sequences such as `\x1b[1;2;3m` in prediction views,
  and `\x1b0m` at `psreadline-2.4.5/PSReadLine/History.cs:301`.

Cursor movement is through `_console.SetCursorPosition`,
`_console.CursorVisible` and `_console.Write` in `Render.cs:310-398`
and `:1088-1113`.
`SetCursorPosition` and `CursorVisible` delegate to `System.Console`
at `psreadline-2.4.5/PSReadLine/ConsoleLib.cs:60-62` and `:151-153`.
`InvokePrompt` at `psreadline-2.4.5/PSReadLine/ReadLine.cs:1066-1114` calls `console.SetCursorPosition`,
writes spaces and the prompt,
calls `Render()` and sets `CursorVisible = true`.
It does not use terminal cursor save or restore sequences.
A search of `psreadline-2.4.5/PSReadLine` for the literal target sequences found none.

### PowerShell host and Linux console

`powershell-7.7.1/src/Microsoft.PowerShell.ConsoleHost` writes progress OSC sequences `\x1b]9;4;...\x1b\\` at
`powershell-7.7.1/src/Microsoft.PowerShell.ConsoleHost/host/msh/ConsoleHostUserInterfaceProgress.cs:56`
and `:115`.
Otherwise it moves the cursor through `Console.SetCursorPosition`,
`Console.CursorVisible` and `Console.CursorLeft`,
as at `powershell-7.7.1/src/Microsoft.PowerShell.ConsoleHost/host/msh/ConsoleHostRawUserInterface.cs:186`,
`:1380` and `:1630-1645`.
A search of `powershell-7.7.1/src` for the literal target sequences found none.

On Linux,
`System.Console` reads terminfo through `TerminalFormatStrings.cs` at tag `v11.0.1`:

- It reads `KeypadXmit`,
  colors,
  `Bell`,
  `Clear`,
  `Columns`,
  `Lines`,
  `CursorVisible`,
  `CursorInvisible`,
  `CursorAddress`,
  `CursorLeft` and `ClrEol` at `src/libraries/System.Console/src/System/TerminalFormatStrings.cs:70-86`.
  It does not read `sc`,
  `rc`,
  `cuf` or `cud`.
- Its cursor position report is the hardcoded `\e[6n` at `:49`.
- `ConsolePal.Unix.cs` at tag `v11.0.1` writes `Clear` at `:224-229`,
  evaluates `CursorAddress` for `SetTerminalCursorPosition` at `:240-259`,
  writes `CursorVisible` or `CursorInvisible` at `:396-407`,
  and writes `CursorPositionReport` at `:485`.

On `xterm-256color` and `tmux-256color`,
`CursorAddress` is terminfo `cup`,
which is `\E[%i%p1%d;%p2%dH` (`CSI row;col H`),
`Clear` is `\E[H\E[2J` or `\E[H\E[J`,
`CursorVisible` is `cnorm`,
`CursorInvisible` is `civis`,
and `CursorPositionReport` is `\e[6n`.
None is `CSI s`,
`CSI u`,
`CSI a` or `CSI e`.

### Windows limit

PSReadLine's source at `v2.4.5` contains no target sequence
when it writes through `System.Console`.
The .NET Windows console implementation and a Windows guest were not read or run
for this record;
the prototype record records the same limit at
`doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:176-180`.

Answers for PowerShell with PSReadLine,
source read:

- `CSI s` (save cursor):
  no.
  PSReadLine uses absolute `SetCursorPosition`,
  and the Linux console backend uses terminfo `cup`.
  The Windows console implementation was not read.
- `CSI u` (restore cursor):
  no in the same source;
  PSReadLine does not save or restore the cursor with an escape sequence.
- `CSI a` (cursor forward):
  no.
  PSReadLine and the Linux console backend do not read or write `cuf`.
- `CSI e` (cursor down):
  no.
  PSReadLine and the Linux console backend do not read or write `cud`.

## The prompt program's own painter

Source read of the planning record and the prototype records.

The planning record
[`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md)
describes the painter routes:

- PowerShell on Linux:
  the worker saves the cursor,
  moves up to the reserved row,
  paints and restores at `:636-642`,
  and never calls `InvokePrompt()`.
- bash:
  the worker saves the cursor,
  moves up to the reserved row,
  paints and restores at `:668-673`.
- zsh:
  the handler sets `PROMPT` and calls `zle reset-prompt` at `:516-519`.
- fish:
  the handler asks for `commandline --function repaint` at `:554-557`.
- PowerShell on Windows:
  the event action calls `InvokePrompt()` at `:598-603`.

The prototype records show the exact save and restore sequences each writer used:

- The bash writer writes `\x1b7` and `\x1b8`,
  which are `ESC 7` and `ESC 8`.
  The single writer builds `\x1b7`,
  moves up with `\x1b[%dA` (`CSI A`),
  clears with `\x1b[K`,
  moves down with `\x1b[1B` (`CSI B`) and ends with `\x1b8` at
  `doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md:179-189`.
  The direct per-segment writer uses `\x1b[%dC` (`CSI C`) and the same `\x1b7` and `\x1b8` at `:222-223`.
  The bash record beside `before-enter` uses the same `\x1b7`,
  `\x1b[%dA`,
  `\x1b[1B` and `\x1b8` at
  `doc/planning/bash-prompt-to-replace-starship-evidence/before-enter-beside-the-repaint-in-bash-2026-12-20.md:169-177`.
- The PowerShell on Linux writer uses PowerShell escapes `` `e7 `` and `` `e8``,
  which are `ESC 7` and `ESC 8`,
  with `` `e[<n>A`` (`CSI A`) and `` `e[1B`` (`CSI B`) at
  `doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-linux-2026-12-20.md:922-941`.
  The record summarizes both writers as writing `ESC 7` and `ESC 8` at `:219` and `:1021-1024`.
- The zsh prototype had no outside writer:
  it called `zle reset-prompt` at
  `doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-zsh-2026-12-20.md:311`,
  `:320`,
  `:337` and `:340`.
  The record says zsh redraws its own prompt,
  while the bash prototype had an outside process save the cursor,
  move up and restore,
  at `:1499-1502`.
- The fish prototype had no outside writer:
  its signal handler calls `commandline --function repaint` at
  `doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-fish-2026-12-20.md:182-185`.
  The record contrasts fish's own redraw with the bash writer at `:2224-2229`.
- The PowerShell on Windows prototype had no separate writer process;
  it repainted through `InvokePrompt()` at
  `doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md:193-207`
  and `:3674-3677`.

Answers for the prompt program's own painter:

- `CSI s` (save cursor):
  no.
  The painter and prototype writers use `ESC 7` (`\x1b7` or `` `e7 ``).
- `CSI u` (restore cursor):
  no.
  They use `ESC 8` (`\x1b8` or `` `e8 ``).
- `CSI a` (cursor forward):
  no.
  They use `CSI A` for up,
  `CSI B` for down and `CSI C` for right.
- `CSI e` (cursor down):
  no.
  They use `CSI B` or `\n`.

## before-enter's question drawing

Source read under `package/before-enter/cli/src/answering_the_shell_and_the_person/`.

The question drawing in `asking_on_the_terminal.rs` writes:

- `draw` at `:587-612` writes `\x1bD` repeated,
  `\x1b[{needed}A` (`CSI A`),
  `\x1b[?25l`,
  `\x1b[?7l`,
  `\x1b7` (`ESC 7`),
  `\r\n`,
  `\x1b[J`,
  the rows and `\x1b8` (`ESC 8`) at `:597-610`.
- `down` at `:570-578` writes `\x1b[{rows}B` (`CSI B`) for the typed rows under the cursor.
- `Terminal::drop` at `:428-448` writes `\x1b7`,
  `down`,
  `\r\n`,
  `\x1b[J`,
  `\x1b8` (`ESC 8`),
  `\x1b[?7h` and `\x1b[?25h` at `:436-443`.
- `column_of_cursor` asks the terminal with `\x1b[6n` at `:643`.

`laying_out_the_question.rs` writes only SGR sequences:
`\x1b[1m` and `\x1b[0m` at `:436-438`,
and `\x1b[2m` and `\x1b[0m` at `:441-443`.

The shell hooks write the same cleanup sequence:
`\e7\r\n\e[J\e8\e[?25h\e[?7h` at `hook_for_bash.bash:129`,
`hook_for_zsh.zsh:77`
and `hook_for_fish.fish:123`.
That is `ESC 7`,
`CSI J`,
`ESC 8`,
`CSI ?25h` and `CSI ?7h`.

`keys_in_the_newer_encodings.rs:1-13` names `ESC [ 27 u` and
`ESC [ 99 ; 5 u` at `:6` as Kitty keyboard protocol input forms.
They are parsed from terminal input,
not written to the terminal.
The search for literal target output sequences in this source folder found none.

Answers for `before-enter`'s question drawing,
source read:

- `CSI s` (save cursor):
  no.
  It uses `ESC 7`.
- `CSI u` (restore cursor):
  no.
  It uses `ESC 8`;
  the `u` sequences at `keys_in_the_newer_encodings.rs:6` are input only.
- `CSI a` (cursor forward):
  no.
  It uses `CSI A` for up,
  `CSI B` for down,
  `CSI J` for erase
  and `CSI 6n` for the cursor report.
- `CSI e` (cursor down):
  no.
  It uses `CSI B` and `\n`.

## Captured output in the prototype kept files

A read-only scan of the kept files under `~/temp/agent/pi-prototype-*-scratch/keep/` looked for the raw byte `0x1b`
and for `CSI s`,
`CSI u`,
`CSI a` and `CSI e` in bytes and in literal source spellings `\x1b`,
`\e` and `\033`.

What was found:

- Raw byte `0x1b` appears only inside the gzip data of the kept PSReadLine source tarballs `psreadline-v2.3.6.tar.gz`
  and `psreadline-v2.4.5.tar.gz`,
  and in the binary PowerShell telemetry cache file `telemetry.uuid` under a kept experiment HOME.
  None of those bytes forms `CSI s`,
  `CSI u`,
  `CSI a` or `CSI e`.
- No text capture or kept text file carries a raw ESC byte.
  The prototype captures are `tmux capture-pane` screen text or JSON screen data,
  which tmux strips of escape codes before writing;
  the bash record says the captures quote tmux screen cells
  at `doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md:73-80`.
- The kept scripts contain literal escape spellings.
  The bash writer scripts contain `\x1b7` and `\x1b8`;
  no kept text file contains a literal spelling of `CSI s`,
  `CSI u`,
  `CSI a` or `CSI e`.

So the captured output shows none of the target sequences directly,
because no kept file is a raw byte capture of a shell session's output.

## Summary of answers

- bash 5.3 with readline 8.3:
  emits none of `CSI s`,
  `CSI u`,
  `CSI a` or `CSI e` in the source read.
- zsh 5.9:
  emits none of them in the source read;
  it loads `sc` and `rc` but never sends them.
- fish 4.9.3:
  emits none of them in the source read;
  its sequences ending in `u` carry `?` or `=` and are not `CSI u`.
- PowerShell 7.7.1 with PSReadLine 2.4.5:
  emits none of them in the PSReadLine source or the Linux console source read;
  Windows console output was not read or run.
- The prompt program's painter and prototype writers:
  emit none of them;
  they use `ESC 7` and `ESC 8`,
  `CSI A`,
  `CSI B` and `CSI C`.
- `before-enter`'s question drawing:
  emits none of them;
  it uses `ESC 7` and `ESC 8`,
  `CSI A`,
  `CSI B`,
  `CSI J`,
  `CSI 6n` and DEC private modes.

## What was not done and remains open

- No shell session,
  shell binary,
  PowerShell host or prototype writer was run,
  as the brief restricted this task to reading and one new file.
- No new raw byte capture was made.
  The kept files held no raw byte capture of shell output,
  so the captured-output evidence is limited to source spellings
  and tmux screen text.
- The readline source read is the one in `bash-5.3` and reports 8.3;
  the distribution patch release 8.3.6 named in the prototype records was not separately read.
- The .NET Windows console implementation was not read,
  and no Windows guest was run;
  the PowerShell on Windows answer rests on the PSReadLine source only.
- Only the named console sources and capabilities were read;
  other terminal libraries,
  terminal emulators,
  shell plugins and user-defined `zle -T tc` functions were not audited.
