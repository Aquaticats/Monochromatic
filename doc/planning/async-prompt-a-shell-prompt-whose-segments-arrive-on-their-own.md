# async-prompt: a shell prompt whose segments arrive on their own

Status:
an unapproved first draft.
Written by the Claude Code session that put the questions of 2026-12-20 to the owner;
no reviewer has read it.
The owner has accepted none of it as a design.
Each choice it rests on is the owner's and is quoted in
[owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md);
what this page adds to those choices is marked as a proposal.
Nothing is built.
Left to do:
a review at the design's gate,
and the owner's acceptance.

## What it is for

`async-prompt` draws the owner's prompt in bash,
zsh,
fish and PowerShell,
on Linux and for PowerShell on Windows too,
in place of Starship.
What it must do is in [the planning record](bash-prompt-to-replace-starship.md),
section `What the owner requires`;
what was measured and what each shell's prototype showed are in the same record.
This page says how the pieces fit.

## What a person sees

- The prompt appears at once,
  with every segment whose value is known at once:
  the folder,
  the branch,
  the clock,
  the last command's duration,
  the user and host,
  background jobs,
  the container marker,
  the shell marker and the prompt character.
- A slow segment shows its value from the last prompt in the same folder,
  dimmed and with a mark,
  until its fresh result arrives.
  In a folder seen for the first time it shows nothing until then.
- Each fresh result replaces its own segment when it arrives,
  whatever the others are doing.
- When a line is too narrow,
  whole segments flow onto more rows,
  and the group at the right edge sits at the right edge of the last row.
  One segment wider than the window is cut,
  with `…` where the cut is.
- When Enter runs a command,
  the work the prompt started ends,
  and nothing is painted after it.
- Where a shell cannot keep the picture right,
  the picture is wrong until the next prompt.
  The owner accepted that:
  "It's fine if the display is very broken".
  Section `What stays wrong` lists the cases.

## The parts

### One program

`async-prompt` is one Rust program,
in the package `package/async-prompt/cli`,
shaped like its sibling `package/before-enter/cli`.

Proposal,
not chosen:
its commands.

- `async-prompt init <shell>` prints the hook for that shell,
  kept as a file in the package and built into the program,
  as `before-enter init` does.
  A person adds one line to the shell's startup file.
- A command the hook runs before each prompt.
  It is given what only the shell knows:
  the window's width,
  the last command's exit status and duration,
  the count of background jobs.
  It prints the text of the prompt as it can be drawn at once,
  and for the shells that need it the count of rows to reserve.
- That same command leaves one worker behind for this prompt.

### One worker for each prompt

Proposal,
not chosen.

The worker starts the work of every slow segment at the same moment,
each as its own child process or file read:
the `git status` call
and each tool's version command.
As each result arrives,
the worker lays the lines out again and hands the new text to the shell by that shell's own route,
which section `Each shell` gives.

The worker ends when every segment has its result,
or when the shell's hook ends it at Enter,
whichever comes first.
It ends the child processes it started.
This is how "what a prompt starts ends with that prompt" is kept:
between two prompts nothing of ours runs.

A segment that never answers needs a limit after which the worker gives up on it.
That limit is a shipped number and needs a measurement or the owner's decision beside it;
none is chosen.

### Segments and where their values come from

Known at once,
from the shell or the system:

- `folder`,
  the working folder.
- `git-branch`,
  from Git's own files,
  as the owner chose:
  "Read HEAD instead."
  The program finds the repository's Git folder as Git does:
  from `GIT_DIR`,
  or else by looking for `.git` in the working folder and in each folder over it,
  stopping at `GIT_CEILING_DIRECTORIES` and at a file system boundary unless `GIT_DISCOVERY_ACROSS_FILESYSTEM` is set
  (git(1),
  section `ENVIRONMENT VARIABLES`).
  A `.git` that is a file names the Git folder on its `gitdir:` line,
  as each linked worktree of this repository has.
  It then reads that folder's `HEAD`.
  In a probe with Git 2.56.1 on 2026-12-20,
  `HEAD` held `ref: refs/heads/<name>` on a branch,
  in a linked worktree too,
  and an object id alone on a detached head,
  which is shown short.
  A repository that keeps its references in reftable held `ref: refs/heads/.invalid` there
  while `git symbolic-ref HEAD` gave `refs/heads/master`;
  as the owner chose,
  "Wait for status":
  there the branch shows nothing until the status call's own branch line arrives,
  and wherever that line differs from what `HEAD` gave,
  it replaces it.
- `git-operation`,
  from the marker files Git keeps in its folder,
  `rebase-merge`,
  `MERGE_HEAD` and the like.
  The folder found for the branch serves here too,
  as the owner chose:
  "Reuse the folder",
  so no second `git` process runs.
- `clock`,
  the time the prompt appeared.
- `duration`,
  from the moment the hook noted at Enter.
- `character`,
  with the last exit status.
- `shell`,
  the shell marker.
- The user and host,
  background jobs,
  and the container or network namespace marker,
  each under the condition Starship shows it.

