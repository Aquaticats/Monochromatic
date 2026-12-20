# async-prompt: a shell prompt whose segments arrive on their own

Status:
an unapproved draft,
revised on 2026-12-20 after two reviews.
Written by the Claude Code session that put the questions of 2026-12-20 to the owner.
An independent review by DeepSeek through Pi,
and a gate review by Claude Sonnet,
which is a second pass because a Claude model wrote the draft,
each read the first draft;
this text answers their findings.
The owner accepted it as the plan to build from on 2026-12-20
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section `The async-prompt design is accepted, with three choices of what the person sees`),
with its proposals as written.
Each choice it rests on is the owner's and is quoted in
[owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md);
what this page added starts with "Proposal",
and the owner's acceptance covers those as written.
Nothing is built.
The prototypes the reviews asked for are in.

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
  an operation in progress,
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
- When a command starts,
  or a new prompt appears without one,
  the work the earlier prompt started ends,
  and nothing of it is painted after that.
- The Google Cloud account is never shown unmasked,
  not even when the configuration is wrong.
- Where a shell cannot keep the picture right,
  the picture is wrong;
  section `What stays wrong` lists each case,
  which ones mend at the next prompt and which stay in the scrollback.
  In bash and PowerShell on Linux,
  the start of a typed line can be painted over on the screen,
  while what the shell runs is unchanged.
  The owner chose that the worker ends when a continuation line appears,
  so a command of several lines is not painted over;
  a single long line that wraps still can be.

## The parts

### One program

`async-prompt` is one Rust program,
in the package `package/async-prompt/cli`,
shaped like its sibling `package/before-enter/cli`.

Proposal:
its commands.

- `async-prompt init <shell>` prints the hook for that shell,
  kept as a file in the package and built into the program,
  as `before-enter init` does.
  A person adds one line to the shell's startup file.
- `async-prompt start`,
  which the hook runs once for each new prompt.
  It is given what only the shell knows:
  the window's width,
  the last command's exit status and duration,
  the count of background jobs.
  It reads no Git status and starts no tool:
  it reads files and the state file only.
  It prints the prompt as it can be drawn at once,
  the count of rows to reserve where the shell needs it,
  and how to reach the worker it leaves behind.
  It returns before the worker does any work.
  Its time is to be measured against Starship's whole prompt here,
  0.078 to 0.098 s;
  no budget is chosen.
- `async-prompt render`,
  which zsh,
  fish and PowerShell run when they draw the prompt again.
  It lays out the results the worker has written so far at the width it is given,
  and starts nothing.

### When a prompt starts and ends

Proposal,
not chosen,
and not shown as a whole by any prototype:
each shell prototype ran one part of this cycle,
none ran all of it for many prompts in a row.

- The hook that runs before each new prompt first ends the worker of the prompt before,
  if any,
  then runs `async-prompt start`.
  So an empty Enter,
  Ctrl+C at a prompt,
  or a line `before-enter` dropped,
  which start no command,
  still end the old worker when the new prompt appears.
  Where each shell runs that hook:
  bash at `PROMPT_COMMAND`,
  zsh at `precmd`,
  fish at an `--on-event fish_prompt` handler,
  and PowerShell in the `prompt` function only when a flag the Enter key handler sets says this is a new prompt,
  because fish and PowerShell run their prompt function again on every repaint.
  A repaint runs `async-prompt render`,
  never `start`.
- The worker is also ended when a command starts:
  bash by a command substitution in `PS0`,
  beside the mark `before-enter` keeps there;
  zsh at `preexec`;
  fish at `fish_preexec`;
  PowerShell in a key handler for Enter that then does what Enter did before.
  The same place notes the time the command starts,
  for the duration.
  When `before-enter` drops a line or hands it back,
  no command starts,
  and the worker goes on painting the same prompt,
  which is right.
