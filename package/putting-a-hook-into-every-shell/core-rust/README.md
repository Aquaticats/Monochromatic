# monochromatic-putting-a-hook-into-every-shell

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

## Status

Unapproved and non-final.
Written by the Writer pool model (id `writer`,
provider `rate-limit-fallback`) on 2026-12-27 from the start-file code of `secret`.
Extended for Windows by the same model on 2026-12-27.
Checked by the package's `lint`,
`lint.clippy`,
`lint.clippy.windows` and `test` tasks through Pants,
whose tests write start files in a home folder of their own and start real fish,
bash,
zsh and pwsh on Linux.
The Windows code compiles and passes Clippy for `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`,
and no test was run on a real Windows yet:
the Windows-only tests are compiled for that target and were not executed,
and the machine the owner has for Windows could not be asked.
Open:
reading a hidden value stays for Unix alone.

Puts a tool's hook into the start file of every shell it has a hook for.
Fish,
bash,
zsh and PowerShell 7 or newer each get one comment and one line in the file an interactive shell reads at start.

A tool decides these things:

- its name,
  as a person types it,
- the comment above its line,
  which says what the line does and which command changes it,
- how its hook is started,
  written without the shell name,
  such as `secret init` or `chromapm init`,
- which shells it has a hook for,
- whether the hook also counts in a shell in which nobody types,
  such as the one an agent starts.
  Folders on `PATH` and variables of a project do,
  and a prompt does not,
- an optional folder its line puts on `PATH` before it checks the program,
  such as `$HOME/.local/bin` for a tool whose link stands there.

Everything about start files stands here,
not in a tool.

## What a person sees

- `TOOL init` shows the shells of this computer in a list,
  and the person ticks those that should have it.
  Taking a tick away takes the line out.
  Every shell is ticked at first,
  except one that was in this list before and has no line now,
  because somebody turned it down.
- `TOOL init --every-shell` does it for all of them without a question.
  That is for agents,
  scripts and installations.
- `TOOL init --no-shell` takes every line out,
  and so does removing the tool.
- `TOOL init fish`,
  `bash`,
  `zsh` or `pwsh` prints the hook.
  That is what the line in the start file calls.
  Typed by hand,
  it says that `TOOL init` puts it there.
- A person who types a command of the tool while no shell has its hook is offered the list once.
  An agent is not asked,
  and gets one sentence with `--every-shell` in it.

In `folder-variables` the word was `hook`,
and nobody uses it yet.
In `chromapm` a line with the old `hook` command is replaced by the new line.

## What is written

One comment that says what the line does and which command changes it,
and one line.
When a tool names a folder,
its line first puts that folder at the end of `PATH` unless it is already there.

- The line does nothing when the tool is not there any more,
  and nothing in a shell that is not interactive,
  unless the tool says that its hook counts there too.
  PowerShell reads its profile at start,
  so its line has only the check that the tool is there.
- It goes into the file that an interactive shell reads:
  `~/.config/fish/config.fish`,
  `~/.bashrc`,
  `~/.zshrc` and the file that PowerShell calls `$PROFILE`,
  each where the variables of the person put it.
  On Windows that file is the one Windows names as the Documents folder,
  which OneDrive can move away from the home folder,
  and Windows PowerShell programs are looked for as `pwsh.exe` and with the endings of `PATHEXT`.
- A file whose lines end with `\r\n` keeps them,
  and a byte order mark at its start stays at its start;
  what is added uses the line ends the file has,
  and removing gives back the same bytes on every system.
- On Windows a file has no mode and no group.
  A replaced file keeps its access list instead,
  and a link is followed to the real file as on Unix.
- A line for the same tool that a person once wrote by hand counts as there,
  so nothing is loaded twice.
  The forms that count are the ones our READMEs give:
  `eval "$(TOOL init bash)"`,
  `eval "$(TOOL init zsh)"`,
  `TOOL init fish | source` and,
  for PowerShell,
  `Invoke-Expression (TOOL init pwsh | Out-String)`.
- A tool can name a command that started its hook before.
  A line with that command is replaced by the current line when the hook is put there,
  and taken out when it is removed.
  This is how a tool whose old command is gone moves a line that somebody wrote by hand.
- `before-enter` has to come after everything else that changes what Enter does.
  So a new line goes in front of its line,
  and a before-enter line that stands earlier in the file is moved to the end when its line is added.
- A file is written in one step,
  a link is followed to the real file,
  and its rights stay.
  Nothing else in it changes.
- A shell whose file cannot be written is named,
  and the others go on.
- A line that somebody put into a block of their own is not taken out,
  because bash and zsh refuse a file with an empty block.
  The person is told to do it by hand.

Reading a hidden value (`reading_a_hidden_value`) is built on Unix alone,
because only `secret` reads one and it runs on Linux.
The list of shells reads keys through `setting_the_terminal_for_keys`,
which has the Windows branch,
and the hidden value uses the same terminal switch there.

## Use

```rust monochromatic-lint-skip-rustdoc
// any caller
use std::path::Path;
use monochromatic_putting_a_hook_into_every_shell::{
    a_tool_with_a_hook::Tool,
    offering_to_every_shell::{every_shell, no_shell},
    the_shells::Shell,
};

let tool = Tool::new(
    "secret",
    "# Gives every new terminal stand-ins for your secrets. To change that, type: secret init",
    "secret init",
    &Shell::ALL,
);
let home = Path::new("/home/you");
let variable = |name: &str| std::env::var_os(name);
every_shell(&tool, home, &variable)?;
no_shell(&tool, home, &variable)?;
```

`home` is the folder of the person and `variable` answers one variable of this program,
as `std::env::var_os` does.
The start file of PowerShell on Windows is not built from `home`:
Windows itself is asked for the Documents folder.
The caller decides whose files those are;
`secret` passes the folder of whoever asked for its installation,
as it did before this package existed.
