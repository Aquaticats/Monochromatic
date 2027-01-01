# before-enter

Checks a command line typed in bash,
zsh,
fish or PowerShell 7 against your own rules when you press Enter.
A rule can warn,
rewrite the line,
set variables for the command,
or ask you before the line runs.

It is a nudge and not a guard:
when the program is missing,
fails,
or finds a mistake in a rule,
the line runs as you typed it.

## What it looks like

With the rule file in the section "Write a rule",
this is what you see after typing `claude --yolo`:

```text
before-enter: you typed: claude --yolo (claude-yolo)
$ claude --dangerously-skip-permissions
```

The name in parentheses is the rule that changed the line.
A rule with a `warn` is named in front of its own text instead.

fish shows the new line first and the message below it.

Each recording is shown in zsh,
and the section below it shows the same in Bash,
fish and PowerShell.
Every shell loads its own hook from its start file,
the way [Install](#install) says.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

A rule that rewrites `sort` to sort numbers numerically runs the rewritten line.
fish shows the rewritten line first and the message below it:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/rewrite-a-typed-line-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/rewrite-a-typed-line-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/rewrite-a-typed-line-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/rewrite-a-typed-line-in-zsh-still-light.svg">
<img src="asset/readme/rewrite-a-typed-line-in-zsh-animated-light.svg" width="824" alt="Terminal recording: before-enter reads a sort rule, rewrites the typed sort numbers.txt line to sort --numeric-sort numbers.txt, and the numbers come out as 2, 10 and 31.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/rewrite-a-typed-line-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/rewrite-a-typed-line-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/rewrite-a-typed-line-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/rewrite-a-typed-line-in-bash-still-light.svg">
<img src="asset/readme/rewrite-a-typed-line-in-bash-animated-light.svg" width="824" alt="Terminal recording in bash: before-enter reads a sort rule, rewrites the typed sort numbers.txt line to sort --numeric-sort numbers.txt, and the numbers come out as 2, 10 and 31.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/rewrite-a-typed-line-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/rewrite-a-typed-line-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/rewrite-a-typed-line-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/rewrite-a-typed-line-in-fish-still-light.svg">
<img src="asset/readme/rewrite-a-typed-line-in-fish-animated-light.svg" width="824" alt="Terminal recording in fish: before-enter reads a sort rule, rewrites the typed sort numbers.txt line to sort --numeric-sort numbers.txt, and the numbers come out as 2, 10 and 31.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/rewrite-a-typed-line-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/rewrite-a-typed-line-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/rewrite-a-typed-line-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/rewrite-a-typed-line-in-pwsh-still-light.svg">
<img src="asset/readme/rewrite-a-typed-line-in-pwsh-animated-light.svg" width="824" alt="Terminal recording in PowerShell: before-enter reads a sort rule, rewrites the typed sort numbers.txt line to sort --numeric-sort numbers.txt, and the numbers come out as 2, 10 and 31.">
</picture>
</a>

</details>

A rule can also ask first.
With `"hold": true` in the same rule you see this:

```text
$ claude --yolo
  before-enter: rule "claude-yolo" held the line
> 1  claude --dangerously-skip-permissions   claude-yolo
  0  claude --yolo   as you typed it
  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

- Enter runs the marked line,
  and a number runs the line beside it.
  0 is always what you typed.
- The arrow keys move the mark.
- Tab puts the marked line back at the prompt.
  After a change it is checked again.
- Esc and Ctrl+C drop the line.

The question disappears afterwards,
and its messages with it.
What you still need then goes into the key `afterwards` of the rule.
Every key counts at once,
so pressing Enter a second time runs the marked line.
What you typed before the question appeared does not count,
and a message tells you when some of it was thrown away.
Long commands are wrapped,
and on a small screen you see the rows in which they differ.

The recording holds a `find ... -delete` line,
moves the mark between the rewritten `-print` line and the typed one with the arrow keys,
and runs the rewritten line so `old.tmp` stays:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/hold-a-line-and-choose-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/hold-a-line-and-choose-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/hold-a-line-and-choose-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/hold-a-line-and-choose-in-zsh-still-light.svg">
<img src="asset/readme/hold-a-line-and-choose-in-zsh-animated-light.svg" width="824" alt="Terminal recording: before-enter holds a find delete line, shows a question with the rewritten -print line and the typed line, moves the mark with the arrow keys, and runs the -print line so old.tmp stays.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/hold-a-line-and-choose-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/hold-a-line-and-choose-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/hold-a-line-and-choose-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/hold-a-line-and-choose-in-bash-still-light.svg">
<img src="asset/readme/hold-a-line-and-choose-in-bash-animated-light.svg" width="824" alt="Terminal recording in bash: before-enter holds a find delete line, shows a question with the rewritten -print line and the typed line, moves the mark with the arrow keys, and runs the -print line so old.tmp stays.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/hold-a-line-and-choose-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/hold-a-line-and-choose-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/hold-a-line-and-choose-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/hold-a-line-and-choose-in-fish-still-light.svg">
<img src="asset/readme/hold-a-line-and-choose-in-fish-animated-light.svg" width="824" alt="Terminal recording in fish: before-enter holds a find delete line, shows a question with the rewritten -print line and the typed line, moves the mark with the arrow keys, and runs the -print line so old.tmp stays.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/hold-a-line-and-choose-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/hold-a-line-and-choose-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/hold-a-line-and-choose-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/hold-a-line-and-choose-in-pwsh-still-light.svg">
<img src="asset/readme/hold-a-line-and-choose-in-pwsh-animated-light.svg" width="824" alt="Terminal recording in PowerShell: before-enter holds a find delete line, shows a question with the rewritten -print line and the typed line, moves the mark with the arrow keys, and runs the -print line so old.tmp stays.">
</picture>
</a>

</details>

## Install

Take the archive for your computer from the
[GitHub releases](https://github.com/Aquaticats/Monochromatic/releases?q=monochromatic-before-enter)
and put `before-enter` into a folder on your `PATH`.
There are archives for Linux on x86-64 and ARM;
those with `musl` in the name run on any distribution.
It is not on crates.io yet.

Then put its line into the start files of your shells:

```sh
# a terminal
before-enter init
```

Tick the shells that should have it.
`before-enter init --every-shell` does it for all of them without a question,
and `before-enter init --no-shell` takes every line out again.
`before-enter init bash` prints the hook for one shell,
such as the code that the line in a start file runs.
The line goes into `~/.bashrc`,
`~/.zshrc`,
`~/.config/fish/config.fish`
or the file that PowerShell calls `$PROFILE`,
each where your variables put it.

PowerShell has to be version 7 or newer.
The hook binds Enter in PSReadLine and calls what Enter did before,
so it works beside async-prompt's hook in either loading order.
A mistake inside the hook never stops your command or prompt.

fish has to be 4.0 or newer.
The hook binds Enter by its name,
which an older fish does not know,
so lines run there without a check.

Its line goes after anything else that changes what Enter does.
The hook keeps what Enter did before and calls it when the line may run.
fish runs `fish_user_key_bindings` later than its start files,
so the hook looks there once more at the first prompt.

## Write a rule

Every `.jsonc` file in `${XDG_CONFIG_HOME:-~/.config}/monochromatic-dev/before-enter/` is read,
in the order of the file names.
The files are read again at every Enter,
so an edit counts at once.

```jsonc
// ~/.config/monochromatic-dev/before-enter/claude.jsonc
{
  "rules": [
    {
      "name": "claude-yolo",
      "when": "^claude(?:\\s|$)",
      "rewrite": { "replace": "\\s--yolo(\\s|$)", "with": " --dangerously-skip-permissions${match[1]}" },
    },
  ],
}
```

To see what your rules do with a line without running it:

```sh
echo 'claude --yolo' | before-enter explain --shell=fish
```

The recording runs `explain` on `sort numbers.txt`,
after showing the rule file it reads:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/explain-a-line-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-a-line-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-a-line-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-a-line-in-zsh-still-light.svg">
<img src="asset/readme/explain-a-line-in-zsh-animated-light.svg" width="824" alt="Terminal recording: before-enter explain reads a sort rule and reports the pattern, the rewrite and the final line for sort numbers.txt without running it.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/explain-a-line-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-a-line-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-a-line-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-a-line-in-bash-still-light.svg">
<img src="asset/readme/explain-a-line-in-bash-animated-light.svg" width="824" alt="Terminal recording in bash: before-enter explain reads a sort rule and reports the pattern, the rewrite and the final line for sort numbers.txt without running it.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/explain-a-line-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-a-line-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-a-line-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-a-line-in-fish-still-light.svg">
<img src="asset/readme/explain-a-line-in-fish-animated-light.svg" width="824" alt="Terminal recording in fish: before-enter explain reads a sort rule and reports the pattern, the rewrite and the final line for sort numbers.txt without running it.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/explain-a-line-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-a-line-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-a-line-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-a-line-in-pwsh-still-light.svg">
<img src="asset/readme/explain-a-line-in-pwsh-animated-light.svg" width="824" alt="Terminal recording in PowerShell: before-enter explain reads a sort rule and reports the pattern, the rewrite and the final line for sort numbers.txt without running it.">
</picture>
</a>

</details>

### Find your rules

`before-enter info` prints the folder your rules are read from,
how many rules there are,
and the path of every rule file with the names of its rules.
A rule that is off because of a mistake is marked,
and the mistake stands below it.

```text
rule folder: ~/.config/monochromatic-dev/before-enter
2 rules in 2 files

~/.config/monochromatic-dev/before-enter/claude.jsonc
  1 rule: claude-yolo

~/.config/monochromatic-dev/before-enter/names.jsonc
  1 rule: atop-without-sudo
  1 named string: end-of-word
```

The recording shows `before-enter info` with one rule file in the invented home:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/find-your-rules-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/find-your-rules-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/find-your-rules-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/find-your-rules-in-zsh-still-light.svg">
<img src="asset/readme/find-your-rules-in-zsh-animated-light.svg" width="824" alt="Terminal recording: before-enter info prints the rule folder, the rule count and the rule file with its rule.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/find-your-rules-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/find-your-rules-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/find-your-rules-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/find-your-rules-in-bash-still-light.svg">
<img src="asset/readme/find-your-rules-in-bash-animated-light.svg" width="824" alt="Terminal recording in bash: before-enter info prints the rule folder, the rule count and the rule file with its rule.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/find-your-rules-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/find-your-rules-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/find-your-rules-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/find-your-rules-in-fish-still-light.svg">
<img src="asset/readme/find-your-rules-in-fish-animated-light.svg" width="824" alt="Terminal recording in fish: before-enter info prints the rule folder, the rule count and the rule file with its rule.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/before-enter/cli/asset/readme/find-your-rules-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/find-your-rules-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/find-your-rules-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/find-your-rules-in-pwsh-still-light.svg">
<img src="asset/readme/find-your-rules-in-pwsh-animated-light.svg" width="824" alt="Terminal recording in PowerShell: before-enter info prints the rule folder, the rule count and the rule file with its rule.">
</picture>
</a>

</details>

### The keys of a rule

- `name`:
  required,
  and unique across all files.
  Every warning starts with it.
- `when`:
  a condition.
  A rule with a `rewrite` may leave it out and then acts wherever `replace` matches.
- `on`:
  `"command"` looks at each command in the line by itself and is the default.
  The commands in the text of `bash -c '...'`,
  `eval '...'` and the like count too.
  `"line"` looks at the whole line.
- `warn`:
  text to print.
  Say why the line is not what you want and what to type instead,
  with the exact text where there is one.
- `hold`:
  `true` asks before the line runs.
  When you know the better line,
  let the rule make it with `rewrite` as well,
  so that one key runs it and nobody has to type it.
- `afterwards`:
  text to print once the question is gone,
  such as how to undo the command.
  It is printed only when you run the line that this rule changed,
  and not after 0,
  Tab,
  Esc or Ctrl+C.
  The rule needs `"hold": true` and a `rewrite` or `env`.
- `rewrite`:
  `replace` is a pattern,
  and `with` is the [template](#rewrite-templates) to fill for each match.
- `env`:
  variables for this command only.
  `{ "NAME": "value" }` sets one and `{ "NAME": null }` takes one away.
  Behind `sudo` they are written after its options.
  Where no command is started,
  as in `export A=1` or `sudo -e file`,
  they are left out.
  A variable you typed yourself stays as you typed it.
- `notify`:
  `true` also shows the warning as a desktop notification,
  for commands that fill the screen.
  [A warning as a notification](#a-warning-as-a-notification) says how it arrives.

Patterns are those of the Rust `regex` library,
which has no look-around and no backreferences.
`not` and named rules cover most of what look-around is used for.
Every capture name in a pattern must also be a valid variable name in a JavaScript module.
This applies even to unused groups and conditions.
Rename groups such as `word.length`,
`match[1]` or the reserved word `class` before using them.
End a pattern with `(?:\s|$)` and not with `\b`,
because `^npm\b` also matches `npm-run-all`.

### Rewrite templates

`before-enter` and `async-prompt` share a JavaScript-style template syntax.
For `^echo (?<word>.+)$` matching `echo cat`,
these are the substitutions in `rewrite.with`.

- `${word}` and `${match[1]}` give `cat`.
  Named groups also have numbers in the order their opening parentheses appear.
- `${match[0]}` gives the whole match,
  `echo cat`.
- `${word.length}` and `${match[1].length}` give `3`.
  Length counts UTF-16 code units as in JavaScript,
  so `🐈` counts as `2`.
- `$$` gives a dollar sign.
  Use `$${HOME}` to pass `${HOME}` through to the shell.

An optional group that did not participate gives empty text and length `0`.
An unknown group or unsupported expression turns the rule off.
Check the message in `before-enter info`.
The templates do not run JavaScript.
The index in `${match[1]}` selects a capture directly.
We found no use for arrays,
spread syntax or `Intl.Segmenter` in rewrites,
so the [shared parser](../../rewrite-template/core-rust/README.md) leaves them out.

When updating older rules,
change `$word` to `${word}`,
`$1` or `${1}` to `${match[1]}`,
and `${len:word}` or `${len:1}` to `${word.length}` or `${match[1].length}`.
The old length counted Unicode scalar values,
so `🐈` used to count as `1`.

### A warning as a notification

A rule with `notify` posts its warning as `before-enter`,
on the channel "Shell line check" (`monochromatic-shell-line-check`).
It pops up,
and Plasma lists the channel in System Settings under Notifications,
where its pop-up and its history can be switched.

The shell does not wait for the desktop.
The check starts the program once more to post,
as `before-enter post-notification`,
and that process ends when the desktop has taken the notification or turned it down.
It waits at most three seconds for each answer,
and after twelve seconds it ends whatever it is doing.

When a notification could not be shown,
the reason of the last one is in `~/.local/state/monochromatic-dev/before-enter/last-notification-failure.log`
(under `XDG_STATE_HOME` where that is set).
The printed warning is shown either way.

### Conditions

A condition is a pattern or one of these,
nested as you like:

- `{ "rule": "<name>" }`:
  true when the condition of that rule is.
- `{ "env": "<variable>" }`:
  true when the command would see the variable.
  `"matches"` beside it adds a pattern for the value.
- `{ "all": [...] }`,
  `{ "any": [...] }` and `{ "not": ... }`.

### Strings with a name

Parts of patterns and texts can be named once and used in every file:

```jsonc
// ~/.config/monochromatic-dev/before-enter/names.jsonc
{
  "strings": {
    "end-of-word": "(?:\\s|$)",
  },
  "rules": [
    {
      "name": "atop-without-sudo",
      "rewrite": {
        "replace": { "concat": ["^atop(?<rest>", { "string": "end-of-word" }, ")"] },
        "with": "sudo atop${rest}",
      },
      "warn": "atop shows more when it runs with sudo.",
      "hold": true,
    },
  ],
}
```

`concat` joins its pieces exactly as written.
A named pattern with a choice such as `npm|yarn` therefore needs its own `(?:...)`.

### Groups

Rules apply one after the other,
each to the line that the one before it left.
`{ "parallel": [...] }` lets its rules start from the same line and puts their changes together.
When parallel rules change the same text in different ways and each of them has `"hold": true`,
you choose between their results.
When one of them does not hold,
it is a mistake:
a warning names them,
none of the changes of their group is made,
and you are asked about the line as you typed it.
`{ "sequence": [...] }` makes a sequence inside a parallel group.

A rule that takes a variable away puts `env` in front of the command,
and one that sets a variable behind `sudo` writes between `sudo` and its command.
Later rules see that,
so `^git` no longer matches `env --unset=NAME git push`.
Put such rules last.

## What holds for a PowerShell line

PowerShell is read more carefully than the other shells because it has no grammar here:
rules read simple commands,
pipelines,
`;`,
`&&`,
`||`,
`$(...)` in an unquoted word,
parentheses and script blocks.
A line that cannot be read with certainty runs as it was typed,
is never held and is never rewritten.
That covers an unclosed quote or bracket,
a here-string (`@'...'@`),
a hash literal (`@{...}`),
block comments (`<#...#>`),
brackets such as `$a[0]`,
a double-quoted subexpression (`"$(...)"`),
`--%`,
and a typographic quote such as `’` or `”`,
which PowerShell takes for a quote like `'` and `"`.
`before-enter explain --shell=pwsh` says this too,
and says when a line was left as typed.

Variables that a rule sets or removes are passed through `env` before the command,
as `env --unset=OLD 'NAME=value' command`.
They therefore reach programs on `PATH` and not PowerShell cmdlets or aliases.

PowerShell's PSReadLine queues keys typed ahead before the hook runs.
The hook takes them away while a held line is asked about and puts them back when no question opens.
The person sees that their keys were thrown away in the question.

## Commands that programs run

A program that wants one command run often starts `bash -c 'the command'`.
Editors,
build tools and coding agents do that.
No key is pressed there,
so the hook for Enter never sees it.

`before-enter init --every-shell` covers these as well on Linux,
for `bash -c`,
`zsh -c`,
`fish -c` and `pwsh -Command`:

- All your rules apply.
  Nobody can be asked,
  so a command that a rule holds does not run.
  The program gets exit code 126 and the messages on its error output.
- A rule that changes a command without `hold` changes it there too.
  The shell starts again with the changed command in place of the old one,
  so its arguments and options stay.
- `~/.local/state/monochromatic-dev/before-enter/stopped-commands.log` says when a command was stopped,
  which program ran it and which rule stopped it.
  The command itself is left out,
  because it can hold a password.
- When before-enter is missing,
  fails or takes longer than two seconds,
  the command runs as it was given.

Each `bash -c` took about 3 thousandths of a second longer with it on a loaded computer.

### Where it stands

Each shell has a hook of its own in `~/.local/share/monochromatic-dev/before-enter/`.
`init` writes them,
so run it again after an update.

- zsh reads its hook through a line in `~/.zshenv`,
  and in `$ZDOTDIR/.zshenv` when that variable is set.
- fish and PowerShell read theirs through a line in the start file that has the line for Enter.
- bash reads the file that `BASH_ENV` names,
  and `~/.config/environment.d/60-monochromatic-before-enter.conf` sets that from your next login on.
  bash passes over `BASH_ENV` and reads `~/.bashrc` when its input is a socket and no shell is around it.
  Programs on Node that you start from the desktop do that,
  so a line stands there as well.
  A `~/.bashrc` that returns early in shells without a prompt never comes to it.

In your terminals these lines do nothing.
`before-enter init --no-shell` takes all of this away.

Some desktops drop a variable on the way from `environment.d` to your programs.
After the login,
see whether it arrived:

```sh
# a terminal
printenv BASH_ENV
```

When another file in `environment.d` sets `BASH_ENV` already,
`init` names that file and leaves bash alone.

### What is not covered

- Script files,
  which are programs of their own.
- `sh -c`,
  which reads no file before the command.
- A bash that is started with an emptied environment,
  and a shell that is told to read no start file,
  such as `pwsh -NoProfile` or `fish --no-config`.
- PowerShell before 7.4 stops a held command and cannot change one.

## Skip it

`BEFORE_ENTER=off` in front of a command skips the rules for that command.
Exporting it turns the program off for that shell.

## What it does not do

- Aliases,
  variables and `!!` are seen as typed,
  and `sudo codex` is a `sudo` command.
- fish abbreviations and a search through the history such as Ctrl+R can pass by the rules.
- Other keys that submit a line,
  such as Ctrl+O in bash,
  are not covered.
- In bash with vi keys,
  Enter in the mode for replacing (`R`) runs the line unchecked.
  readline sets that key itself and asks no binding.
- Taking a variable away does not work for aliases,
  functions and commands that are part of the shell.
- What you type at a `read` prompt is never checked.
- In PowerShell,
  a rule's variables reach programs through `env`,
  so they do not reach cmdlets or aliases,
  and a line with brackets,
  a hash literal,
  a here-string or `--%` runs unchecked.
- A held line stays in the editor when the person edits or drops it,
  and the question is asked on the terminal as in the other shells.

It stores which mistakes in your rule files it already told you about,
and which rule stopped a command of which program,
but never what you typed or what the program ran.

## What it costs

At every Enter the shell starts this program once,
and nothing stays running in between.
Most of the time goes into the shell starting any program at all.
Measured in alternation on a machine under heavy load,
a check took this many times as long as the same hook with the smallest program there is.
Each number is the middle of one measurement:

- bash:
  1.4 and 1.6.
- zsh:
  1.5 and 1.5.
- fish:
  1.3,
  1.4 and 2.3.
- PowerShell:
  measured against `true` in its own test,
  as the same kind of ratio;
  see `tests/pwsh_how_fast_a_check_is.rs`.

Single rounds lay mostly between 0.7 and 3.
That was a few milliseconds for each Enter.

## Write a hook

A hook for a shell without a prompt adds `--nobody-to-ask`.
Its answer can be the word `stop`:
a rule holds the command,
and it must not run.
With `--shell-process=<number>`,
the process number of that shell,
the record says which program started it.

`before-enter check --shell=<shell> --session=<token>` reads the typed text on standard input.
One line end at the very end is taken off.

- bash and zsh take an unfinished command line by line.
  Their hooks send all of it so far and add `--earlier-lines=<count>`
  for the lines at the start that the shell has taken already.
  Commands that end in these lines are not looked at again,
  and none of these lines changes.
- A pasted or recalled command of several lines has no earlier lines,
  and neither has anything in fish,
  which hands over a command once it is whole.

With `--ask` the program asks on `/dev/tty` when a rule holds the line,
and answers when the person has decided.
It draws below the cursor and cleans up afterwards,
so the shell can go on as if nothing had happened.
When the cursor is not at the end of the text,
`--cursor=<count>` says how many characters are in front of it,
so that the question covers none of the text.
Without `--ask` a held line runs as it was typed.

bash takes the typed line off the screen before it calls its hook.
So its hook passes `--ask-later` first,
and a held line gives only the word `ask`.
The hook then calls again with `--ask` and `--prompt=<text>`,
the last row of its prompt,
and the program draws the line above the question and takes it away afterwards.

The answer on standard output is:

```text
run 1
before-enter: you typed: claude --yolo (claude-yolo)
claude --dangerously-skip-permissions
```

- The first word is what to do with the text:
  `run` it,
  put it at the prompt to `edit`,
  or `drop` the line.
  The number is how many lines of messages follow.
- The messages are for the person.
- Everything behind them is the text to use,
  which can have several lines.
  After `drop` it is empty,
  or only the earlier lines of an unfinished command.

Before it asks,
the program prints a line with only `ask`.
A hook that has read it and gets no whole answer afterwards keeps the line at the prompt,
because the program was ended while it asked and nobody has agreed to anything.
The hook then clears the rows below the cursor,
shows the cursor again and gives Ctrl+C its meaning back.
In every other case without a whole answer or with another exit code than 0,
the line runs as it was typed.
Only 130 is different:
that is Ctrl+C,
and the line stays.
`--session` is a name for the running shell that begins with its process number;
each mistake in a rule file is told once to each session.
A hook that `init` printed also passes `--hook` with a mark of its own text.
When the program is updated while a shell is open,
that mark no longer fits,
and the person is told once to open a new terminal.
The hooks this program prints are in `src/answering_the_shell_and_the_person/`.

## The source

Each folder in `src/` is one step from the typed line to the answer and uses only the folders before it.
`src/lib.rs` lists them in that order,
and the links in a folder named `uses` show what the folder beside them needs.

## License

LGPL-3.0-or-later.