- The worker and every process it starts are one group:
  a process group on Linux,
  and a job object that ends its processes when closed on Windows,
  which ended a worker's children and grandchildren in its prototype.
  Ending the worker ends the group,
  Git's children and a tool's children included.
- The shell does not name the worker by a process number it stored.
  The worker holds a pipe whose other end the shell holds open for that prompt;
  the shell ends the worker by closing its end,
  and the worker ends its group and itself when it sees the pipe closed.
  A shell that exits closes the pipe too,
  so no worker outlives its shell.
  No process number is reused into a wrong signal.
- The worker and its children read from `/dev/null`,
  never from the terminal,
  and their error output goes to the worker,
  never to the screen.
  The worker is started outside the shell's own jobs,
  so it does not change `$!`,
  the count of background jobs,
  or whether job control is on.
- The worker ends by itself when every segment has its result.
  A segment that has not answered by a limit is given up and shows nothing;
  that limit is a shipped number,
  which needs a measurement or the owner's decision beside it,
  and none is chosen.

### How results reach the shell

Proposal.

The worker writes each result to a folder of its own for that prompt,
under `$XDG_RUNTIME_DIR`,
readable by the owner alone,
and removed when the worker ends.
A result is the text after its rewrites,
so a raw account never reaches the folder.
Then each shell learns of it by its own route,
which section `Each shell` gives:
zsh reads a pipe with `zle -F`,
fish is sent a signal while its pipe is open,
PowerShell on Windows reads the worker's standard output through an event,
and in bash and PowerShell on Linux the worker paints the reserved rows itself.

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
  from the time the shell's own hook noted when the command started:
  proposal,
  in section `When a prompt starts and ends`.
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
  It can start Git's own children,
  one for each submodule,
  and a file system monitor's hook where a repository configures one
  ([the record of running `git`](../audit/evidence-on-running-git-for-reading-git-status-in-a-prompt-2026-12-20.md));
  they end with the worker,
  as section `When a prompt starts and ends` gives.
  A child that is ended before it finishes has no result:
  the worker goes by its exit status,
  never by output that stops early.
- `gcloud`,
  the account and region,
  from Google Cloud's configuration files.
  Proposal,
  not chosen:
  read them in the order `gcloud` itself reads them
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
  Proposal for each case the record lists where a reading could differ:
  follow `gcloud`,
  so an empty variable counts as unset,
  an empty `CLOUDSDK_CORE_ACCOUNT` hides the account,
  a configuration name `gcloud` would refuse or `NONE` shows nothing,
  and `%SystemDrive%\gcloud` is the folder on Windows when `APPDATA` is unset,
  which rests on source alone.
  The segment shows when an account or a region is known,
  and shows only the one that is.
- Tool versions.
  Each built-in ships as an entry of the declared kind:
  what switches it on,
  the command,
  and a pattern for its output.
  As the owner chose,
  "Yes":
  what switches an entry on can be file names,
  file name extensions,
  folder names,
  environment variables,
  and names whose presence turns it off,
  because Starship's `nodejs`,
  `kotlin`,
  `rust`,
  `c` and `typst` switch on by extension,
  `gradle` by folder,
  and `python` by `VIRTUAL_ENV`,
  and the owner chose that what Starship detects keeps showing.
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
  An entry alone shows `nodejs`'s version but not the colour Starship gives a version its `engines.node` does not allow.
  `terraform` runs no command by default,
  as Starship runs none for its default text.
  A tool's command runs with the precautions Starship takes,
  such as `RUSTUP_AUTO_INSTALL=0`,
  so a prompt never installs a toolchain.
- Any segment the configuration declares.

### Text that reaches the shell and the terminal

Proposal.

The folder's name,
the branch,
a package's version and a tool's output are text nobody vetted:
a branch can be named `$(...)`,
and a manifest can hold an escape sequence.

- Before any layout,
  every character a terminal would obey or hide is replaced by a visible name,
  as `before-enter`'s `visible` does
  ([the precedent record](bash-prompt-to-replace-starship-evidence/before-enter-as-the-precedent-for-a-program-on-the-shells-hot-path-2026-12-20.md),
  section `How the width of text is counted`).
