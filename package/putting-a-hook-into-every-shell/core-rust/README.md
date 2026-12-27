# monochromatic-putting-a-hook-into-every-shell

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

## Status

Unapproved and non-final.
Written by the Writer pool model (id `writer`,
provider `rate-limit-fallback`) on 2026-12-27 from the start-file code of `secret`.
Checked by the package's `lint`,
`lint.clippy` and `test` tasks through Pants,
whose tests write start files in a home folder of their own and start real fish,
bash,
zsh and pwsh.
Open:
`secret` has no PowerShell hook yet,
the other four tools do not call this package yet,
and the Windows branch of PowerShell's profile path is written but was not run on Windows.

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
  such as `secret init` or `chromapm hook`,
- which shells it has a hook for,
- whether the hook also counts in a shell in which nobody types,
  such as the one an agent starts.
  Folders on `PATH` and variables of a project do,
  and a prompt does not.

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

In `chromapm` and `folder-variables` the word was `hook`,
and nobody uses it yet.

## What is written

One comment that says what the line does and which command changes it,
and one line.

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
  So a new line goes in front of its line.
- A file is written in one step,
  a link is followed to the real file,
  and its rights stay.
  Nothing else in it changes.
- A shell whose file cannot be written is named,
  and the others go on.
- A line that somebody put into a block of their own is not taken out,
  because bash and zsh refuse a file with an empty block.
  The person is told to do it by hand.

`secret` offers fish,
bash and zsh here until it has a PowerShell hook.
A tool says which shells it has a hook for,
so `pwsh` stands in the package's own tests with the other three.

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
    &[Shell::Fish, Shell::Bash, Shell::Zsh],
);
let home = Path::new("/home/you");
let variable = |name: &str| std::env::var_os(name);
every_shell(&tool, home, &variable)?;
no_shell(&tool, home, &variable)?;
```

`home` is the folder of the person and `variable` answers one variable of this program,
as `std::env::var_os` does.
The caller decides whose files those are;
`secret` passes the folder of whoever asked for its installation,
as it did before this package existed.
