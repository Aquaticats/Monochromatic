# Every tool of ours works in fish, bash, zsh and pwsh, and puts its hook there itself

Decided by the owner on 2026-12-27.
Claude had written about the hook of `chromapm`:
"and then I'll give you the line for your `config.fish`".
The owner answered,
in this order:

- "no,
  it should support installing (term used broadly) itself,
  and you should also install it automatically."
- "And across every shell."
- "Across every shell for every tool like this."
- "And make secret also support pwsh."
- "All our tools should support fish,
  bash,
  zsh,
  pwsh.
  If some can't,
  make them."
- "By pwsh I mean only powershell 7+" and "By others I mean only current stable+"
- "Sorry,
  "current stable" tracks the latest day as "current"."

## What follows from it

- A tool of ours that has a hook for a shell writes itself into the start files of the shells.
  Nobody is handed a line to paste.
- Whoever puts such a tool on a computer of the owner's,
  an agent included,
  has it do that in every shell there,
  without asking again.
- The four shells are fish,
  bash,
  zsh and PowerShell from version 7.
  The first three count in their current stable version and newer ones.
  Current means the newest stable release on the day somebody looks,
  so the version moves on by itself,
  no number of one is written down as the lowest,
  and nothing is written around an older one.
  The bash 3.2 that macOS brings and Windows PowerShell 5.1 are not among them.
- A tool that lacks one of the four gets it.

## The prompt in fish and zsh

`async-prompt` takes the place of a prompt that somebody has set up,
so the owner was asked on 2026-12-28 whether it goes into fish,
where Pure was,
and into zsh,
where Powerlevel10k was.
Claude recommended to look at it in one window first.
The owner chose "Put it into both now",
and a few minutes later wrote "Remove powerlevel10k".
In zsh that also ended an error message:
with its instant prompt,
Powerlevel10k complains at every start when another prompt is drawn.
The package `cachyos-zsh-config` cannot be installed without it and went with it;
what else that package had set up stands in `~/.config/zsh` since then.

## What was decided before and fits

- For `secret` the owner had asked for a list in which a person ticks the shells
  ([first version](secret-store-first-version.md),
  section "Using it").
- For `wfwc` the owner had said that "`setup` shouldn't be a dedicated command.
  It should offer setup on first run."
  ([record](windows-firewall-wfwc-what-the-owner-decided.md),
  section "Setting up,
  checking and removing").
- For `async-prompt` the owner had named the same four shells
  and chose "PowerShell 7 only".

How it is built is in [one way for every tool](../planning/one-way-for-every-tool-to-put-its-hook-into-the-shells.md).