- Text that goes into a prompt the shell expands is encoded for that shell at the point it is written:
  in bash,
  the text reaches `PS1` through a shell variable that `PS1` names,
  as Git's own `git-prompt.sh` passes a branch name,
  because bash expands the variable and neither decodes nor expands its value;
  escaping is not enough there,
  since in a probe with bash 5.3 on 2026-12-20 `\# async-prompt:
  a shell prompt whose segments arrive on their own

Status:
an unapproved draft,
revised on 2026-12-20 after two reviews.
Written by the Claude Code session that put the questions of 2026-12-20 to the owner.
An independent review by DeepSeek through Pi,
and a gate review by Claude Sonnet,
which is a second pass because a Claude model wrote the draft,
each read the first draft;
this text answers their findings.
The owner accepted it as the plan to build from on 2026-12-20
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section `The async-prompt design is accepted, with three choices of what the person sees`),
with its proposals as written.
Each choice it rests on is the owner's and is quoted in
[owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md);
what this page added starts with "Proposal",
and the owner's acceptance covers those as written.
Nothing is built.
The prototypes the reviews asked for are in.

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
  an operation in progress,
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
- When a command starts,
  or a new prompt appears without one,
  the work the earlier prompt started ends,
  and nothing of it is painted after that.
- The Google Cloud account is never shown unmasked,
  not even when the configuration is wrong.
- Where a shell cannot keep the picture right,
  the picture is wrong;
  section `What stays wrong` lists each case,
  which ones mend at the next prompt and which stay in the scrollback.
  In bash and PowerShell on Linux,
  the start of a typed line can be painted over on the screen,
  while what the shell runs is unchanged.
  The owner chose that the worker ends when a continuation line appears,
  so a command of several lines is not painted over;
  a single long line that wraps still can be.

## The parts

### One program

`async-prompt` is one Rust program,
in the package `package/async-prompt/cli`,
shaped like its sibling `package/before-enter/cli`.

Proposal:
its commands.

- `async-prompt init <shell>` prints the hook for that shell,
  kept as a file in the package and built into the program,
  as `before-enter init` does.
  A person adds one line to the shell's startup file.
- `async-prompt start`,
  which the hook runs once for each new prompt.
  It is given what only the shell knows:
  the window's width,
  the last command's exit status and duration,
  the count of background jobs.
  It reads no Git status and starts no tool:
  it reads files and the state file only.
  It prints the prompt as it can be drawn at once,
  the count of rows to reserve where the shell needs it,
  and how to reach the worker it leaves behind.
  It returns before the worker does any work.
  Its time is to be measured against Starship's whole prompt here,
  0.078 to 0.098 s;
  no budget is chosen.
- `async-prompt render`,
  which zsh,
  fish and PowerShell run when they draw the prompt again.
  It lays out the results the worker has written so far at the width it is given,
  and starts nothing.

### When a prompt starts and ends

Proposal,
not chosen,
and not shown as a whole by any prototype:
each shell prototype ran one part of this cycle,
none ran all of it for many prompts in a row.

- The hook that runs before each new prompt first ends the worker of the prompt before,
  if any,
  then runs `async-prompt start`.
  So an empty Enter,
  Ctrl+C at a prompt,
  or a line `before-enter` dropped,
  which start no command,
  still end the old worker when the new prompt appears.
  Where each shell runs that hook:
  bash at `PROMPT_COMMAND`,
  zsh at `precmd`,
  fish at an `--on-event fish_prompt` handler,
  and PowerShell in the `prompt` function only when a flag the Enter key handler sets says this is a new prompt,
  because fish and PowerShell run their prompt function again on every repaint.
  A repaint runs `async-prompt render`,
  never `start`.
- The worker is also ended when a command starts:
  bash by a command substitution in `PS0`,
  beside the mark `before-enter` keeps there;
  zsh at `preexec`;
  fish at `fish_preexec`;
  PowerShell in a key handler for Enter that then does what Enter did before.
  The same place notes the time the command starts,
  for the duration.
  When `before-enter` drops a line or hands it back,
  no command starts,
  and the worker goes on painting the same prompt,
  which is right.
- The worker and every process it starts are one group:
  a process group on Linux,
  and a job object that ends its processes when closed on Windows,
  which ended a worker's children and grandchildren in its prototype.
  Ending the worker ends the group,
  Git's children and a tool's children included.
- The shell does not name the worker by a process number it stored.
  The worker holds a pipe whose other end the shell holds open for that prompt;
  the shell ends the worker by closing its end,
  and the worker ends its group and itself when it sees the pipe closed.
  A shell that exits closes the pipe too,
  so no worker outlives its shell.
  No process number is reused into a wrong signal.
- The worker and its children read from `/dev/null`,
  never from the terminal,
  and their error output goes to the worker,
  never to the screen.
  The worker is started outside the shell's own jobs,
  so it does not change `$!`,
  the count of background jobs,
  or whether job control is on.
- The worker ends by itself when every segment has its result.
  A segment that has not answered by a limit is given up and shows nothing;
  that limit is a shipped number,
  which needs a measurement or the owner's decision beside it,
  and none is chosen.

### How results reach the shell

Proposal.

The worker writes each result to a folder of its own for that prompt,
under `$XDG_RUNTIME_DIR`,
readable by the owner alone,
and removed when the worker ends.
A result is the text after its rewrites,
so a raw account never reaches the folder.
Then each shell learns of it by its own route,
which section `Each shell` gives:
zsh reads a pipe with `zle -F`,
fish is sent a signal while its pipe is open,
PowerShell on Windows reads the worker's standard output through an event,
and in bash and PowerShell on Linux the worker paints the reserved rows itself.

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
  from the time the shell's own hook noted when the command started:
  proposal,
  in section `When a prompt starts and ends`.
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
  It can start Git's own children,
  one for each submodule,
  and a file system monitor's hook where a repository configures one
  ([the record of running `git`](../audit/evidence-on-running-git-for-reading-git-status-in-a-prompt-2026-12-20.md));
  they end with the worker,
  as section `When a prompt starts and ends` gives.
  A child that is ended before it finishes has no result:
  the worker goes by its exit status,
  never by output that stops early.
- `gcloud`,
  the account and region,
  from Google Cloud's configuration files.
  Proposal,
  not chosen:
  read them in the order `gcloud` itself reads them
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
  Proposal for each case the record lists where a reading could differ:
  follow `gcloud`,
  so an empty variable counts as unset,
  an empty `CLOUDSDK_CORE_ACCOUNT` hides the account,
  a configuration name `gcloud` would refuse or `NONE` shows nothing,
  and `%SystemDrive%\gcloud` is the folder on Windows when `APPDATA` is unset,
  which rests on source alone.
  The segment shows when an account or a region is known,
  and shows only the one that is.
- Tool versions.
  Each built-in ships as an entry of the declared kind:
  what switches it on,
  the command,
  and a pattern for its output.
  As the owner chose,
  "Yes":
  what switches an entry on can be file names,
  file name extensions,
  folder names,
  environment variables,
  and names whose presence turns it off,
  because Starship's `nodejs`,
  `kotlin`,
  `rust`,
  `c` and `typst` switch on by extension,
  `gradle` by folder,
  and `python` by `VIRTUAL_ENV`,
  and the owner chose that what Starship detects keeps showing.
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
  An entry alone shows `nodejs`'s version but not the colour Starship gives a version its `engines.node` does not allow.
  `terraform` runs no command by default,
  as Starship runs none for its default text.
  A tool's command runs with the precautions Starship takes,
  such as `RUSTUP_AUTO_INSTALL=0`,
  so a prompt never installs a toolchain.
- Any segment the configuration declares.

### Text that reaches the shell and the terminal

Proposal.

The folder's name,
the branch,
a package's version and a tool's output are text nobody vetted:
a branch can be named `$(...)`,
and a manifest can hold an escape sequence.

- Before any layout,
  every character a terminal would obey or hide is replaced by a visible name,
  as `before-enter`'s `visible` does
  ([the precedent record](bash-prompt-to-replace-starship-evidence/before-enter-as-the-precedent-for-a-program-on-the-shells-hot-path-2026-12-20.md),
  section `How the width of text is counted`).
- Text that goes into a prompt the shell expands is encoded for that shell at the point it is written:
 showed as `#` in a root shell,
  and an octal `\044` was decoded and then expanded,
  so `\044(echo HACKED)` ran the command;
  in zsh `PROMPT`,
  `%` is doubled and our text is never subject to `PROMPT_SUBST`;
  fish and PowerShell print the text and never evaluate it.
