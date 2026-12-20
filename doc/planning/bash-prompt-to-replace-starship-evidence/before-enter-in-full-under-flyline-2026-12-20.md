# before-enter in full under Flyline: prototype evidence (2026-12-20)

Status:
unapproved and non-final.
Done and checked by one Pi prototype run on 2026-12-20;
no independent reviewer checked it.
What is open:
the owner's decision on whether a patched Flyline build is acceptable for H6,
and a final check of the observable screen effects on OdyTTY rather than tmux.

## Question and summary

The question:
under Flyline,
which replaces readline in bash,
can this repository's `before-enter` work in full,
that is rewrite a typed line,
warn about it,
ask the person about it,
and refuse it?

The owner's answer of 2026-12-20,
recorded in [the owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
chose "In full (Recommended)":
"Rewrite,
warn,
ask and refuse must all work.
Pros:
the guard stays what it is.
Cons:
Flyline qualifies only if refusing can be made to work there,
which needs a test;
if it cannot,
Flyline is out."

The prototype ran Flyline `v1.11.0`
(commit `bc658cff3919d6917986253be02ba1588a6843a3`,
built from the tagged source) in bash 5.3.20 inside container `localhost/flyline-prototype-env:2026-12-20`,
with a prototype Flyline Enter binding that calls `before-enter check`,
and with real `before-enter 0.1.0-alpha.10` copied read-only into the container.
The same cases also ran under readline with the installed bash hook for comparison.

Summary of what was measured:

- Rewrite,
  warn,
  ask yes,
  ask no,
  Ctrl+C at the question,
  multiline checking,
  missing-program fallback,
  failing-program fallback
  and completion-list coexistence all produced the right command outcome and history under unmodified Flyline.
- Refusal has no direct action in Flyline v1.11.0:
  the action chain `runBashCommand(...)+submitOrNewline` always continues.
  Emptying `READLINE_LINE` makes `submitOrNewline` submit an empty command,
  which does not run the line and leaves history clean,
  but it leaves an extra prompt row and is not the same observable drop as readline.
- The Tab edit answer to before-enter's question cannot stay at the prompt:
  the chain submits the edited line and runs it.
- Ctrl+C while the check runs left the shell unusable in the prototype hook.
- Warning and child stderr text can overwrite the typed prompt row unless the hook clears the row;
  the hook's message path clears the row,
  child stderr was not captured and still overlapped the typed row.
- A small patch to Flyline,
  letting a Bash command set `FLYLINE_BASH_COMMAND_STOP=1` to stop the remaining actions of that key event,
  makes refusal and the Tab edit answer keep the line in the editor.
  The patched build was tested for all required cases.

## What was run and its bounds

### Container image and build

Base image:
`docker.io/cachyos/cachyos-v4@sha256:101361e58cfcaf120f4901af3da4f60a6fabafe80833c642919909a86c286c69`
(local image ID `0ea3e31874ba3bbdb924f792f5bbd4499b315e454b1d05984966fe8b49021c8d`).

The base image has bash 5.3.20 but no Rust and no tmux.
A new image was built with this `Containerfile`,
with the network enabled during the image build only:

```text
# prototype container/Containerfile
FROM docker.io/cachyos/cachyos-v4@sha256:101361e58cfcaf120f4901af3da4f60a6fabafe80833c642919909a86c286c69
RUN pacman -Sy --noconfirm rust tmux
```

Built image:
`localhost/flyline-prototype-env:2026-12-20`,
image ID `d0152fb6f74b09bf47baaa3893a630614e5abac405c6d9cb6fc38d531e75603b`,
digest `sha256:00db0e129bae7005064101506811441180f2082b9f5ecae0e1362346f8a90427`.
Installed tool versions:
Rust and cargo 1.100.1,
tmux 3.8a,
bash 5.3.20.

Flyline was built from the source clone at tag `v1.11.0`,
commit `bc658cff3919d6917986253be02ba1588a6843a3`,
clone origin `https://github.com/HalFrgrd/flyline`.
The fetch phase used the network:

```sh
# fetch phase, network enabled, source mounted read-only at /src
podman run --rm --network=bridge --memory=2g --cpus=2 --pids-limit=512 \
  --blkio-weight=10 \
  -v "$PWD/flyline-2026-12-20:/src:ro" \
  -v "$PWD/container-work:/work:rw" \
  -e HOME=/work/home -e CARGO_HOME=/work/cargo-home \
  -e CARGO_TARGET_DIR=/work/target -e TMPDIR=/work/tmp \
  -w /src localhost/flyline-prototype-env:2026-12-20 \
  cargo fetch --locked
```

The build phase ran with the network disabled:

```sh
# build phase, network disabled, source mounted read-only at /src
podman run --rm --network=none --memory=2g --cpus=2 --pids-limit=512 \
  --blkio-weight=10 --read-only --tmpfs /tmp:rw,noexec,nosuid,size=128m \
  -v "$PWD/flyline-2026-12-20:/src:ro" \
  -v "$PWD/container-work:/work:rw" \
  -e HOME=/work/home -e CARGO_HOME=/work/cargo-home \
  -e CARGO_TARGET_DIR=/work/target -e TMPDIR=/work/tmp \
  -e CARGO_BUILD_JOBS=2 \
  -w /src localhost/flyline-prototype-env:2026-12-20 \
  cargo build --locked --offline --lib
```

Unpatched `libflyline.so` SHA-256:
`8add72e297af75e2ddc21994530c938980e4e3dae3e160a417d43647ada73dea`.
Patched `libflyline.so` SHA-256:
`e8515ce6ebe4684fb76e7db0232c2d4362cef175b9229b1e3f917129c7d44232`.

Two deviations from the skill's default isolation were used and recorded:

- The base image had no Rust or tmux,
  so the image build installed `rust` and `tmux` with `pacman -Sy --noconfirm` over the network.
  Pacman mirrors were the only endpoints contacted in that phase.
- The container process limit was 512 rather than the manifest's proposed 256,
  to leave room for the Rust compiler and linker threads under 2 CPUs;
  CPU remained 2 and memory remained 2 GiB.
  Cargo was also limited to 2 build jobs.
  No failure at 256 was measured,
  so this is a chosen headroom,
  not a measured minimum.

The image and its private container root/runroot came from the local image build in section "Container image and build".
The host's shared rootless podman runtime was temporarily broken for new containers by another session's running container,
with the message
`unable to create a new pause process: open .../overlay-containers/a62f.../userdata/conmon.pid: no such file or directory`.
The run did not touch that other container or run `podman system migrate`,
`podman system reset` or `podman system prune`.
Instead it exported the built image and loaded it into a private
`--root` and `--runroot` under the run's scratch folder,
and all test containers ran with `--network=none`,
2 CPUs,
2 GiB memory,
512 processes,
`--blkio-weight=10`,
a read-only root filesystem,
and writable `/work` alone.

No credentials,
real home directory or repository mount were given to the test containers.
`HOME` was a disposable folder under `/work/cases/<case>/home`;
the `before-enter` binary was copied to a read-only mount at `/opt/before-enter-bin`;
`tmux` used a socket folder under `/work/tmux`;
`TMPDIR` was `/work/tmp`.

Observed undeclared or newly exercised paths:

- `command -v before-enter` on the host is `/home/user/.local/bin/before-enter`,
  a symlink to a `chromapm` launcher at
  `/home/user/.local/share/monochromatic-dev/toolchain-global/launchers/before-enter`.
  Copying that launcher alone into the container made it run as `chromapm`
  and fail with `error: unrecognized subcommand 'check'`.
  The installed real program is
  `/home/user/.local/share/monochromatic-dev/toolchain-global/cargo-monochromatic-before-enter/current/before-enter`,
  version `0.1.0-alpha.10`,
  SHA-256 `17c4ec63b01b74df910f535049d81a3c2fd08a2c4392bc416cc9d06293dc0aee`;
  that file was copied instead.
- One early completion probe accepted Flyline's flycomp prompt.
  Flyline then generated a completion script under the disposable home folder,
  `~/.local/share/bash-completion/completions/echo`,
  through its embedded flycomp code
  (`src/app/mod.rs:1974-2001`).
  The manifest named optional completion scripts under
  `~/.local/share/bash-completion/completions` and the flycomp dependency,
  and no network was available;
  the path was inspected and bounded inside `/work`.
  Every reported case in section "Required cases" disables flycomp with `flyline suggestions --use-flycomp false`.

### Prototype hook and test harness

The prototype hook file is kept in the run's scratch `keep/` folder as `flyline_hook.bash`.
Its full content:

```bash
# prototype/flyline_hook.bash
# Prototype before-enter hook for Flyline v1.11.0.
# Flyline has no readline keymaps; Enter runs this function through runBashCommand,
# then submitOrNewline submits whatever READLINE_LINE holds afterwards.
# Session name for before-enter's once-per-shell mistake reports.
__before_enter_session=$$-$RANDOM
# Set once the missing-program message has been printed in this shell.
__before_enter_missing=

# Asks before-enter about the current Flyline buffer.
# There is no conditional stop in a Flyline action chain: whatever this
# function leaves in READLINE_LINE is what the following submitOrNewline submits.
__before_enter_flyline_check() {
  local text=$READLINE_LINE
  # A blank line runs nothing, as under readline.
  if [[ $text != *[![:space:]]* ]]; then
    return 0
  fi
  # Missing program: report once, then let the line run as typed.
  if ! type -P before-enter > /dev/null; then
    [[ -n $__before_enter_missing ]] || printf '\r\e[Kbefore-enter: command not found; commands run without checks\e[K\n' >&2
    __before_enter_missing=1
    return 0
  fi
  local out count
  local -a lines
  # Flyline holds the whole buffer itself, so bash has no earlier lines yet.
  # Keep the exit code behind a final line of its own so trailing line ends survive.
  out=$(printf '%s\n' "$text" | command before-enter check --shell=bash --hook=a567a6ae10307940 --session="$__before_enter_session" --earlier-lines=0 --ask; printf '|%s' "${PIPESTATUS[1]}")
  mapfile -t lines <<< "$out"
  local asked=
  if [[ ${lines[0]} == ask ]]; then
    asked=1
    lines=("${lines[@]:1}")
  fi
  # A whole answer: run/edit/drop, message count, messages, text to use, exit line.
  if [[ ${lines[-1]} == '|0' && ${lines[0]} =~ ^(run|edit|drop)\ (0|[1-9][0-9]{0,3})$ ]] && (( ${#lines[@]} > BASH_REMATCH[2] + 2 )); then
    count=${BASH_REMATCH[2]}
    # Flyline starts cooked output at column 0 of the typed line without
    # clearing it, so clear the rest of the row around each message.
    if (( count )); then
      printf '\r\e[K' >&2
      printf '%s\e[K\n' "${lines[@]:1:count}" >&2
    fi
    count=$(( count + 1 ))
    printf -v out '%s\n' "${lines[@]:count:${#lines[@]} - count - 1}"
    READLINE_LINE=${out%$'\n'}
    READLINE_POINT=${#READLINE_LINE}
    # run submits the line; edit cannot stay in the editor and will submit;
    # drop becomes an empty submission because the chain always calls submitOrNewline.
    return 0
  fi
  # No whole answer. If the program asked or died or saw Ctrl+C, nobody agreed
  # to the line: under readline the line stayed at the prompt. Here the chain
  # will submit, so emptying the buffer is the only way to keep it from running.
  if [[ -n $asked || -z $out || ${lines[-1]} == *'|130' ]]; then
    printf '\e7\r\n\e[J\e8\e[?25h\e[?7h' >&2
    stty isig iexten opost < /dev/tty 2> /dev/null
    READLINE_LINE=
    READLINE_POINT=0
    return 0
  fi
  # Any other failure or malformed answer: let the line run as typed.
  return 0
}
```

The hook mark `a567a6ae10307940` is the mark printed by `before-enter init bash`
for the installed `0.1.0-alpha.10` program.
It was taken from `before-enter init bash` on the host.
Without it,
`before-enter check` reported `before-enter: the program was updated after this shell was opened` on every call.

The `.bashrc` used for each Flyline case:

```bash
# prototype/case .bashrc for Flyline
HISTFILE="$HOME/.bash_history"
HISTSIZE=100
HISTFILESIZE=100
PS1='PROMPT> '
PROMPT_COMMAND=
source "${FLYLINE_HOOK:-/work/keep/flyline_hook.bash}"
enable -f "${FLYLINE_LIB:-/work/libflyline-unpatched.so}" flyline
flyline mouse --mode disabled
flyline suggestions --auto-suggest false --auto-suggest-inline false --use-flycomp false
flyline editor --show-inline-history false
flyline key bind Enter 'editingBufferMode+!multilineBuffer=runBashCommand(__before_enter_flyline_check)+submitOrNewline'
flyline key bind Ctrl+j 'editingBufferMode+!multilineBuffer=runBashCommand(__before_enter_flyline_check)+submitOrNewline'
flyline key bind Enter 'editingBufferMode+multilineBuffer+cursorAtEndTrimmed=runBashCommand(__before_enter_flyline_check)+submitOrNewline'
flyline key bind Ctrl+j 'editingBufferMode+multilineBuffer+cursorAtEndTrimmed=runBashCommand(__before_enter_flyline_check)+submitOrNewline'
flyline key bind Enter 'editingBufferMode+bufferIsTrimmedEmpty=submitOrNewline'
flyline key bind Ctrl+j 'editingBufferMode+bufferIsTrimmedEmpty=submitOrNewline'
```

The empty-buffer bindings sit last,
so they take priority over the check binding and avoid calling `runBashCommand`
for an empty line;
this removed the extra prompt row the empty submission otherwise caused.

Each case ran in its own container with a fresh 80x24 detached tmux session:

```sh
# prototype/tmux session launch inside the container
tmux -L "$TMUX_SOCKET" -f /dev/null new-session -d -s test -x 80 -y 24 \
  "bash --noprofile --rcfile \"$HOME/.bashrc\" -i"
# keys were sent with tmux send-keys -l -- '<text>' and send-keys '<key>'
# screen state was read with tmux capture-pane -p -t test -S -200
```

`tmux capture-pane -p` reports cells held by tmux;
it is not a capture of OdyTTY's rendered screen.
All captures in this file are that tmux pane text,
with trailing empty rows of the 80x24 pane omitted.

`before-enter` rules lived in `$HOME/.config/monochromatic-dev/before-enter/rules.jsonc`.
The rule files used:

```jsonc
// prototype/rules/rewrite.jsonc
{"rules":[{"name":"typed-to-rewritten","when":"^echo typed(?:\\s|$)","rewrite":{"replace":"^echo typed","with":"echo rewritten"}}]}
```

```jsonc
// prototype/rules/warn.jsonc
{"rules":[{"name":"warn-touch","when":"^touch warned(?:\\s|$)","warn":"this command is warned about"}]}
```

```jsonc
// prototype/rules/warn-short.jsonc
{"rules":[{"name":"ws","when":"^touch warned-command-with-a-very-long-name(?:\\s|$)","warn":"no"}]}
```

```jsonc
// prototype/rules/ask.jsonc
{"rules":[{"name":"ask","when":"^touch typed(?:\\s|$)","rewrite":{"replace":"typed","with":"changed"},"hold":true}]}
```

```jsonc
// prototype/rules/refuse.jsonc
{"rules":[{"name":"holds-echo","when":"^touch refused(?:\\s|$)","hold":true}]}
```

```jsonc
// prototype/rules/rewrite-touch.jsonc
{"rules":[{"name":"touch-typed-to-changed","when":"^touch typed(?:\\s|$)","rewrite":{"replace":"^touch typed","with":"touch changed"}}]}
```

```jsonc
// prototype/rules/warn-cat.jsonc
{"rules":[{"name":"warn-cat","when":"^cat(?:\\s|$)","warn":"this cat is warned about"}]}
```

The readline baseline used the same disposable home layout,
the same rules and `eval "$(before-enter init bash)"`.
For the missing and failing baselines the hook text was baked into the readline
`.bashrc` from `before-enter init bash` before the case ran,
so the missing or failing program was tested at Enter time,
not by breaking the start file during startup.

## Required cases

Each case reports the Flyline v1.11.0 result first,
then the readline result where it differs or confirms the comparison.

### A line a rule rewrites

Command typed:
`echo typed`.
Rule:
`typed-to-rewritten`,
replacing `echo typed` with `echo rewritten`.

Flyline screen after Enter:

```text
# tmux capture for rewrite case
before-enter: you typed: echo typed
PROMPT> echo rewritten
rewritten
PROMPT>
```

`echo rewritten` ran,
`echo typed` did not.
The `.bash_history` file after `history -w` contained:

```text
# history file for rewrite case
echo rewritten
history -w
```

Readline screen and history after Enter were the same text and the same history line.
Verdict for this case under Flyline:
works as under readline.

### A line a rule warns about

Command typed:
`touch warned`.
Rule:
`warn-touch`,
warning text `this command is warned about`.

Flyline screen after Enter:

```text
# tmux capture for warn case
before-enter: rule "warn-touch": this command is warned about
PROMPT> touch warned
PROMPT>
```

The warning appeared on its own row and the submitted prompt line followed it,
the typed command ran and created `warned`,
and history held `touch warned` followed by `history -w`.
Readline screen had the same two populated rows and the same history.

Without the clearing escapes `\r\e[K` and `\e[K` in the prototype hook,
a warning shorter than the typed line left the tail of the typed line after the warning.
With rule `ws` warning `no` and the typed line `touch warned-command-with-a-very-long-name`,
the raw capture with the hook before that fix was:

```text
# tmux capture for short-warning case before clearing fix
before-enter: rule "ws": nod-with-a-very-long-name
PROMPT> touch warned-command-with-a-very-long-name
PROMPT>
```

Readline showed the clean row `before-enter: rule "ws": no`.
After adding the clearing escapes the Flyline capture became:

```text
# tmux capture for short-warning case after clearing fix
before-enter: rule "ws": no
PROMPT> touch warned-command-with-a-very-long-name
PROMPT>
```

The command ran and history held `touch warned-command-with-a-very-long-name` in both readings.
Verdict for this case under Flyline:
the warning and execution work,
but Flyline's cooked-mode transition writes at column 0 without clearing the row,
so the hook must clear the row around messages.

### A line a rule asks about

Command typed:
`touch typed`.
Rule:
`ask`,
holding the line and rewriting `typed` to `changed`.

#### The question

Flyline screen while the question was open:

```text
# tmux capture for ask question under Flyline
PROMPT> touch typed
  before-enter: rule "ask" held the line
> 1  touch changed   ask
  0  touch typed   as you typed it
  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

Readline screen while the same question was open:

```text
# tmux capture for ask question under readline
  before-enter: rule "ask" held the line
> 1  touch changed   ask
  0  touch typed   as you typed it
  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

The question rows came from `before-enter` itself in both shells.
Under Flyline the typed prompt line remained on the screen before the question rows;
under readline the typed line was not present in the capture.

#### Answer yes

Pressed Enter on the marked `touch changed` line.
Flyline screen after the answer:

```text
# tmux capture for ask yes under Flyline
PROMPT> touch typed
PROMPT> touch changed
PROMPT>
```

`changed` was created,
`typed` was not,
and history held `touch changed` then `history -w`.
Readline ran the same command and had the same history,
with screen `PROMPT> touch changed` then `PROMPT>`.
Flyline left the original `PROMPT> touch typed` row on screen before the submitted row.

#### Answer no

Pressed `0`,
which ran the typed line.
Flyline screen after the answer:

```text
# tmux capture for ask no under Flyline
PROMPT> touch typed
PROMPT> touch typed
PROMPT>
```

`typed` was created,
`changed` was not,
and history held `touch typed` then `history -w`.
Readline ran the same command and had the same history,
with screen `PROMPT> touch typed` then `PROMPT>`.

#### Ctrl+C at the question

Pressed Ctrl+C while the question was open.
Flyline screen after Ctrl+C:

```text
# tmux capture for ask Ctrl+C under Flyline
PROMPT> touch typed
PROMPT>
PROMPT>
```

Neither `typed` nor `changed` was created,
and history held only `history -w` from the follow-up command.
Readline screen after Ctrl+C was:

```text
# tmux capture for ask Ctrl+C under readline
PROMPT>
```

Readline also created neither file and held only `history -w`.
Under Flyline the drop was the empty-submission approximation:
the typed line did not run and history was clean,
but a second empty prompt row remained.

### A line a rule refuses

`before-enter 0.1.0-alpha.10` has no rule key that refuses a line directly.
Its drop answer is produced by answering Escape or Ctrl+C at a held question,
or by Ctrl+C while a check runs.
The refusal case used rule `holds-echo`,
which holds `touch refused` with no rewrite and asks the question;
Escape was pressed at the question.

Flyline screen while the question was open:

```text
# tmux capture for refusal question under Flyline
PROMPT> touch refused
  before-enter: rule "holds-echo" held the line
> 0  touch refused   as you typed it
  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

Flyline screen after Escape:

```text
# tmux capture for refusal drop under Flyline
PROMPT> touch refused
PROMPT>
PROMPT>
```

No `refused` file existed.
The next command `history -w` ran from a usable prompt with an empty buffer,
and history held only `history -w`.
Readline after Escape showed `PROMPT>` with neither file created and the same history.

Under unmodified Flyline this drop was produced by setting `READLINE_LINE=""`
and letting the chain submit an empty command.
The observable result differs from readline's drop in the screen:
Flyline keeps the typed row and shows two prompt rows,
while readline shows one empty prompt.
In the patched Flyline build the drop stopped the action chain instead,
showed `PROMPT> touch refused` then one `PROMPT>`,
and left the same clean history and empty buffer.

### A line no rule matches

Command typed:
`touch unmatched`.

Flyline screen after Enter:

```text
# tmux capture for no-rule match under Flyline
PROMPT> touch unmatched

PROMPT> touch unmatched
PROMPT>
```

The file `unmatched` was created and history held `touch unmatched`.
Readline screen had no blank row:

```text
# tmux capture for no-rule match under readline
PROMPT> touch unmatched
PROMPT>
```

The blank row under Flyline came from calling `runBashCommand` with no messages:
any command that passes through the check leaves the typed row,
a blank row,
then the submitted prompt row.
Plain Flyline without the hook did not leave the blank row.

### An empty line

Enter was pressed at the empty prompt.
Flyline screen after Enter:

```text
# tmux capture for empty line under Flyline
PROMPT>
PROMPT>
```

History held only the follow-up `history -w`;
no command ran.
Readline showed the same two prompt rows and the same history.
Without the `bufferIsTrimmedEmpty` binding,
calling `runBashCommand` on the empty line added a third prompt row.

### A command of several lines

Typed line by line:
`if true; then`,
Enter,
`touch typed`,
Enter,
`fi`,
Enter.
Rule:
`touch-typed-to-changed`.

Flyline screen after the first Enter:

```text
# tmux capture for multiline after first Enter under Flyline
PROMPT> if true; then

PROMPT> if true; then
2∙
unknown
```

The blank row was from `runBashCommand`;
the second prompt with `2∙` and the word `unknown` were Flyline's own continuation-prompt display,
also present in plain Flyline without the hook.

Flyline screen after the second Enter:

```text
# tmux capture for multiline after second Enter under Flyline
PROMPT> if true; then

PROMPT> if true; then
before-enter: you typed: if true; then
PROMPT> if true; then
2∙touch changed
3∙
```

The inner command was rewritten from `touch typed` to `touch changed`.
Flyline screen after the final Enter:

```text
# tmux capture for completed multiline under Flyline
PROMPT> if true; then

PROMPT> if true; then
before-enter: you typed: if true; then
PROMPT> if true; then
2∙touch changed
3∙fi
PROMPT>
```

Only `changed` was created,
not `typed`.
History held:

```text
# history file for multiline case
if true; then touch changed; fi
history -w
```

Readline created only `changed` and held the same history;
its continuation prompt was `>` instead of `2∙`,
and its screen had one less blank row.
The rewrite of the command inside an unfinished multiline buffer worked in both shells.

### Enter while a completion list is open

The case home contained files `alpha-file` and `beta-file`.
Typed `cat ` and pressed Tab,
which opened Flyline's completion list:

```text
# tmux capture for completion list under Flyline
PROMPT> cat
alpha-file   1sec
beta-file    1sec
# 1/2; Total: 2; FilenameExpansion (0.3ms)
```

Pressed Enter with the list open:

```text
# tmux capture for Enter with completion list open under Flyline
PROMPT> cat alpha-file
```

Flyline accepted the selected completion into the buffer and did not submit the line;
`before-enter` was not called on that Enter.
A second Enter then checked the completed line:

```text
# tmux capture for second Enter after completion under Flyline
before-enter: rule "warn-cat": this cat is warned about
PROMPT> cat alpha-file
PROMPT>
```

The command ran and history held `cat alpha-file ` then `history -w`.
Under readline,
Enter with the completion list open submits the buffer,
so `before-enter` ran on that Enter and the warning appeared before the command ran.
Flyline's completion table intercepting Enter is Flyline's editor behavior,
not a bypass by the hook:
the hook's user Enter binding did not fire while the completion context was active,
and the default completion-accept entry action took the key.

### before-enter missing from PATH

The case ran with `/opt/before-enter-bin` removed from `PATH`.
Typed `touch first`,
then `touch second`.

Flyline screen after both commands:

```text
# tmux capture for missing before-enter under Flyline
before-enter: command not found; commands run without checks
PROMPT> touch first
PROMPT> touch second
PROMPT>
```

The warning appeared once,
both files were created,
and history held `touch first`,
`touch second`,
`history -w`.
Readline with the hook loaded before the program disappeared showed the same warning once,
the same two commands and the same history.
A readline shell whose start file itself calls the missing `before-enter init bash`
does not load the hook and instead prints bash's `command not found` at startup,
which is a different situation from the program disappearing after the hook is loaded.

### before-enter failing

The failing program was a fake `before-enter` on `PATH` before the real one:

```sh
#!/bin/sh
printf 'fail-test\n' >&2
exit 1
```

Typed `touch ran`.

Flyline screen after Enter:

```text
# tmux capture for failing before-enter under Flyline
fail-testouch ran
PROMPT> touch ran
PROMPT>
```

Flyline's cooked-mode transition wrote at column 0 of the typed row;
`fail-test` overwrote the start of `PROMPT> touch ran`,
leaving `fail-testouch ran`.
The line still ran as typed,
`ran` was created,
and history held `touch ran` then `history -w`.
Readline showed `fail-test` on its own row before `PROMPT> touch ran`,
created `ran`,
and held the same history.
A second failing test with a fake program that printed `garbage` and exited 0
let the line run silently as typed under both shells,
with `ran` created and the same history.
The prototype hook parses and prints before-enter's protocol messages itself,
so it clears and separates those messages;
stderr from a failing program goes straight to the terminal before the hook can clear it,
which is why the failing-program screen still overlapped the typed row.

## Other things found that break or differ

### The Tab edit answer runs the line under unmodified Flyline

The ask rule held `touch typed` and offered `touch changed`.
At the question,
Tab asks before-enter to put the marked line back at the prompt
for editing,
without running it.

Unmodified Flyline screen after Tab:

```text
# tmux capture for Tab edit under unmodified Flyline
PROMPT> touch typed
PROMPT> touch changed
PROMPT>
```

The `changed` file existed immediately after Tab,
and history held `touch changed`.
Readline screen after Tab:

```text
# tmux capture for Tab edit under readline
PROMPT> touch changed
```

Under readline the file did not exist after Tab;
pressing Enter afterwards ran the line.
The Flyline action chain has no conditional stop,
so the `edit` answer from before-enter cannot keep the line at the prompt;
the following `submitOrNewline` submits it immediately.
With the patched Flyline build the `changed` file was absent after Tab
and the line stayed at the prompt,
matching readline's behavior.

### Ctrl+C while the check runs

A fake slow `before-enter` wrote a marker,
slept five seconds,
then executed the real program.
Typed `touch ctrl-c-file`,
Enter,
then Ctrl+C once the marker existed.

Flyline screen after Ctrl+C and the next attempted command `touch alive-file`:

```text
# tmux capture for Ctrl+C during check under Flyline
^COMPT> touch ctrl-c-file
touch alive-file
```

Neither `ctrl-c-file` nor `alive-file` existed,
the prompt did not return to a usable state,
and `history -w` did not run.
Readline returned to a clean empty prompt without creating `ctrl-c-file`,
then ran `touch alive-file`.
A control with plain Flyline and a binding that only runs
`runBashCommand("sleep 5")+submitOrNewline` also showed the corrupted `^COMPT> touch ctrl-c-file` row after Ctrl+C,
but then printed a working prompt,
ran the typed command and later ran `touch alive-file`.
So Flyline's cooked-mode transition already corrupts the row on Ctrl+C during a Bash command;
the prototype before-enter hook made the failure worse by leaving the shell unusable.

### Extra blank row and duplicated rows from runBashCommand

Because the hook runs inside `runBashCommand`,
every non-empty submission passes through Flyline's `with_cooked_terminal`,
which writes `\r` on the typed row before running the Bash command.
When the hook prints no message the result is an extra blank row
(seen in the no-rule case and the multiline case);
when a warning or rewrite message is printed,
the hook's clearing escapes make the message row clean.
After a question that returned to the editor,
the original typed row also remains on screen before the next prompt row
(ask yes,
ask no,
and the patched refusal and edit cases).
No such rows appeared under readline.

### Warning and stderr overwrite the typed row without clearing

Detailed under "A line a rule warns about" and "before-enter failing":
Flyline does not clear the typed row before cooked Bash output,
so a message shorter than the typed line leaves its tail
and a failing child's stderr writes over the prompt prefix.
The hook can clear its own protocol messages;
it cannot clear stderr that a failing program writes directly before the hook regains control.

## Patched Flyline experiment

A small patch was tested to see whether refusing and editing can be made to work
without the empty-submission approximation.
It adds a stop flag to the action loop and lets a Bash command set an environment
variable that stops the remaining actions of the same key event.

```diff
# flyline v1.11.0 prototype patch
--- a/src/app/mod.rs
+++ b/src/app/mod.rs
@@ -398,6 +398,9 @@
     pub(super) path_warming_subshell: Option<SubshellHandle<shell::PathScanPayload>>,
     pub(super) git_warming_subshell: Option<SubshellHandle<Option<crate::git::GitRepoPayload>>>,
     pub(super) fuzzy_history_session_filter_active: bool,
+    /// Prototype before-enter hook: stop the remaining actions of this key
+    /// after a Bash command asked the editor to keep the line at the prompt.
+    pub(super) stop_action_chain: bool,
 }