Slow,
from a child process or a file:

- `git-status`,
  from one `git status --porcelain=v2 --branch --show-stash` with optional locks off.
  A child that is ended before it finishes has no result:
  the worker goes by its exit status,
  never by output that stops early.
- `gcloud`,
  the account and region,
  from Google Cloud's configuration files,
  read in the order `gcloud` itself reads them
  ([the record of how they are resolved](bash-prompt-to-replace-starship-evidence/how-google-clouds-active-account-and-region-are-resolved-2026-12-20.md)):
  the folder from `CLOUDSDK_CONFIG`,
  else `~/.config/gcloud`,
  or `%APPDATA%\gcloud` on Windows;
  the active configuration from `CLOUDSDK_ACTIVE_CONFIG_NAME`,
  else the file `active_config`;
  the account from `CLOUDSDK_CORE_ACCOUNT`,
  else `[core] account`;
  the region from `CLOUDSDK_COMPUTE_REGION`,
  else `[compute] region`;
  each value from the installation's own `properties` file when the configuration has none.
  A flag given to one `gcloud` command is not seen by a prompt.
  Starship 1.28.0 reads less than this,
  and the record lists each case where it would show another account or region than `gcloud` reports.
  On this machine a reading of the files alone gave the same account and region as `gcloud config get-value`.
- Tool versions.
  Each built-in ships as an entry of the declared kind:
  the files that switch it on,
  the command,
  and a pattern for its output.
  The built-ins are the ones the survey found:
  `bun`,
  `nodejs`,
  `rust`,
  `python`,
  `kotlin`,
  `c`,
  `java`,
  `gradle`,
  `deno`,
  `terraform` and `typst`,
  and a package's own version.
  Code is written beside an entry only where one command cannot give what Starship shows,
  as the owner chose,
  and [the record of what Starship prints for each](bash-prompt-to-replace-starship-evidence/what-starship-prints-for-each-tool-version-and-from-what-2026-12-20.md) says where:
  an entry alone gives `bun`,
  `nodejs`,
  `kotlin`,
  `deno` and `typst`;
  code is needed for `rust` (the toolchain `rustup` would choose),
  `python` (three commands tried in turn,
  and the virtual environment),
  `c` (three compilers tried in turn,
  and which one answered),
  `java` (`JAVA_HOME`),
  `gradle` (a file read,
  no command),
  `terraform` (the workspace,
  and `tofu` when `terraform` is missing) and `package` (a manifest reader for each ecosystem).
- Any segment the configuration declares.

### Layout

The configuration names each line's segments in a `start` list and an `end` list.
For each line,
the program places the `start` segments from the left in order,
with a gap between them.
A segment that does not fit starts a new row.
The `end` segments go at the right edge of the last row,
or on a row of their own when they do not fit there.
A segment with no value takes no room.
One segment wider than the window is cut to the window with `…`,
at the end its `cut` setting names.
Width is counted with the `unicode-width` crate.

The layout is code of our own that needs no terminal,
so it is tested as `before-enter` tests its question's layout:
over many window sizes,
no row wider than the window and no segment split.

### Configuration

Its shape is the draft in [the planning record](bash-prompt-to-replace-starship.md),
section `A draft of the configuration`,
which the owner chose "As drafted".
The program ships a full default,
so a person writes only what they change.
The file is `.jsonc` in the folder `async-prompt` under `${XDG_CONFIG_HOME:-~/.config}/monochromatic-dev/`,
read with `monochromatic-jsonc-edit`.
Where it lives on Windows is not chosen.

A `rewrite` has `replace` and `with`,
replaces every match,
and takes `$1`,
`${name}` and `$$` as `before-enter` does.
The mask of the Google Cloud account is one such rewrite,
shown in the draft.

### What is kept between prompts

One state file,
under `${XDG_STATE_HOME:-~/.local/state}/monochromatic-dev/async-prompt/`,
where `before-enter` keeps its own.
It holds two things:

- for a folder and a window width,
  the rows the last prompt there ended up needing,
  which bash and PowerShell reserve;
- for a folder,
  the last value of each slow segment,
  shown dimmed and marked until the fresh one arrives.

Proposal:
a value is stored as it was shown,
after its rewrites,
so the masked account is what reaches the file and the address itself never does.

## Each shell

Each route is the one its prototype ran.
None was run in OdyTTY or in Windows Terminal.

### zsh

The hook opens a pipe and gives its descriptor to `zle -F`.
The worker writes each new prompt text to the pipe;
the handler sets `PROMPT` and calls `zle reset-prompt`,
which draws the whole prompt again and moves the input line when the prompt's height changes.
A `TRAPWINCH` handler lays the lines out again when the window changes size.
`preexec` ends the worker.
Evidence:
[the zsh record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-zsh-2026-12-20.md).
A signal trap was the other route there,
and printed an error into a command's output when used without a guard;
this draft takes the descriptor.

### fish