- The tests carry hostile cases for each shell:
  `$(...)`,
  backticks,
  `%`,
  quotes,
  newlines,
  carriage returns and escape sequences in a branch,
  a folder name and a tool's output.

### Layout

The configuration names each line's segments in a `start` list and an `end` list.
For each line,
the program places the `start` segments from the left in order,
with a gap of one column between them.
A segment that does not fit starts a new row.
The `end` segments go at the right edge of the last row,
in their order,
or,
when they do not fit there,
on a row of their own,
at its right edge.
A segment with no value takes no room.
One segment wider than the window is cut to the window with `…`.
Proposal:
its `cut` setting names the end that is removed,
so `"cut": "start"` keeps the end of a branch name,
where branch names differ.
Width is counted with the `unicode-width` crate.

In bash and PowerShell the reserved rows are fixed when the prompt appears.
Proposal:
the worker never paints more rows than were reserved.
When a layout needs more,
the last reserved row is cut with `…`,
the segments latest in the configuration's order going first,
and the state file records the larger count for the next prompt in that folder.
The prototypes that painted past their reserved rows erased the prompt row or moved it down;
cutting is what keeps it.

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
Proposal:
a segment with more than one value,
as `gcloud` has an account and a region,
names the value a rewrite applies to with `value`.

Proposal:
the account mask is in the shipped default,
so the address is masked before any configuration is written.
A person's own configuration can replace that rewrite but not remove masking without saying so in a setting of its own.
When a rewrite of the account cannot run,
because its pattern is wrong,
its value is unknown,
or the configuration does not parse,
the account shows as `*` repeated to its length,
and a notice names the file and the rule,
never the address,
as the owner chose:
"Stars,
same length".
Here `async-prompt` fails closed,
where `before-enter` fails open:
the address in screenshots is one of the reasons the owner is leaving Starship.
The address is never written to a log,
a notice or the state file.