@@ -550,6 +553,7 @@
             path_warming_subshell,
             git_warming_subshell,
             fuzzy_history_session_filter_active: false,
+            stop_action_chain: false,
         };
@@ -1374,11 +1378,23 @@
             }
         }
 
+        // Prototype: a hook sets FLYLINE_BASH_COMMAND_STOP=1 to keep the line
+        // in the editor and stop the rest of this key's actions (for drop/edit
+        // and for a check that died while asking).
+        if shell::backend()
+            .env_var("FLYLINE_BASH_COMMAND_STOP")
+            .as_deref()
+            == Some("1")
+        {
+            self.stop_action_chain = true;
+        }
+
         // 4. Unset READLINE_* variables (matching GNU Readline unbind_readline_variables)
         let _ = shell::backend().unset_env_var("READLINE_LINE");
         let _ = shell::backend().unset_env_var("READLINE_POINT");
         let _ = shell::backend().unset_env_var("READLINE_MARK");
         let _ = shell::backend().unset_env_var("READLINE_ARGUMENT");
+        let _ = shell::backend().unset_env_var("FLYLINE_BASH_COMMAND_STOP");
     }
--- a/src/app/actions/keyboard.rs
+++ b/src/app/actions/keyboard.rs
@@ -3538,6 +3538,7 @@
 
     pub fn handle_key_event(&mut self, key: KeyEvent) {
         let _timer = crate::perf::PerfTimer::start("handle_key_event");
+        self.stop_action_chain = false;
         let initial_leader_time = self.leader_key_active_at;
         let raw_key = key;
         let key = apply_remappings(raw_key, &crate::settings().key_remappings);
@@ -3601,6 +3602,10 @@
                 }
                 log::trace!("Matched binding: {}", action.as_str());
                 action.run(self, key);