`fish_prompt` prints the current text.
The worker makes a new text known and the shell asks for `commandline --function repaint`,
from a handler for a signal or for a job's exit;
both ran.
fish runs `fish_prompt` again by itself when the window changes size,
and moves the input line when the prompt grows.
`fish_preexec` ends the worker and gives the next prompt its own results.
A repaint is never asked for in a key binding at Enter:
that is the recorded fault that merges lines typed ahead,
and the prototype's two handlers did not merge them.
Evidence:
[the fish record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-fish-2026-12-20.md).

### PowerShell on Windows

The `prompt` function returns the current text,
with its extra rows declared through `Set-PSReadLineOption -ExtraPromptLineCount`.
An event action calls `[Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()` when a result arrives,
and it returned without a key.
A key handler for Enter ends the worker before the line is accepted.
Evidence:
[the PowerShell on Windows record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md).

### PowerShell on Linux

The `prompt` function returns the current text,
with its extra rows declared through `Set-PSReadLineOption -ExtraPromptLineCount`,
so a redraw PSReadLine makes by itself,
as at clear screen,
shows the latest values.
A late result is painted by the worker itself,
as in bash:
it saves the cursor,
moves up to the reserved row,
paints,
and restores,
and it never calls `InvokePrompt()`.
On `pwsh` 7.7.1 with PSReadLine 2.4.5 that painted every late result with no key pressed.
`InvokePrompt()` from an event action,
the route that works on Windows,
painted the first late result and held later ones until keys,
on that release too,
which does not meet "displayed async vs each other" for a person who is not typing.
That requirement,
with the owner's "It's fine if the display is very broken",
leaves the writer.
What it costs,
from the same record:
with a wrapped typed line or a command of several lines the writer paints over the prompt row on the screen until the next prompt;
a result during a command's output overwrote a row of it,
which the worker ending at Enter is meant to prevent,
as a key handler for Enter did on Windows;
after a change of window size and at the bottom row the picture is wrong and stays so.
Evidence:
[the PowerShell on Linux record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-linux-2026-12-20.md),
its cases with a direct writer.

### bash

bash with readline cannot draw its own prompt again,
so the worker paints the reserved rows itself:
it saves the cursor,
moves up to the reserved row,
paints,
and restores.
How many rows are reserved is what the last prompt in the same folder at the same window width needed,
as the owner chose.
Evidence:
[the bash record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md).

The worker is ended when a command starts by a command substitution the hook appends to `PS0`,
beside the mark `before-enter` keeps there.
`PS0` is expanded only when a command is about to run,
so when `before-enter` drops a line,
hands it back for editing,
or is answered with Ctrl+C,
no command runs and the worker goes on painting the same prompt,
which is what those cases need.
With the real `before-enter` hook loaded beside a prototype worker,
every `before-enter` outcome tested gave the same command and history as without the worker:
a line no rule touches,
a rewrite,
a warning,
a held line answered with run,
edit and drop,
and Ctrl+C at the question.
The question `before-enter` draws under the cursor survived results painted over it.
`before-enter`'s own prompt flag read the same,
`$?` was unchanged,
and the two hooks gave identical screens in either order of loading.
The `PS0` addition cost about 0.45 to 0.53 ms for each command.
Without it,
a late result overwrote a row of the command's output for good.
Evidence:
[`before-enter` beside the writer](bash-prompt-to-replace-starship-evidence/before-enter-beside-the-repaint-in-bash-2026-12-20.md).

## What stays wrong

From the prototypes,
with a worker that ends at Enter:

- In every shell,
  one segment wider than the window is cut.
- In zsh,
  the first line is not drawn again while a command of several lines is being typed.
- In bash,
  after clear screen and after a completion listing the first line is missing or off the prompt until a result arrives or the next prompt comes,
  and with a wrapped typed line or a command of several lines the writer paints over typed text on the screen,
  while what the shell runs is unchanged.
  A command of several lines is still being typed or checked when `PS0` has not yet ended the worker,
  so this stays wrong with the worker ended at Enter.
- In PowerShell on Linux,
  with a wrapped typed line or a command of several lines the writer paints over the prompt row until the next prompt,
  and after a change of window size and at the bottom row the picture is wrong and stays so.
- In bash and PowerShell,
  the first prompt in a folder not seen before can have a row too few,
  and what does not fit is cut until the next prompt.
- In PowerShell,
  a prompt that grows past its declared rows leaves a stale line and moves the prompt down,
  and a repaint after a change of window size is wrong.

## How it is tested

As `before-enter` is:
real shell sessions driven through a pseudo-terminal with `portable-pty`,
disposable home folders,
and layout tests that need no terminal.
Whether `portable-pty` drives a console on Windows is not checked.
Before it is trusted on the owner's machine it is run by hand in OdyTTY.

## Not decided

- Colours,
  symbols,
  the text between a segment's values,
  the gap between segments,
  and the mark of an old value.
- The limit after which the worker gives up on a segment.
- On Windows:
  where the configuration and the state file live,
  and how the program reaches `PATH`.
- The names of the program's commands.