### What is kept between prompts

Proposal.

One file for each folder,
named from the folder's canonical path,
under `${XDG_STATE_HOME:-~/.local/state}/monochromatic-dev/async-prompt/`,
readable by the owner alone,
written whole by renaming a new file into place,
so two shells in the same folder never leave a torn file;
the later one wins.
It holds:

- for each window width,
  the rows the last prompt there ended up needing,
  which bash and PowerShell reserve;
- the last value of each slow segment as it was shown,
  after its rewrites,
  shown dimmed and marked until the fresh one arrives.

A file that cannot be read is treated as missing.
How old files are removed is not chosen.

### When something fails

Proposal.

- When `async-prompt` is missing or `start` fails,
  the hook leaves a plain prompt:
  the folder and the prompt character,
  drawn by the shell itself,
  and typing works as before.
- When the worker dies,
  slow segments keep their old values,
  dimmed and marked,
  until the next prompt.
- When `git status` exits with a failure,
  the status segment shows nothing for that prompt.
- When the configuration does not parse,
  the shipped default is used and a notice names the file;
  the account stays masked,
  as section `Configuration` gives.

## Each shell

Each route is the one its prototype ran for the parts it ran;
section `When a prompt starts and ends` is what no prototype ran whole.
None was run in OdyTTY or in Windows Terminal.
Proposal for every shell:
a handler the shell already has,
for a resize,
a signal or Enter,
is kept and called,
never replaced.

