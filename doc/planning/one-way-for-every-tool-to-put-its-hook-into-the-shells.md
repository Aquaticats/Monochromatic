# One way for every tool to put its hook into the shells

## Status

Being built since 2026-12-27.
What it has to do is [the owner's decision](../decision/every-tool-of-ours-works-in-fish-bash-zsh-and-pwsh-and-installs-its-own-hook.md).
The design here is by Claude,
after `secret init`,
and nobody has accepted its details.

## The tools

Five tools have a hook:
`secret`,
`before-enter`,
`async-prompt`,
`chromapm` and `folder-variables`.
On 2026-12-27 only `secret` writes itself into start files,
and only `async-prompt` has a hook for PowerShell.

Our other tools are programs that any shell can start.
Whether one of them nevertheless treats a shell differently,
for example in a line it tells a person to type,
is being looked at tool by tool.

## What a person sees

The words are the same for all five.

- `TOOL init` shows the shells of this computer in a list,
  and the person ticks those that should have it.
  Taking a tick away takes the line out.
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

- The line does nothing when the tool is not there any more.
- It goes into the file that an interactive shell reads:
  `~/.config/fish/config.fish`,
  `~/.bashrc`,
  `~/.zshrc` and the file that PowerShell calls `$PROFILE`,
  each where the variables of the person put it.
- A line for the same tool that a person once wrote by hand counts as there,
  so nothing is loaded twice.
- `before-enter` has to come after everything else that changes what Enter does.
  So a new line goes in front of its line.
- A file is written in one step,
  a link is followed to the real file,
  and its rights stay.
  Nothing else in it changes.
- A shell whose file cannot be written is named,
  and the others go on.

## How it is built

A package of its own does all of this,
`package/putting-a-hook-into-every-shell/core-rust`,
made from what `secret` has.
Each tool says its name,
its comment and how its hook is started,
and nothing else about start files stands in a tool.

PowerShell hooks for the four tools without one are separate work for each.