+                if self.stop_action_chain {
+                    log::debug!("Stopping remaining actions because a Bash command asked to stay");
+                    break;
+                }
             }
         }
```

The patched hook file `flyline_hook_patched.bash` is the same as the unpatched hook with these changes:

- It starts with `unset FLYLINE_BASH_COMMAND_STOP`.
- On the `edit` and `drop` answers it sets `FLYLINE_BASH_COMMAND_STOP=1`
  and leaves the buffer as before-enter returned it (`edit` text or empty for `drop`).
- On asked-no-answer,
  empty output or exit 130 it sets
  `FLYLINE_BASH_COMMAND_STOP=1` and leaves the typed line in `READLINE_LINE` instead of clearing it.
- On `run` it leaves the variable unset,
  so `submitOrNewline` submits as before.

The patched build was tested with the same cases and the same tool versions:
rewrite,
warn,
ask yes,
ask no,
Ctrl+C at the question,
Tab edit,
refusal Escape,
no-rule,
empty line,
multiline,
completion list,
missing program,
failing program and garbage output.

Patched results that changed:

- Tab edit left `touch changed` at the prompt and did not create `changed` until the next Enter,
  matching readline.
- Refusal Escape left one empty prompt and did not create `refused`,
  with history holding only `history -w`;
  the screen kept the original typed row on screen before the prompt,
  but the line stayed in the editor instead of submitting an empty command.
- Asked-no-answer kept the typed line at the prompt instead of clearing it.

Patched results that did not change:

- Rewrite,
  warn,
  ask yes/no,
  multiline,
  completion list,
  missing and failing kept the same command,
  history and fallback outcomes.
- The no-rule blank row,
  the original typed row on screen before submitted or question rows,
  the `fail-test` overlap from failing stderr,
  and the Ctrl+C-during-check corruption were still present,
  because they come from `runBashCommand`'s cooked-mode transition and terminal handling
  rather than from the action chain.

## Verdict

Verdict:
under Flyline `v1.11.0` as tagged and built here,
`before-enter` works in part.
Rewrite,
warn,
ask yes/no and Ctrl+C at the question,
multiline checking,
completion-list coexistence,
missing-program fallback and failing-program fallback work for the command,
file and history outcomes with the differences recorded;
refusal via the empty-submission approximation does not run the line and leaves history clean,
but it is not the same observable drop as readline (it adds a prompt row and does not keep the editor session);
the Tab edit answer runs the line instead of keeping it at the prompt;
and Ctrl+C while the check runs left the shell unusable.

With the documented small Flyline patch and patched hook,
refusal and the Tab edit answer keep the line in the editor without submitting,
and every required case tested produced the same command,
file and history outcomes as readline.
Under the owner's "In full" requirement,
unmodified Flyline v1.11.0 does not satisfy refusal in full;
Flyline qualifies only if that patch,
or an equivalent change in Flyline,
is accepted and carried.
Screen-level differences from `runBashCommand`'s cooked-mode transition
(extra blank rows,
original typed row on screen before submitted rows,
stderr overlap,
and Ctrl+C corruption during a Bash command) remain open even with the action-chain patch.

## Disagreements with readings in the brief and audit

- The brief's reading that copying the binary found by `command -v before-enter` is enough was wrong on this host:
  that path is a `chromapm` launcher that needs a sidecar `.launch` file.
  Copying only the launcher ran `chromapm` and failed with `error: unrecognized subcommand 'check'`.
  The installed real program had to be copied from the toolchain's
  `cargo-monochromatic-before-enter/current/before-enter` target.
- The audit's reading that no Flyline action can conditionally refuse a line in the same chain
  is confirmed for unmodified v1.11.0.
  Submitting an emptied buffer does not leave the same observable result as before-enter's drop:
  it leaves an extra prompt row and does not keep the editor session.
  The audit did not mention that before-enter's `edit` answer has the same problem,
  because the chain always submits and runs the edited line.
- The audit's proposed direction of a source change is confirmed,
  but a full flow-control return from every action was not needed for this prototype:
  a stop flag on the app checked after each action,
  set by a bash-command-controlled variable in `run_bash_command`,
  was enough to keep or stop the following `submitOrNewline`.
- The brief's reading that `tmux capture-pane` shows what tmux holds and not what OdyTTY draws was followed:
  the captures here are tmux screen cells,
  not OdyTTY rendering.
  No OdyTTY capture was run.

## What could not be done

- No OdyTTY terminal was run;
  screen behavior in OdyTTY could differ from tmux in cursor,
  row clearing and question drawing,
  especially for the blank-row and question-keeps-typed-row effects.
- Code review on 2026-12-20 had no second vendor review of this prototype;
  the patch was only tested in the disposable container.
- The prototype did not test `BEFORE_ENTER=off`,
  Up-arrow history recall,
  aliases or `read -e` prompts under Flyline;
  those were outside the cases named in the task brief.
- Failing-program stderr was not routed through the hook's clearing path,
  so its screen overlap remains a known open defect rather than a fixed script.