### zsh

The hook opens a pipe and gives its descriptor to `zle -F`.
When a result arrives the handler runs `async-prompt render`,
sets `PROMPT` from it and calls `zle reset-prompt`,
which draws the whole prompt again and moves the input line when the prompt's height changes.
A `TRAPWINCH` handler,
guarded by `zle` being active,
renders again at the new width.
Evidence:
[the zsh record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-zsh-2026-12-20.md).
A signal trap was the other route there,
and printed an error into a command's output when used without a guard;
this design takes the descriptor.
With the real `before-enter` hook loaded beside a prototype worker,
and the worker ended at `preexec` beside `before-enter`'s hook,
every `before-enter` outcome tested ran the command and wrote the history the case expected,
in either order of loading:
a line no rule touches,
a rewrite,
a warning,
a held line answered with run,
edit and drop,
Ctrl+C at the question,
and a command of several lines.
zsh does not read the worker's descriptor while `before-enter`'s check or question is up,
so the question was never drawn over;
a result arriving then waits,
and is dropped if the command starts first.
After a drop,
an edit or Ctrl+C no command starts,
and the worker went on painting the same prompt.
Without the end at `preexec`,
results queued during the command painted old values on the next prompt;
command output was not overwritten in either arm.
Evidence:
[`before-enter` beside the zsh repaint](bash-prompt-to-replace-starship-evidence/before-enter-beside-the-repaint-in-zsh-2026-12-20.md).

### fish

`fish_prompt` prints what `async-prompt render` gives.
The worker sends the shell `SIGUSR1` when a result arrives,
only while the shell's end of its pipe is open,
and the handler asks for `commandline --function repaint`.
fish runs `fish_prompt` again by itself when the window changes size,
and moves the input line when the prompt grows.
A repaint is never asked for in a key binding at Enter:
that is the recorded fault that merges lines typed ahead,
and the prototype's signal handler did not merge them.
A handler for a job's exit also repainted in the prototype,
one job for each segment;
with one worker for all segments it would fire once,
so this design takes the signal.
Evidence:
[the fish record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-fish-2026-12-20.md).

With the real `before-enter` hook loaded beside a prototype worker,
and the worker ended at `fish_preexec` beside `before-enter`'s own handler there,
every `before-enter` outcome tested ran the command and wrote the history the case expected,
in either order of loading:
a line no rule touches,
a rewrite,
a warning,
a held line answered with run,
edit and drop,
Ctrl+C at the question,
and a command of several lines;
lines typed ahead each ran on their own.
fish holds a signal's handler while `before-enter`'s check or question runs,
so a result arriving then is painted when it returns,
and the question was never drawn over.
After a drop,
an edit or Ctrl+C no command starts,
and the worker went on painting the same prompt.
Without the end at `fish_preexec`,
old jobs outlived their prompt and repeated an old segment row on every later prompt;
command output was not overwritten in either arm,
because fish holds repaints while a command runs.
It ran fish 4.9.3 with `before-enter` 0.1.0-alpha.10.
Evidence:
[`before-enter` beside the fish repaint](bash-prompt-to-replace-starship-evidence/before-enter-beside-the-repaint-in-fish-2026-12-20.md).

### PowerShell on Windows

