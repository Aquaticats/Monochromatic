# async-prompt

Draws a shell prompt in bash,
zsh and fish on Linux,
and in PowerShell on Linux and Windows,
in place of Starship.
The prompt appears at once with every segment whose value is known at once.
A slow segment runs in one worker,
and its fresh result replaces only its own segment when it arrives.
PowerShell on Windows starts its worker as one .NET process whose standard input keeps it and its job object alive.

The design is
[async-prompt: a shell prompt whose segments arrive on their own](../../../doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
accepted by the owner on 2026-12-20
([owner answers](../../../doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md)).

## What it looks like

With the shipped default in a clean folder,
one real run of `async-prompt render --shell fish --window-width 80 --exit-status 0` printed this,
with the colour escape sequences and trailing spaces removed:

```text
# output of the render command
~/example-project                                                       02:52:57
fi ❯
```

The first row holds the segments whose values are known at once,
with `clock` at its right edge.
The second row holds `shell` and `character`.

- A slow segment shows its last value from the same folder,
  dimmed,
  until its fresh result arrives.
  In a folder seen for the first time it shows nothing until then.
- Each fresh result replaces its own segment when it arrives,
  whatever the other segments are doing.
- When a line is too narrow,
  whole segments flow onto more rows,
  a segment wider than the window wraps across rows at its edge,
  and the `end` group sits at the right edge of the last row or on a row of its own.
- When a command starts,
  or a new prompt appears without one,
  the work the earlier prompt started ends,
  and nothing of it is painted afterwards.

Each recording is shown in zsh,
and the section below it shows the same in Bash,
fish and PowerShell.
Every shell loads its own hook from its start file,
the way [Install](#install) says.
They run in a container,
which the prompt marks with `⬢ [podman]`;
outside of one there is no such mark.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

The prompt appears at once with the folder and clock,
and a slow `checks` segment fills in later from its configuration:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/slow-segment-arrives-later-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/slow-segment-arrives-later-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/slow-segment-arrives-later-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/slow-segment-arrives-later-in-zsh-still-light.svg">
<img src="asset/readme/slow-segment-arrives-later-in-zsh-animated-light.svg" width="824" alt="Terminal recording: async-prompt draws the prompt and clock at once, then the slow checks segment shows deploy: ready and later replaces its dimmed old value with deploy: live after the state file changes.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/slow-segment-arrives-later-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/slow-segment-arrives-later-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/slow-segment-arrives-later-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/slow-segment-arrives-later-in-bash-still-light.svg">
<img src="asset/readme/slow-segment-arrives-later-in-bash-animated-light.svg" width="824" alt="Terminal recording in bash: async-prompt draws the prompt and clock at once, then the slow checks segment shows deploy: ready and later replaces its dimmed old value with deploy: live after the state file changes.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/slow-segment-arrives-later-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/slow-segment-arrives-later-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/slow-segment-arrives-later-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/slow-segment-arrives-later-in-fish-still-light.svg">
<img src="asset/readme/slow-segment-arrives-later-in-fish-animated-light.svg" width="824" alt="Terminal recording in fish: async-prompt draws the prompt and clock at once, then the slow checks segment shows deploy: ready and later replaces its dimmed old value with deploy: live after the state file changes.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/slow-segment-arrives-later-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/slow-segment-arrives-later-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/slow-segment-arrives-later-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/slow-segment-arrives-later-in-pwsh-still-light.svg">
<img src="asset/readme/slow-segment-arrives-later-in-pwsh-animated-light.svg" width="824" alt="Terminal recording in PowerShell: async-prompt draws the prompt and clock at once, then the slow checks segment shows deploy: ready and later replaces its dimmed old value with deploy: live after the state file changes.">
</picture>
</a>

</details>

Moving into a Git repository under `~/Projects` with a merge in progress shows its folder,
branch `main`,
the unfinished merge and real Git's `[=?]` status marks for the conflicted and untracked files:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/git-repository-with-merge-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/git-repository-with-merge-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/git-repository-with-merge-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/git-repository-with-merge-in-zsh-still-light.svg">
<img src="asset/readme/git-repository-with-merge-in-zsh-animated-light.svg" width="824" alt="Terminal recording: moving into a Git repository under ~/Projects with a merge in progress shows its folder, branch main, MERGING and the late [=?] status marks for the conflicted and untracked files.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/git-repository-with-merge-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/git-repository-with-merge-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/git-repository-with-merge-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/git-repository-with-merge-in-bash-still-light.svg">
<img src="asset/readme/git-repository-with-merge-in-bash-animated-light.svg" width="824" alt="Terminal recording in bash: moving into a Git repository under ~/Projects with a merge in progress shows its folder, branch main, MERGING and the late [=?] status marks for the conflicted and untracked files.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/git-repository-with-merge-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/git-repository-with-merge-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/git-repository-with-merge-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/git-repository-with-merge-in-fish-still-light.svg">
<img src="asset/readme/git-repository-with-merge-in-fish-animated-light.svg" width="824" alt="Terminal recording in fish: moving into a Git repository under ~/Projects with a merge in progress shows its folder, branch main, MERGING and the late [=?] status marks for the conflicted and untracked files.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/git-repository-with-merge-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/git-repository-with-merge-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/git-repository-with-merge-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/git-repository-with-merge-in-pwsh-still-light.svg">
<img src="asset/readme/git-repository-with-merge-in-pwsh-animated-light.svg" width="824" alt="Terminal recording in PowerShell: moving into a Git repository under ~/Projects with a merge in progress shows its folder, branch main, MERGING and the late [=?] status marks for the conflicted and untracked files.">
</picture>
</a>

</details>

A failed command shows the red prompt character;
the Up and Backspace keys recall the command and correct it to a successful one:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/failed-command-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/failed-command-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/failed-command-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/failed-command-in-zsh-still-light.svg">
<img src="asset/readme/failed-command-in-zsh-animated-light.svg" width="824" alt="Terminal recording: a missing file makes async-prompt show a red prompt character, then the Up and Backspace keys recall and correct the command to a successful one.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/failed-command-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/failed-command-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/failed-command-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/failed-command-in-bash-still-light.svg">
<img src="asset/readme/failed-command-in-bash-animated-light.svg" width="824" alt="Terminal recording in bash: a missing file makes async-prompt show a red prompt character, then the Up and Backspace keys recall and correct the command to a successful one.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/failed-command-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/failed-command-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/failed-command-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/failed-command-in-fish-still-light.svg">
<img src="asset/readme/failed-command-in-fish-animated-light.svg" width="824" alt="Terminal recording in fish: a missing file makes async-prompt show a red prompt character, then the Up and Backspace keys recall and correct the command to a successful one.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/async-prompt/cli/asset/readme/failed-command-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/failed-command-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/failed-command-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/failed-command-in-pwsh-still-light.svg">
<img src="asset/readme/failed-command-in-pwsh-animated-light.svg" width="824" alt="Terminal recording in PowerShell: a missing file makes async-prompt show a red prompt character, then the Up and Backspace keys recall and correct the command to a successful one.">
</picture>
</a>

</details>

Some things a shell or its line editor does not allow are listed under
[Limitations that will not be fixed](#limitations-that-will-not-be-fixed).
You meet them most often in bash and in PowerShell on Linux,
after a long line that wraps,
after clear screen or after a completion listing.

## Install

Take the archive for your computer from the
[GitHub releases](https://github.com/Aquaticats/Monochromatic/releases?q=monochromatic-async-prompt),
unpack it
and put the program into a folder on your `PATH`:

- Linux on x86-64 or ARM64:
  the `.tar.gz` whose name holds `linux`,
  with the program `async-prompt`.
  Those with `musl` in the name run on any distribution.
- Windows on x86-64 or ARM64:
  the `.zip` whose name holds `windows`,
  with the program `async-prompt.exe`.
  It needs no Microsoft Visual C++ Redistributable.
  The hook needs PowerShell 7 or newer:
  in Windows PowerShell 5.1,
  which Windows ships,
  it leaves your prompt as it was and says so.

Nothing updates it for you:
replace the program with the one from a newer release.
It is not on crates.io yet.

Then run:

```text
# a terminal
async-prompt init
```

Tick the shells that should have it.
`async-prompt init --every-shell` does it for all of them without a question,
and `async-prompt init --no-shell` takes every line out again.
`async-prompt init bash` prints the hook for one shell,
such as the code that the line in a start file runs.
That line goes into `~/.bashrc`,
`~/.zshrc`,
`~/.config/fish/config.fish`
or the file that PowerShell calls `$PROFILE`,
each where your variables put it.
The line does nothing when `async-prompt` is not on your `PATH`,
and the bash,
zsh and fish hooks do nothing in a non-interactive shell.
Loading a hook more than once adds no duplicate hook.
The zsh and PowerShell hooks keep a handler the shell already has,
such as a `TRAPWINCH` or an Enter binding,
and call it.

`async-prompt init powershell` prints the same hook as `init pwsh`,
on Windows too.

## Configuration

Configuration files are `.jsonc` files directly in `${XDG_CONFIG_HOME:-~/.config}/monochromatic-dev/async-prompt/` on Linux,
and in `%APPDATA%\monochromatic-dev\async-prompt` on Windows.
On Windows an absolute `XDG_CONFIG_HOME` wins over `%APPDATA%`,
as on Linux.
Hidden files and folders are skipped,
and files apply in byte order of their names.
Each file is merged onto the shipped default,
so a file names only what it changes.
A missing folder means the shipped default.
A file that cannot be read or does not parse is skipped with a notice naming the file,
and every other file still counts.
`lines` replaces the whole line list when a file names it;
each field of a segment replaces that field alone.

The shipped default places these segments on its first line:
`username`,
`hostname`,
`folder`,
`git-branch`,
`git-status`,
`git-operation`,
`bun`,
`nodejs`,
`rust`,
`zig`,
`python`,
`kotlin`,
`c`,
`java`,
`gradle`,
`deno`,
`terraform`,
`typst`,
`package`,
`gcloud` and `duration` in its `start` list,
and `clock` in its `end` list.
Its second line has `jobs`,
`container`,
`netns`,
`shell` and `character` in its `start` list.
`username`,
`hostname`,
`jobs`,
`container` and `netns` draw nothing when their condition does not hold.

### Keys

- `lines`:
  an array of `{ "start": [...], "end": [...] }`.
  For each line,
  `start` segments go from the left in order with a one-column gap,
  and a segment that does not fit starts a new row.
  A segment wider than the window wraps across rows at its edge without splitting a character.
  `end` segments sit at the right edge of the last row,
  or on a row of their own at its right edge when they do not fit.
- `segments.<name>`:
  `rewrite`,
  `when-folder-has`,
  `when-folder-has-extension`,
  `when-folder-has-folder`,
  `when-env`,
  `run`,
  `output-pattern` and,
  for `gcloud` only,
  `unmask-account`.
- `rewrite`:
  `replace` is a pattern and `with` is the text put in every match.
  As in `before-enter`,
  `${name}` inserts a named capture,
  `${match[0]}` inserts the whole match,
  `${match[1]}` inserts the first capture and `$$` writes a dollar sign.
  Use `${name.length}` or `${match[1].length}` for JavaScript string length in UTF-16 code units.
  An optional capture that did not participate gives empty text and length `0`.
  When upgrading,
  change `$name` to `${name}`,
  `$1` or `${1}` to `${match[1]}` and `${len:name}` to `${name.length}`.
  The old length counted Unicode scalar values.
  The template supports these lookups without running JavaScript.
  We found no use for arrays,
  spread syntax or `Intl.Segmenter` in rewrites,
  so the [shared parser](../../rewrite-template/core-rust/README.md) leaves them out.
  A template naming a group the pattern does not hold is refused when the configuration is read,
  with a notice.
  `value` names which value of a multi-value segment the rewrite applies to,
  so a `gcloud` rewrite names `account` or `region`;
  any other segment's rewrite names no value.
  Patterns are those of the Rust `regex` library,
  which has no look-around and no backreferences.
  In both `rewrite.replace` and `output-pattern`,
  every capture name must also be a valid variable name in a JavaScript module.
  Rename groups such as `word.length`,
  `match[1]` and reserved words such as `class`,
  even if the template never mentions them.
- `cut`:
  removed,
  because segments wrap instead of being cut.
  A configuration that still names it gets a notice and is otherwise read.
- `when-folder-has`,
  `when-folder-has-extension`,
  `when-folder-has-folder` and `when-env`:
  lists that switch an entry on when present.
  An entry starting with `!` switches it off when present.
- `run`:
  the program and its arguments for a declared segment.
- `output-pattern`:
  a pattern whose first capture group,
  or whole match when it has none,
  is kept from the command's output as the version text.

The state file for a folder lives under `${XDG_STATE_HOME:-~/.local/state}/monochromatic-dev/async-prompt/` on Linux,
and under `%LOCALAPPDATA%\monochromatic-dev\async-prompt` on Windows,
readable by its owner alone.
On Windows an absolute `XDG_STATE_HOME` wins over `%LOCALAPPDATA%`,
as on Linux.
It holds the rows each window width needed and the last shown value of each slow segment,
after that value's rewrites.
The next prompt in that folder at the same width reserves the remembered row count in bash and PowerShell,
with blank rows above the content when it draws fewer rows.
In bash and PowerShell on Linux a late result that needs more rows than were reserved inserts them above the prompt row.
The state records the rows the last prompt ended up needing,
smaller or larger,
so a later shorter prompt follows without keeping blank rows.
A file that cannot be read is treated as missing.
A prompt's fresh results live in a private folder under `$XDG_RUNTIME_DIR`
until its worker ends.
In zsh,
fish and PowerShell the worker stays,
asleep and with about 3 MB of memory of its own,
until the prompt ends,
because those shells can draw the same prompt again,
such as after a change of window size,
and need the results then.
In bash,
which prints a prompt once,
the worker ends as soon as every segment has its result.

### The account mask and how to change it

The shipped default masks the `gcloud` account with this rewrite:

```jsonc
// shipped default, segments.gcloud
{
  "rewrite": {
    "value": "account",
    "replace": "^(?<first>.)(?<middle>.+)(?<last>.)$",
    "with": "${first}*(x${middle.length})${last}",
  },
}
```

For an account of three or more characters it keeps the first and last character
and writes a star followed by the UTF-16 length of the hidden middle in parentheses after `x`.
For example,
`aéb` shows as `a*(x1)b` and `a🐈b` shows as `a*(x2)b`.
An account of fewer than three characters does not match this pattern:
a one-character account becomes one star,
and a two-character account keeps its first character and stars the second.
A rewrite whose pattern matches nothing in the account shows that same earlier mask,
not the address.
A rewrite that leaves every character of the account readable in its order,
unchanged or with text added around or between them,
shows one `*` per character instead.

Replace `segments.gcloud.rewrite` in your own file to change the mask,
keeping `"value": "account"`.
This example turns every character into a star while keeping the length:

```jsonc
// ~/.config/monochromatic-dev/async-prompt/prompt.jsonc
{
  "segments": {
    "gcloud": {
      "rewrite": {
        "value": "account",
        "replace": ".",
        "with": "*",
      },
    },
  },
}
```

To show the account as it is,
add `"unmask-account": true` beside `rewrite` under `segments.gcloud` in a valid file.
When the account rewrite is missing,
names another value,
has a pattern or template that does not compile,
or any configuration file fails to parse,
the account shows as one `*` per character and a notice names the file and rule.
The address is never written to a notice,
a log or the state file,
and the mask runs before the result reaches the results folder.
`"unmask-account"` on any segment other than `gcloud` is a notice and is ignored.

### Google Cloud account and region

The account and region come from Google Cloud's configuration files,
in the order `gcloud` reads them:

- The configuration folder is `CLOUDSDK_CONFIG` when non-empty,
  else `~/.config/gcloud` on Unix,
  else `%APPDATA%\gcloud` on Windows,
  or `%SystemDrive%\gcloud` when `APPDATA` is unset.
- The active configuration name is `CLOUDSDK_ACTIVE_CONFIG_NAME`,
  else the `active_config` file,
  else `default`.
  A name `gcloud` would refuse,
  or `NONE`,
  gives no active configuration.
- The account is `CLOUDSDK_CORE_ACCOUNT`,
  else `[core] account` in the active configuration,
  else the installation's own `properties` file.
- The region is `CLOUDSDK_COMPUTE_REGION`,
  else `[compute] region` in the active configuration,
  else the installation's own `properties` file.

A non-empty `CLOUDSDK_CONFIG` or `CLOUDSDK_ACTIVE_CONFIG_NAME` wins;
an empty one counts as unset.
An empty `CLOUDSDK_CORE_ACCOUNT` or `CLOUDSDK_COMPUTE_REGION` counts as set,
and hides the file's value.
The active configuration overrides the installation's file key by key.
A flag given to one `gcloud` command is not seen by the prompt.
The segment shows the account and region when both are known,
or only the one that is known.

## Segments and where their values come from

These built-in segments are known when the prompt appears,
so `render` draws them without starting a child process:

- `folder`:
  the working folder,
  with your home folder shown as `~` and the last three path components kept.
  Cyan bold;
  a yellow `🔒` is added when the folder is not writable.
- `git-branch`:
  the branch name from `HEAD`,
  or a detached head's seven-character short object id.
  Its Git folder is found as Git finds it:
  from `GIT_DIR`,
  else by looking for `.git` in the working folder and each folder over it,
  stopping at `GIT_CEILING_DIRECTORIES` and at a file system boundary unless `GIT_DISCOVERY_ACROSS_FILESYSTEM` is set.
  A `.git` file's `gitdir:` line names the Git folder of a linked worktree.
  A repository that keeps its references in reftable holds only `ref: refs/heads/.invalid` in `HEAD`,
  so there the branch appears when `git status` names it,
  a moment after the prompt.
  Anywhere else Git's answer replaces the one from `HEAD` only when the two differ.
  Bold purple ` name` after `on `.
- `git-operation`:
  an unfinished Git operation from marker files in the same Git folder,
  with no second Git process.
  Labels are `REBASING`,
  `AM`,
  `AM/REBASE`,
  `MERGING`,
  `CHERRY-PICKING`,
  `REVERTING` and `BISECTING`,
  with `step/total` when the progress files give both.
  Bold yellow in parentheses.
- `clock`:
  the local time when the prompt appeared,
  as `HH:MM:SS`,
  alone,
  in bold yellow.
- `duration`:
  the time since the command started,
  from the time the shell hook noted.
  It shows only at two seconds or more,
  as the number alone in yellow bold,
  with days,
  hours,
  minutes and seconds.
- `shell`:
  the shell indicator:
  `ba` for bash,
  `z` for zsh,
  `fi` for fish and `pw` for PowerShell,
  white bold.
- `character`:
  `❯`,
  bold green when the last exit status is zero and bold red otherwise.

These built-in segments are known when the prompt appears too,
and each shows only under its own condition:

- `user` or `username`:
  your user name under Starship's condition,
  which shows for root,
  over SSH,
  or when `LOGNAME` differs from `USER`.
  Yellow bold,
  purple bold for root,
  followed by ` in `.
- `host` or `hostname`:
  the host name only over SSH,
  cut at its first `.`.
  Green bold `🌐 host` followed by ` in `.
- `container`:
  a container marker when Starship detects one from `/proc/vz`,
  `/run/host/container-manager`,
  `/dev/incus/sock`,
  `/run/.containerenv`,
  `/run/systemd/container` or `/.dockerenv`.
  Blue bold `⬢ [name]`.
- `netns`:
  a network namespace marker when Starship detects one and no container marker won,
  by matching the current network namespace in `/proc/self/ns/net` against `/var/run/netns` entries.
  Blue bold `🛜 [name]`.
- `jobs`:
  the shell's background job count,
  hidden at zero,
  showing `✦` at one job and the count after that symbol at two or more,
  bold blue.

The worker runs these slow segments in one process group and writes each result when it arrives:

- `git-status`:
  one `git -c core.fsmonitor=false -c safe.bareRepository=explicit --no-optional-locks status --porcelain=v2 --branch --show-stash` child in the working folder.
  The two settings keep a repository's own files from choosing a program for the prompt to run:
  the file monitor is off,
  and a bare repository carried inside a folder is not read.
  A content filter named by the settings of a folder's own `.git` still runs,
  as it does under `git status`.
  It draws Starship 1.28.0's default marks,
  one for each kind of change present,
  in this order:
  `=` conflicted,
  `$` stashed,
  `✘` deleted,
  `»` renamed,
  `!` modified,
  `+` staged and `?` untracked,
  then `⇡` ahead,
  `⇣` behind or `⇕` diverged.
  A type change draws no mark,
  as in Starship,
  and a clean tree level with its upstream draws nothing.
  Yellow bold in `[...]`,
  and red bold when `=` says that files are in conflict.
  Git can start its submodule children and a configured file-system monitor's hook;
  they end with the worker.
  A child that exits nonzero or is ended early writes no fresh result.
- `gcloud`:
  the account and region from the files in the section `The account mask and how to change it`,
  with the account masked before the result is written.
  Bold blue `on ☁️  account(region) `,
  or only the known value.
- `bun`:
  switches on by `bun.lock`,
  `bun.lockb` or `bunfig.toml`;
  runs `bun --version`.
- `nodejs`:
  switches on by `package.json`,
  `.node-version`,
  `.nvmrc`,
  a JavaScript or TypeScript extension,
  or a `node_modules` folder,
  and switches off by the bun and deno names.
  Runs `node --version`.
  The `no-nerd-font` preset changes its symbol to `⬢ `.
- `rust`:
  switches on by `Cargo.toml` or a Rust extension.
  Code selects the toolchain `rustup` would choose and reads its compiler version,
  with `RUSTUP_AUTO_INSTALL=0` so the prompt never installs a toolchain.
- `zig`:
  switches on by `build.zig`;
  runs `zig version`.
- `python`:
  switches on by the Python manifest names,
  a Python or notebook extension,
  or `VIRTUAL_ENV`.
  Code tries `python`,
  `python3` and `python2` for the version,
  and reads the virtual environment's name from `VIRTUAL_ENV` and `pyvenv.cfg`.
- `kotlin`:
  switches on by a Kotlin extension;
  runs `kotlin -version`.
- `c`:
  switches on by a C extension;
  code tries `cc`,
  `gcc` and `clang` and keeps the compiler suffix.
- `java`:
  switches on by the Java manifest names or extensions;
  code runs `$JAVA_HOME/bin/java -version`,
  or `java -version` without `JAVA_HOME`.
- `gradle`:
  switches on by a Gradle extension or a `gradle` folder;
  code reads `gradle/wrapper/gradle-wrapper.properties` and runs no command.
- `deno`:
  switches on by a Deno manifest or entry file;
  runs `deno -V`.
- `terraform`:
  switches on by a Terraform extension or a `.terraform` folder;
  code reads the workspace from `TF_WORKSPACE`,
  `TF_DATA_DIR` or `.terraform/environment`,
  and runs no command for its default text.
- `typst`:
  switches on by `template.typ` or a Typst extension;
  runs `typst --version`.
- `package`:
  its shipped switch list is empty,
  so it stays on wherever a manifest gives a version.
  It reads the manifests Starship reads in Starship's order,
  and runs `nimble dump --json` only for a Nimble manifest.
- A segment name your configuration declares:
  its switch lists decide when it runs,
  `run` starts its command,
  `output-pattern` picks its value from the output,
  and `rewrite` applies before the result is written.
  A custom name shows its result text with no symbol or colour.

## The look and old values

The look is Starship 1.28.0's default style,
symbol and format for each segment,
with the owner's choice of the `no-nerd-font` preset
and the owner's choices for the shell names,
the clock and durations
([owner answers](../../../doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section `What the prompt says for each shell, the clock and durations, and how the masked account reads`).
Among the segments drawn here,
that preset changes only `nodejs`'s symbol to `⬢ `.
The `shell` segment reads `ba` for bash,
`z` for zsh,
`fi` for fish and `pw` for PowerShell.
The `clock` shows the time alone,
with no `at ` before it,
and a duration shows the number alone,
with no `took ` before it.
Each segment keeps its Starship style,
except for two looks that carry a meaning here:
[dim always means a value that is not fresh](../../../doc/decision/async-prompt-dims-only-a-value-that-is-not-fresh.md),
and [red always means that something is wrong](../../../doc/decision/async-prompt-prints-red-only-when-something-is-wrong.md).
Colours and boldness are written as ANSI SGR sequences,
marked as zero-width for bash's readline and zsh's prompt.

A slow segment whose fresh result has not arrived shows its last value from the folder's state file.
It takes the same colour and boldness,
with the terminal's dim attribute (SGR 2) added.
Its width is unchanged,
so nothing moves when the fresh result replaces it.
On a terminal that ignores dim,
an old value looks like a fresh one.
In a folder with no kept value,
the segment shows nothing until its fresh result arrives.
When a fresh result is empty,
such as a clean tree level with its upstream or a tool version with nothing to show,
it replaces the kept value and removes it from the state file,
so the segment and its dimmed mark disappear now and on later prompts.
The same happens to a segment that no longer applies in the folder,
such as the Node version after `package.json` is deleted.
A segment that failed to run writes no fresh result,
so its kept value stays dimmed.

## What happens when something fails

- When `async-prompt` is missing,
  `render` fails,
  or `start` fails,
  the hook leaves a plain prompt that the shell draws itself:
  the folder and the shell's prompt character.
  Typing works as before,
  and the shell's last status is kept.
- The hooks need a usable `XDG_RUNTIME_DIR`.
  When it is unset,
  empty,
  relative or missing,
  `start` makes no results folder and the hook leaves the plain prompt.
- When the worker dies,
  slow segments keep their old values,
  dimmed,
  until the next prompt.
- When Linux does not say what bash is waiting for (`/proc/<pid>/wchan` is empty,
  `0` or an unknown name),
  bash still shows every late result,
  the first one of each prompt half a second later.
- When the worker is killed in bash,
  zsh or PowerShell on Linux,
  the prompt's results folder stays in `$XDG_RUNTIME_DIR` until the person logs out.
  It holds only what the prompt showed.
  fish removes the folder at the next prompt.
- When `git status` exits with a failure or is ended early,
  it writes no fresh result for that prompt.
  The segment shows nothing when the folder has no old value,
  and otherwise its old value dimmed.
- A configuration file that does not parse is skipped with a notice naming the file,
  and the shipped default stands for what it would have set.
  The account stays fail-closed as stars of its length.
  A notice names the file and rule and never the address.
  Notices are printed to standard error when `start` runs,
  not on every repaint.
  The bash,
  zsh,
  fish and PowerShell hooks leave those notices visible.
- A wrong rewrite,
  unknown rewrite value,
  empty switch entry,
  missing `run` program name or wrong pattern becomes a notice and that setting or rewrite does not run.
  The rest of the configuration still draws.
- A configuration folder that cannot be listed makes `start` fail,
  so the hook leaves the plain prompt.
- A state file that cannot be read is treated as missing,
  and a failed state write does not stop the prompt from drawing.

## Limitations that will not be fixed

Each of these comes from what the shell or its line editor allows.
bash keeps its own line editor,
readline,
which offers a program no way to have the prompt drawn again
([why it stays](../../../doc/decision/async-prompt-is-finished-and-bash-keeps-readline.md)).
What a shell runs is never changed by any of them,
and the next prompt is drawn right.

- In zsh,
  the first line is not drawn again while a command of several lines is being typed,
  nor while `before-enter`'s check or question is up;
  a result that arrives then is shown when it returns,
  or not at all if the command starts first.
- In zsh with Powerlevel10k and its instant prompt,
  Powerlevel10k prints an error about `prompt_cr` at every start,
  because `async-prompt` draws the prompt in its place.
  Take the lines of Powerlevel10k out of `~/.zshrc`,
  or put `typeset -g POWERLEVEL9K_INSTANT_PROMPT=off` behind the line that reads `~/.p10k.zsh`.
- In fish,
  a result that arrives while `before-enter`'s check or question is up is shown when it returns.
- In fish,
  a worker that is killed in the moment before fish writes to its pipe leaves fish waiting until Ctrl+C.
- In bash and PowerShell on Linux,
  when a late result inserts rows above the prompt row,
  the shell does not know its prompt moved,
  so until the next prompt its own redraws (a wrapped typed line,
  a completion listing,
  clear screen) can land that many rows off.
- In bash,
  after clear screen and after a completion listing,
  the rows painted late are missing or off the prompt until another result arrives;
  once the worker has every result,
  they stay so until the next prompt.
- In bash,
  with a wrapped typed line,
  the worker paints over the start of the typed text on the screen,
  while what the shell runs is unchanged.
  A command of several lines is not painted over:
  the worker ends when `PS2` is shown.
- In bash and PowerShell on Linux,
  a prompt already on the screen is laid out for a new window width only when the next late result arrives,
  or in PowerShell when it draws the prompt again itself.
  After the window became narrower,
  the first part of the old row can stay above the prompt,
  because the terminal broke that row in two.
- In PowerShell on Linux,
  with a wrapped typed line the worker paints over the prompt row.
- In PowerShell on Windows,
  a late result after a change of window size can be drawn on the wrong row.
  That was seen in a prototype in December 2026 and not looked at again.

## Checks

Run the package's checks from the repository root:

```text
# package/async-prompt/cli/README.md
pants --no-pantsd export-codegen //package/async-prompt/cli:lint
pants --no-pantsd export-codegen //package/async-prompt/cli:lint.clippy
pants --no-pantsd export-codegen //package/async-prompt/cli:test
```

The tests start real bash,
zsh,
fish and PowerShell on pseudo-terminals in disposable folders.
The PowerShell tests need `pwsh` on `PATH` or in this checkout's `.cache/chromapm-bin` folder;
`pants --no-pantsd run //:chromapm.install` installs locked tools there.
Give a run that is held to fewer processors about as many as the computer has:
PowerShell needs most of a processor for its first prompt,
and its tests give up when they get too little.
The README itself is checked with `monochromatic-lint package/async-prompt/cli/README.md`.

## Speed

[`async-prompt-speed.yml`](../../../.github/workflows/async-prompt-speed.yml) times every change on a GitHub runner,
and a release is made only after it passed.
In bash,
zsh,
fish and PowerShell it lets this build and the last release take turns,
and measures from Enter until the next prompt waits for typing,
and until its late parts are all on the screen.
It fails when this build is slower than [the test allows](tests/how_fast_a_prompt_is.rs).
The last release also takes turns against itself:
when its two shells differ by more than the test allows,
the test takes as many rounds again,
and if they still do,
it fails saying that the run says nothing about this build;
then run it again.
The turns and the verdict come from
[the crate that compares programs by turns](../../speed-comparison-in-turns/core-rust/README.md).
In bash it also gives the program every name a kernel has for waiting for a key,
and one it does not know,
which must show as slow.

To compare by hand,
name another build's program:

```text
# package/async-prompt/cli/README.md
ASYNC_PROMPT_SPEED_BASELINE=<path of the other async-prompt> pants --no-pantsd export-codegen //package/async-prompt/cli:test.speed
```

The ratio between the two is what counts:
the milliseconds change with whatever else the machine does.

## Status

Finished in bash,
zsh,
fish and PowerShell,
by [the owner's decision of 2027-01-01](../../../doc/decision/async-prompt-is-finished-and-bash-keeps-readline.md).
Every change is tested on Linux and on Windows x86-64 before it counts as good.
On Windows ARM64 the tests passed once,
on 2026-12-23,
and no check runs them there.