The `prompt` function returns what `async-prompt render` gives,
with its extra rows declared through `Set-PSReadLineOption -ExtraPromptLineCount`.
The shell starts the worker as a .NET `Process` object,
reads its standard output with `BeginOutputReadLine()`,
and registers its `OutputDataReceived` event with `Register-ObjectEvent`;
the event action calls `[Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()`.
With a worker outside the shell that painted three results with no key pressed,
and results arriving while typing kept the typed text.
A `FileSystemWatcher` on a results folder also delivered every result with no key,
later and with duplicate events,
so this design takes standard output.
The worker and its children are in a job object that ends its processes when closed.
A key handler for Enter asks PSReadLine whether the input is complete;
when it is,
it closes the job object,
notes the time the command starts,
and accepts the line.
With seven processes of the worker's running at Enter,
none was left,
and a command printing for a second kept every output row.
When the input is not complete,
as at the first Enter of a command of several lines,
the worker goes on painting until the command is accepted.
Ctrl+C at the prompt runs no Enter handler,
and the worker went on painting the new prompt.
Evidence:
[the PowerShell on Windows record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md).
The prototype started one worker for the whole session,
not one for each prompt.
`before-enter` has no PowerShell hook.

### PowerShell on Linux

The `prompt` function returns what `async-prompt render` gives,
with its extra rows declared through `Set-PSReadLineOption -ExtraPromptLineCount`,
so a redraw PSReadLine makes by itself,
as at clear screen,
shows the results so far.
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
A key handler for Enter ended the writer and its whole process group before `AcceptLine()`,
in about 31 ms,
and no process of the writer's was left;
a command that printed for a second kept every output row,
where without the handler a result had overwritten one.
At the first Enter of a command of several lines the handler ends the writer too,
so results due while the rest is typed are not painted.
Ctrl+C at the prompt runs no Enter handler,
and the writer went on painting the new prompt drawn under the old one.
At clear screen the `prompt` function read the results so far and showed them.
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
Proposal:
`PS1` holds the rows as they can be drawn at once,
encoded as section `Text that reaches the shell and the terminal` gives,
not blank rows,
so a redraw readline makes by itself shows the values known at once.
Evidence:
[the bash record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md).

The worker is ended when a command starts by a command substitution the hook appends to `PS0`,
beside the mark `before-enter` keeps there,
and at the next prompt by `PROMPT_COMMAND` when no command started.
With the real `before-enter` hook loaded beside a prototype writer,
and the writer ended through `PS0`,
every `before-enter` outcome tested ran the command and wrote the history the case expected:
a line no rule touches,
a rewrite,
a warning,
a held line answered with run,
edit and drop,
and Ctrl+C at the question.
No arm ran without the writer.
The question `before-enter` draws under the cursor survived results painted over it.
`before-enter`'s own prompt flag read the same,
`$?` was unchanged,
and the two hooks gave identical screens in either order of loading.
The `PS0` addition cost about 0.34 to 0.60 ms for each command,
across six rounds in one container with one CPU,
with no spread measured on unchanged input.
Without it,
a late result overwrote a row of the command's output for good.
Evidence:
[`before-enter` beside the writer](bash-prompt-to-replace-starship-evidence/before-enter-beside-the-repaint-in-bash-2026-12-20.md).
Not tested there:
vi mode,
`BEFORE_ENTER=off`,
a question taller than the window,
and Enter pressed before the writer had started.
The worker is also ended when `PS2` is shown,
as the owner chose,
"Stop on continuation":
results not yet arrived are not shown for that prompt,
and a command of several lines is never painted over.
This is not yet tested in bash.

## What stays wrong

From the prototypes,
with a worker that ends when a command starts:

- In every shell,
  one segment wider than the window is cut.
- In zsh,
  the first line is not drawn again while a command of several lines is being typed,
  nor while `before-enter`'s check or question is up;
  a result that arrives then is shown when it returns,
  or not at all if the command starts first.
- In fish,
  a result that arrives while `before-enter`'s check or question is up is shown when it returns.
- In fish,
  after a change of window size,
  a line wider than the window is cut from the left until the next prompt.
- In bash,
  after clear screen and after a completion listing,
  the rows painted late are missing or off the prompt until another result arrives;
  once the worker has every result,
  they stay so until the next prompt.
- In bash,
  with a wrapped typed line,
  the writer paints over the start of the typed text on the screen,
  while what the shell runs is unchanged.
  A command of several lines is not painted over:
  the worker ends when `PS2` is shown.
- In bash,
  after a change of window size,
  and with the prompt on the bottom row,
  a late result can be laid out for the old width or scroll the screen;
  the worker does not follow the window's size between results.
- In PowerShell on Linux,
  with a wrapped typed line or a command of several lines the writer paints over the prompt row,
  and after a change of window size and at the bottom row the picture is wrong and stays so.
- In bash and PowerShell,
  the first prompt in a folder not seen before can have a row too few,
  and the last reserved row is cut until the next prompt.
- In PowerShell,
  a repaint after a change of window size is wrong.

## How it is tested

As `before-enter` is:
real shell sessions driven through a pseudo-terminal with `portable-pty`,
disposable home folders,
and layout tests that need no terminal.
The pseudo-terminal of `before-enter`'s tests keeps no screen,
and every prototype judged its result from a screen:
`tmux` on Linux and a terminal emulator library fed from a pseudo console on Windows.
Proposal:
the tests feed the session's output to a terminal emulator library to read the screen;
which library is a dependency to vet.
They assert:
no row painted after a command starts or a new prompt appears;
no process of the worker's left after Enter,
an empty Enter,
Ctrl+C,
a hung segment or the shell's exit;
the hostile text of section `Text that reaches the shell and the terminal`;
the account masked when its rewrite fails;
`before-enter` outcomes beside the worker in each shell it hooks.
PowerShell on Windows is tested in a Windows guest under `mvm`,
as its prototype was.
Before it is trusted on the owner's machine it is run by hand in OdyTTY.

## How it is built

Each piece is one task for one agent,
in its own worktree,
and merges when its own tests and the package's lint pass.

1.  The package:
    `package/async-prompt/cli`,
    shaped like `package/before-enter/cli`,
    with its manifest,
    Pants targets,
    README,
    licences and folder layout,
    and `async-prompt --version`.
    Every other piece builds on it.
2.  Once the package is in,
    these have no order among them:
    -   the layout,
        with tests over many window sizes;
    -   the text a shell or terminal receives:
        visible names for control characters,
        and the encoding for each shell,
        with hostile cases;
    -   the configuration:
        its schema,
        the shipped default with the account mask,
        `rewrite` with `value`,
        the failed mask as stars,
        and what switches a tool-version entry on;
    -   the segments known at once:
        the folder,
        finding Git's folder,
        `HEAD`,
        an operation in progress,
        and a repository that keeps its references in reftable;
    -   the Google Cloud account and region,
        with folders of test files for each case the record lists;
    -   the state files.
3.  The worker:
    its process group,
    ending when its pipe closes,
    the `git status` call and its parser,
    tool versions from entries and from code,
    the results folder,
    and painting the reserved rows for bash and PowerShell on Linux.
4.  The hook for each shell:
    bash,
    zsh,
    fish,
    and PowerShell on Linux and on Windows.
5.  Tests that read the screen in each shell,
    and in a Windows guest for PowerShell on Windows.
6.  Installing it as `before-enter` is installed,
    and a check by hand in OdyTTY.
    Changing the owner's own shell startup files is the owner's step,
    or done when the owner asks.

Dependencies still to choose:
the terminal emulator library the tests of piece 5 read the screen with,
and,
for piece 3 on Windows,
whether the job object is made by the PowerShell hook,
as the prototype made it,
or by the program through a Windows library.
Linux process groups use `rustix`,
already in this repository's Rust catalog.

## Not decided

- Colours,
  symbols,
  the text between a segment's values,
  the gap between segments,
  and the mark of an old value.
- The limit after which the worker gives up on a segment,
  and the time `async-prompt start` may take.
- On Windows:
  where the configuration and the state file live,
  and how the program reaches `PATH`.
- The terminal emulator library the tests use,
  and who makes the job object on Windows.
