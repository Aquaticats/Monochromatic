# before-enter: warn about or rewrite a typed command before it runs

`before-enter` matches the command line a person just typed in bash,
fish or zsh against rules in `.jsonc` files,
then warns about it,
rewrites it,
or both.

## Why it exists

The owner has one hand-written warning,
for `codex`,
and wants many more rules.
In the owner's words (2026-12-16T20:53:05-05:00):
"I only have that one rule now because it's too hard to write and keep track of all the rules I really want."
So the number of rules in use today says nothing about how many are wanted,
and the tool succeeds when a new rule is easy to write and the whole set is easy to keep track of.

## Status

Design written 2026-12-16T20:19:38-05:00.
Revised 2026-12-16T20:46:18-05:00 after a second-pass reading
(Claude Sonnet,
the same vendor as the author,
so not an independent review).
The owner confirmed it at 2026-12-16T20:48:12-05:00:
"Yes,
build it (Recommended)".
The program and the hooks for bash,
zsh and fish are built in `package/before-enter/cli`.
Two Claude Sonnet reviewers read and tried them
(the same vendor as the author,
so a second pass),
and [what they found](../../package/before-enter/cli/doc/what-the-gate-review-found-before-the-first-release.md)
is fixed or named there as left alone.
Versions labelled `alpha` go to GitHub releases,
and the owner's machine-wide tools install the newest one from there.
Bash,
zsh and fish load the hooks on the owner's machine.

Open:

- The first crates.io release.
  The owner chose "After some days of use" on 2026-12-17,
  so faults go into further alphas until the owner says that 0.1.0 may come.
  Asked again on 2027-01-01,
  after 0.1.0-alpha.17 had brought the check of commands that programs run,
  the owner chose "Wait for more days of use".
  It needs the owner once
  (`doc/runbook/publish-crate-first-time.md`).
Prior art and measurements:
[the research record](../research/warning-about-or-rewriting-a-typed-command-before-it-runs-prior-art.md).

## The owner's answers of 2026-12-16

- Rules act when the line is accepted,
  not while it is being typed.
- It is a nudge,
  not a safety guard:
  with a missing program or a broken rule file,
  commands still run.
- A rule sees each command in the line,
  unless it asks for the whole line.
- Rules come only from the person's own config folder,
  never from a project.
- It is published,
  like the shadow tools,
  and named `before-enter`.
- The pattern engine is the `regex` crate,
  chosen after engines with look-around were measured.
- Conditions combine patterns and named rules with and,
  or and not.
- tree-sitter grammars split a line into commands.
- Rule files can name strings and join them
  (2026-12-16T20:30:23-05:00:
  "We are going to support concating or referencing strings.").
  The owner chose plain JSON pieces,
  and refused `{{name}}` inside strings.
- Each rule decides whether the line waits for a second Enter.
  Without a setting,
  a warning prints and the command runs,
  and a rewritten line runs at once.
- All matching rules apply in order,
  and groups run rules in sequence or in parallel.
  The owner was offered a "first match" group and did not take it.
- When parallel rules change the same text:
  "Emit a warning and have whatever natually would happen happen.
  This is considered user error creating undefined behavior."
  Amended 2026-12-16T20:23:29-05:00:
  "I changed my mind:
  That specific warning also requests a hold."
- An environment variable on the same line skips the rules for its own command.
  A key sequence was offered and refused,
  because in fish a pause inside it does something else.
  The option the owner chose also skips whole-line rules,
  and turns the tool off for a shell that exports the variable.
- Abbreviations and recall (2026-12-16T20:46:18-05:00):
  "Consider using abbv or recall while also using our thingy another user error resulting in undefined behavior."
  And then:
  "Up arrow recall isn't covered in that user error exemption."
- The codex warning prints and codex runs,
  with no hold (2026-12-16T20:48:12-05:00):
  "Print and run,
  because I set codex to not fullscreen by default.
  And as for things that fullscreen by default:
  We warn both via stderr and via system notification."

Put to the owner and not objected to:
one small Rust program does the matching,
`monochromatic-jsonc-edit` reads the rule files,
it works in interactive shells only,
each shell gets a thin hook printed by the program (an exception to the rule against shell scripts),
and the hand-written `codex` warning becomes the first rule.

## The owner's answers of 2026-12-17

Given after the first hours of use and recorded 2026-12-17T02:29:01-05:00;
the choices for clashing parallel rules and for reviews were recorded 2026-12-17T09:55:40-05:00.
Where they differ from an answer of the day before,
these count.

- A choice between the lines:
  "We probably need branching.
  User should be able to run the rewritten command or run the original command on (r/o) or something."
  And:
  "Don't be dead set on r/o or that interaction for the best UX."
- Who asks:
  "We seem to be returning control to the shell for what happens after Enter.
  That looks like bad design to me."
  Until then a held line went back to the line editor of the shell,
  and a second Enter there meant yes.
- The form,
  out of three that were shown:
  "Both lines,
  both arrows and a letter for each line."
  The letters became numbers:
  "0 stands for original."
  and "Lets just do numbers.
  No letters."
- When:
  "Only where the rule says so (Recommended)",
  which is a rule with `"hold": true`.
- Parallel rules that change the same text in different ways:
  "I'm reversing that parallel rule same command decision:
  In this case all shall be offered but hold need to be set to true for every,
  else we warn."
  Asked whether the line then waits or runs,
  the owner chose "Warn and ask (Recommended)":
  the warning,
  and a question about the line as it was typed.
- Reviews while the program is in alpha:
  "After larger changes (Recommended)",
  and one before `0.1.0`.
  They run beside the releases:
  "Make alphas' reviews async this session from now on."
- No waiting,
  after a version in which Enter counted only after 0.7 seconds and every other key after 0.2 seconds:
  "we shouldn't really add a delay here.
  Sometimes the user is pretty confident and wants to get it over with.
  And we shouldn't add artificial delays to numbers and arrows too."
  So a second Enter out of impatience or a key held down answers the question.
- Prior art the owner named:
  [thefuck](https://github.com/nvbn/thefuck),
  which shows one suggestion with `[enter/↑/↓/ctrl+c]` and hands one line to the shell,
  and the link hints of [Vimium C](https://github.com/gdh1995/vimium-c),
  where a key stands beside each choice and acts at once.

Before this was put to the owner a small stand-in asked on the terminal from inside Enter in real bash,
zsh and fish.
Running either line,
editing and dropping worked in all three,
and the shells did not notice that something had been drawn below their line.
Keys typed ahead were thrown away before the question.
One of seven runs in bash ended with an empty screen,
for a reason that was not found.
It did not come back in forty runs of the real program.

## The owner's answers of 2027-01-01

Recorded 2027-01-01T06:42:38-05:00.
The owner asked whether rules can set "a custom message on every occasion",
and then "What additions could be potentially useful?"
Claude offered four additions,
and the owner chose two:

- "Text after the question (Recommended)":
  the key `afterwards`,
  described under "A rule".
  Until then a message of a held line was gone once the person had decided,
  also the one that says how to bring deleted files back.
- "Rule name on silent changes (Recommended)":
  a line that changes without a question names the rules behind it that have no `warn`.
  Until then only `explain` could tell which rule it was.

Offered and not chosen:

- Captures such as `${file}` in `warn`.
- A short `label` beside a choice in the question instead of the name of its rule.

### Commands run without a prompt

Recorded 2027-01-01T06:56:21-05:00.
An agent's test command changed the scale of the owner's desktop
([what happened](../troubleshooting/a-test-kwin-writes-its-scale-into-the-desktops-settings-and-steam-opens-small.md)),
and the owner chose how before-enter is to stop such a command.
Asked for a refusal in the agents' guardrail plugins,
the owner wrote:
"Use before-enter instead to do 1."
On which rules then apply:
"All rules".
On an option for agents:
"I don't believe --for-agent is the right way to go about it?
Surely there is a way to make before-enter auto do it and also not be aware of agents?"
On which programs are checked,
between chosen programs and every program:
"2,
if a program wants to run rm with a var or wildcard with bash -c,
they're fundamentally wrong.
This is also a nice way to catch badly written programs."

What follows from that:

- before-enter checks the command of every shell that is started to run one command (`bash -c`),
  and has no notion of which program asked.
- bash reads the file that `BASH_ENV` names before it runs such a command,
  and has the command in `BASH_EXECUTION_STRING` by then.
  The hook for these shells goes into that file,
  and `before-enter init` sets the variable for the whole login.
- There is nobody to ask,
  so a held line does not run.
- All rules apply,
  also to a `bash -c` that a script or a build starts.

Tried on 2027-01-01 with a stand-in for the program and a scratch home:

- A held command did not start,
  also behind `timeout` inside a `bash -c`,
  and the shell ended with 126.
- A script file,
  `sh -c` and a bash started with an emptied environment were not checked.
- Claude Code hands bash its command as quoted text behind `eval`,
  where a rule for commands does not see it yet.
- zsh has the command in `ZSH_EXECUTION_STRING` when it reads `.zshenv`,
  and fish reads `config.fish` for `fish -c` too.
  Holding a line there was not tried then;
  "The same in every shell" says what came of it.

The owner on putting the variable into the login settings:
"Be careful with environment.d",
and 2027-01-01T07:12:59-05:00:
"yes you can edit environment.d .
It's just that sometimes some vars aren't really applied.
I believe we already have troubleshooting docs on this.
But with a little bit of care you can make sure you do what you think you do."

What care means here:

- Plasma keeps the value of the login when the login already has a variable of that name,
  which is how `PATH` from `environment.d` is lost
  ([record](../troubleshooting/plasma-overwrites-environment-d-path.md)).
  No login set `BASH_ENV` on 2027-01-01,
  and four variables that only `environment.d` sets were in the user manager,
  Plasma Shell,
  OdyTTY,
  Claude Code and kded.
- The hook finds before-enter without `PATH`.
- A process that runs already never gets the variable.
  `systemctl --user set-environment` gives it to services that start before the next login.
- It counts as applied only when it is in `/proc/<process>/environ` of those programs after a new login,
  and a held command from each of them did not run.
- When before-enter is missing,
  fails or takes too long,
  the command runs as it was given.

#### The same in every shell

The owner asked on 2027-01-01 for before-enter to be finished:
"Can we say before-enter is finished now?
If not,
finish it and release new alpha and remove the "unfinished" warning."
And on the check of the login:
"No need to verify my login.
You can use a container/vm."

**Written by Claude**;
the owner has not read these choices:

- zsh gets a line in `.zshenv`,
  fish in `config.fish` and PowerShell in its profile,
  each in front of the line for Enter.
- fish and PowerShell keep the command in no variable,
  so their hooks read the words that the shell was started with.
- `exit` in a start file ends bash and zsh.
  fish 4.10 and PowerShell 7.7 pass over it and run the command,
  so the fish hook replaces itself with a program that ends with 126,
  and the PowerShell hook ends the process.
- A changed command makes the same shell start again with the new text in place of the old one.
  Before,
  bash ran it from inside the start file,
  where `-e` is off and the rest of the start files is not read yet.
- A shell that was checked keeps its own process number in a variable,
  and passes it on only to the shell that takes its place.
  Without that,
  a command that reads `~/.bashrc` itself was checked again and again without end
  when a rule changed it
  (reproduced on 2027-01-01 in a scratch home),
  and `bash -lc` told each warning twice.
- `sh -c` stays unchecked:
  a shell started under that name reads no file before the command.

Checked on 2027-01-01 in a virtual machine with Fedora 43 and Plasma,
by logging in three times without a person:

- Before `init --every-shell`,
  a program on Node that the desktop started at the login ran a stand-in for a test KWin
  with `bash -c`,
  `zsh -c` and `fish -c`.
- After it and a new login,
  `BASH_ENV` was in KWin,
  Plasma Shell,
  ksmserver and kded6,
  the program was told 126 by bash and zsh,
  and the record named it as `node`.
  The user manager itself does not show the variable in `/proc`,
  because it reads the setting after it has started.
- After `init --no-shell` and another login the variable was gone and the stand-in ran again.
- fish 4.2 of that system could not read the fish hook as it was then
  (`command substitutions not allowed in command position`),
  which the fish 4.10 of the owner's computer takes.
  The mended hook was tried with fish 4.2.0,
  and with 4.0.2 in a Debian container.
- The released 0.1.0-alpha.17,
  downloaded from GitHub and installed there as the README says,
  stopped the stand-in in bash,
  zsh and fish after the next login.

Suggested by Claude and not decided by the owner:
each refusal names the program that ran the command and the rule,
in a place that can be read later,
because the error output of a program is often thrown away.

## Rule files

Every `.jsonc` file in `${XDG_CONFIG_HOME:-~/.config}/monochromatic-dev/before-enter/` is read,
in name order.
Together they form one sequence.

```jsonc
// ~/.config/monochromatic-dev/before-enter/codex.jsonc
{
  "strings": {
    // One argument that is not the bare "--" that ends the options.
    "argument-before-dashes": "(?:[^-\\s]\\S*|-|-[^-\\s]\\S*|--\\S+)",
  },
  "rules": [
    {
      // A rule with no "warn", "rewrite" or "env" only gives a condition a name.
      "name": "codex-without-shared-server",
      "when": {
        "concat": [
          "^codex",
          "(?:\\s+", { "string": "argument-before-dashes" }, ")*?",
          "\\s+--no-daemon(?:\\s|$)",
        ],
      },
    },
    {
      "name": "codex-shared-server",
      "when": { "all": ["^codex(?:\\s|$)", { "not": { "rule": "codex-without-shared-server" } }] },
      "warn": "Codex started without --no-daemon. A shared server restart can leave follow-ups queued.",
    },
  ],
}
```

```jsonc
// ~/.config/monochromatic-dev/before-enter/habits.jsonc
{
  "rules": [
    {
      "name": "force-with-lease",
      "when": "^git\\s+push(?:\\s|$)",
      "rewrite": { "replace": "\\s(?:-f|--force)(\\s|$)", "with": " --force-with-lease${match[1]}" },
      "warn": "Rewrote --force to --force-with-lease.",
    },
    {
      "parallel": [
        { "name": "pipe-to-shell", "on": "line", "when": "\\bcurl\\b[^|]*\\|\\s*(?:sudo\\s+)?(?:ba|da|fi|k|z)?sh(?:\\s|$)", "warn": "This runs a download unread.", "hold": true },
        { "name": "npm-to-pnpm", "when": "^npm\\s+(?:install|run)(?:\\s|$)", "rewrite": { "replace": "^npm", "with": "pnpm" } },
      ],
    },
  ],
}
```

### The owner's first wanted rules

Asked for at 2026-12-16T20:57:19-05:00:
"make --yolo map to --dangerously-skip-permissions in claude",
and "warn and hold when running atop w/o sudo".
They are in the owner's config folder,
and the program's tests hold copies of them.

```jsonc
// ~/.config/monochromatic-dev/before-enter/claude.jsonc
// claude --yolo is short for --dangerously-skip-permissions.
{
  "strings": {
    // One argument, quoted parts kept whole. A bare "--" is not one, so nothing after it changes.
    "argument-with-quotes": "(?:(?:[^-\\s\"']|-[^-\\s\"']|--[^\\s\"'])(?:[^\\s\"']|\"[^\"]*\"|'[^']*')*|-|\"[^\"]*\"\\S*|'[^']*'\\S*)",
    "claude-yolo": {
      "concat": [
        "^(?<before>claude(?:\\s+", { "string": "argument-with-quotes" }, ")*?\\s+)",
        "--yolo(?<after>\\s|$)",
      ],
    },
  },
  "rules": [
    {
      "name": "claude-yolo",
      "rewrite": { "replace": { "string": "claude-yolo" }, "with": "${before}--dangerously-skip-permissions${after}" },
    },
  ],
}
```

```jsonc
// ~/.config/monochromatic-dev/before-enter/atop.jsonc
{
  "rules": [
    {
      "name": "atop-without-sudo",
      // "sudo atop" is the command sudo, so this matches only without it.
      "rewrite": { "replace": "^atop(?<rest>\\s|$)", "with": "sudo atop${rest}" },
      "warn": "atop cannot show disk use per process without sudo.",
      "hold": true,
    },
  ],
}
```

Until 2026-12-17T10:06:34-05:00 this rule only named `sudo atop` in its warning.
The question then offered nothing but the line as it was typed,
and the owner wrote:
"Rewrite our rules."
A rule that knows the better line makes it,
so that one key runs it.
The rule for `codex` had the same fault.
For `codex`,
`codex resume` and `codex fork` without `--no-daemon` the owner chose "Offer both (Recommended)":
the line with the option is marked,
and 0 runs the typed one.
Uses that start no session on this machine run without a word.
That rule is in [the copy the tests use](../../package/before-enter/cli/tests/fixtures/owner-rules/codex.jsonc).

The third was about how `pacman -Syu` shows its packages.
In the owner's terminal the table does not fit,
so pacman replaces it with a list of names and new versions,
and the old versions and sizes are gone.
The owner (2026-12-16T21:01:40-05:00):
"It simply drops all the info,
which is much much worse than wrapping."
`COLUMNS=0` tells pacman there is no limit,
so it prints the table and the terminal wraps it.
It also turns pacman's progress bars off.
That is an accepted limitation (2026-12-16T21:22:20-05:00).
The owner wanted a separate speed tracker for pacman alone,
with no code of this project's:
"If standard/popular utils can't do this,
just leave this as a limitation."
`pv --watchfd` showed the speed of a download pacman made in its own process.
With `DownloadUser` set,
as on the owner's machine,
pacman downloads in a separate process that starts after the prompt,
which a container could not show,
because it refused pacman's sandbox.
With a stand-in that starts its writing process later,
`pv` started first never showed the download,
and `pv` started during it did.
So a rule cannot start `pv` together with pacman,
and a person can run `sudo pv --watchfd =pacman` in another tab once the download has begun.
`pv` also draws lines for pacman's log and lock files.
The owner chose,
from runs against a copy of the package database,
"COLUMNS=0 .
Wrapping is fine."

```jsonc
// ~/.config/monochromatic-dev/before-enter/pacman.jsonc
{
  "rules": [
    {
      // Installing, upgrading and removing need root. Searching and listing (s, i, g, l, p) do not.
      "name": "pacman-needs-sudo",
      "rewrite": {
        "replace": "^pacman(?<rest>(?:\\s+--[a-z-]+)*\\s+-(?:S[a-fhjkmnoqrt-z]*|R[a-oq-z]*|U[a-oq-z]*|D[a-jl-z]*|F[a-z]*y[a-z]*)(?:\\s|$))",
        "with": "sudo pacman${rest}",
      },
    },
    {
      // pacman drops its table for a short list when it thinks the screen is too narrow. Zero means no limit.
      "name": "pacman-upgrade-shows-every-column",
      "when": "^(?:sudo\\s+)?pacman\\s+-S[a-z]*u[a-z]*(?:\\s|$)",
      "env": { "COLUMNS": "0" },
    },
  ],
}
```

### Rules from the owner's shell history

The owner asked on 2026-12-17 "What other rules do you think would be useful?"
and "And look at my shadows."
The history of bash and fish was read for repeated corrections,
and the shadows for refusals that name a better line without offering it.
The owner then picked from the drafts (2026-12-17T10:45:11-05:00).

These change the line at once:

- `pacman` gets `sudo` when it installs,
  upgrades or removes,
  and so does `ufw`.
  Every such `pacman` line in the history was typed again with `sudo` straight after.
- `hx` becomes `helix`,
  also after `sudo`.
  It was an alias in bash alone,
  so it failed in fish and after `sudo`.
  The owner had the alias removed.
- `shelly aur search x` becomes `shelly search aur x`.
  Shelly reads the first order as the name of a package.
- `pnpm update -g` becomes `pnpm update --global --latest`.
  Without the option [Codex stayed on an old version](../troubleshooting/pnpm-global-codex-update.md).

These ask:

- `rm` offers `trash-put` when the shell fills in a name.
  In the owner's words:
  "make rm + anything that's not just static act like trash",
  and later the same day "make rm non literal hold:true."
- `helix` on a file in `/etc`,
  `/usr` or `/boot` offers `sudo helix`.
- `spectacle` offers `lumine-capture`,
  and `konsole` offers `odytty`.
  Both programs were removed,
  and so were the programs that stood in for them.
  A rule sees only what a person types,
  so a program that asks for one of them by name finds nothing.

The owner did not pick a question before a restart and one for `rg -r`.

For `rm`,
a variable,
a wildcard (`*`,
`?` or `[`) and the output of a command count as filled in by the shell.
Quoted or escaped ones do not,
and neither do `~` and `{a,b}`,
because the line shows what they stand for.
`trash-put` comes from the package `trash-cli`.
It takes the options of `rm` and works in `/tmp`,
where `gio trash` refuses.
`sudo rm` offers `sudo trash-put` in the same cases,
by the owner's "Cover sudo rm and warn with where the trash lands."
The question names the place,
because root has a trash of its own.
Both rules say once more how to undo it after the question is gone,
in the key `afterwards`.
The owner chose "Both rm rules (Recommended)" with the texts in front of them on 2027-01-01.
`trash-put` as root moved files from `/var/tmp` to `/root/.local/share/Trash`,
from `/home` to `/home/.Trash-0`
and from `/tmp` to `/tmp/.Trash-0` (tried on 2026-12-17):
it uses the trash in root's home only for files on the same file system,
and otherwise a folder at the top of the file system the files are on.
`sudo trash-list` showed all of them,
and `sudo trash-restore` in the old folder brought them back.
Both kinds of trash are emptied of everything older than a day,
[by timers and not by `systemd-tmpfiles`](../troubleshooting/systemd-tmpfiles-empties-a-freshly-trashed-folder-because-its-files-are-old.md).
Other options of `sudo` before `rm`,
such as `sudo -u name rm`,
stay as typed,
because the files would go to the trash of another account.

The rules are in [the copies the tests use](../../package/before-enter/cli/tests/fixtures/owner-rules).

Added 2027-01-01 because the owner asked "Make before-enter map tsc to tsrs":
`tsc` runs as `tsrs`.
`tsc --help`,
`-h` and `--all` stay,
because tsrs points at `tsc --help` for its options.
`tsc --init` becomes `tsrs --init`,
which tsrs refuses.
The owner wrote:
"Do we even ever need --init?
I believe not.
If not,
ban --init."
Its message gives the text to write instead,
because the owner asked for that:
"You gotta always give good specific messages.
That's part of the reason we just built more message emitting stuff into before-enter.
The --init one should get a specific message."
`tsrs` was installed with `pnpm add --global tsrs`,
because it was on `PATH` only inside this repository.

### A string

Wherever a rule takes a string (a pattern,
`with` or `warn`),
it also takes one of these:

- `{ "string": "<name>" }`:
  a string from a `strings` section.
- `{ "concat": [...] }`:
  its pieces joined in order,
  each a string or either of these forms.

Pieces are joined exactly as written,
with nothing added between or around them.
A named pattern such as `npm|yarn` therefore needs its own `(?:...)`.
A `strings` entry may itself use both forms.
Names are unique across all files,
and every file can use them.
A capturing group inside a named string moves the numbers of the groups after it,
so name the groups a rewrite uses.

### A rule

- `name`:
  required and unique across all files.
- `when`:
  a condition.
  A rule with a `rewrite` may leave it out,
  and then acts wherever `replace` matches.
- `on`:
  `"command"` (the default) or `"line"`.
- `warn`:
  text to print.
- `rewrite`:
  `replace` is a pattern and `with` is its replacement,
  with `${name}` or `${match[1]}` for a capture and `${match[0]}` for the whole match.
  [The shared syntax](../decision/javascript-style-rewrite-templates.md) uses `${name.length}` or `${match[1].length}`
  to count UTF-16 code units.
  Capture names must also be legal JavaScript module variable names.
  A group that did not take part gives empty text and length `0`.
  Every match of `replace` in the text the rule sees is replaced.
  A rule whose `replace` matches nothing changes nothing,
  prints no warning,
  and holds nothing.
  `$$` writes a dollar sign,
  so `$${HOME}` passes `${HOME}` through to the shell.
  Naming a group that does not exist is an error in the rule.
- `hold`:
  `true` asks before the line runs,
  as described under "The question".
  The default is `false`.
  A rule with only `hold` says which rule held the line.
- `afterwards`:
  text to print once the question is gone.
  It is printed only when the line that this rule changed runs:
  not for the line as it was typed,
  and not after editing or dropping.
  Several rules behind one line each print theirs.
  It needs `hold`,
  because without a question `warn` stays on the screen,
  and a `rewrite` or `env`,
  because otherwise there is no changed line.
  Without them the rule is reported as a mistake.
- `env`:
  variables to set for the command,
  as `{ "NAME": "value" }`,
  or to remove,
  as `{ "NAME": null }`.
  A value is a string in any of the forms of "A string".
- `notify`:
  `true` also shows the warning as a system notification,
  for a command that takes over the screen and would hide the printed one.
  The default is `false`.
  The tool cannot know which programs do that,
  so the rule says it.

Ending a pattern with `(?:\s|$)` rather than `\b` keeps `^npm` from matching `npm-run-all`.

### A condition

A pattern,
`{ "rule": "<name>" }`,
`{ "env": "<variable>" }` for a variable that is set,
`{ "env": "<variable>", "matches": <pattern> }`,
`{ "all": [...] }`,
`{ "any": [...] }` or `{ "not": ... }`,
nested freely.
Naming a rule tests that rule's `when` against the text being looked at now,
whether or not that rule acted.
A rule and a string may share a name.

### Variables

The owner asked at 2026-12-16T21:00:40-05:00 for rules "to be able to mess with env vars as well",
and chose that a variable reaches only its own command,
and that conditions can look at variables.

- A variable is written into the line in front of its command,
  so `git push` becomes `NAME=value git push`,
  and the person and the history see it.
- After `sudo` it goes behind `sudo` and its options,
  as in `sudo COLUMNS=0 pacman -Syu`,
  because `sudo` dropped a variable written in front of it when this was tried here.
- The value is quoted for the shell the line runs in.
- A variable the person typed for that command stays as typed.
- Removing one writes `env --unset=NAME` in front of the command.
  That works for programs,
  and fails for aliases,
  functions and shell builtins,
  which `env` cannot start.
- A condition looks at the variables written in front of the command first,
  then at the exported ones.
  A shell variable that is not exported is not seen.
- Two parallel rules that give one variable different values change the same text.
- `env` in a rule with `"on": "line"` is a mistake in the rule,
  because a line is not one command.

### A group

`{ "sequence": [...] }` and `{ "parallel": [...] }` hold rules and groups,
nested freely.
In a sequence,
each rule sees the text the one before it left.
In a parallel group,
every member sees the text the group started with,
and their changes are merged.
Each rule takes one turn for each submitted line,
in which it looks at every command,
so rules cannot undo each other forever.
Where one command contains another,
the same piece of text is changed once.
When members of a parallel group make different changes to overlapping text,
they clash.
If every one of them holds,
each way to put changes together without a clash becomes a line of the question.
Rules that come later in a sequence are applied to each of these lines.
If one of them does not hold,
a warning names the rules,
none of the changes of the group is made,
and the line is held.

## What a rule sees

- The text of a command starts at its command name,
  after any `NAME=value` in front of it,
  and ends before any redirection,
  so `^git` matches `FOO=1 git push`.
  The fish grammar does not mark either,
  so the program removes them itself.
- Commands inside `$(...)`,
  loops and conditions count as commands too.
  Text in a here-document or a quoted string is not a command,
  unless a shell runs it:
  the text of `bash -c` and of `eval` with one argument is read as a line of its own,
  and a changed one is written back with new quotes.
- Nothing is expanded:
  aliases,
  variables and `!!` are seen as typed.
  A wrapper such as `sudo` or `time` is the command,
  so `^codex` does not match `sudo codex`.
- When the grammar reports an error,
  the commands it still found are used.
  Only when it found none do rules for commands see the whole line.
  The line is given to the grammar with a final newline,
  without which the fish grammar always reports an error.
- In bash and zsh an unfinished command is submitted line by line.
  Each check is given all its lines so far,
  looks only at commands that reach into the new line,
  and can change only the new line.
  Only the hook knows which lines the shell has taken,
  so it says how many there are.
  A pasted command of several lines has none and is checked whole.
- In fish an Enter that only adds a line to an unfinished command is not checked.
  The finished command is checked once,
  whole.
- A line brought back with Up arrow is checked like a typed one.
- An answer typed at a prompt of `read`,
  `read -e` or `vared` is never checked.

### Undefined

Using fish abbreviations,
or search recall such as Ctrl+R,
together with this tool is a user error,
and what happens is undefined.
In the prototypes a rule did not see what an abbreviation expanded to,
and Enter inside a Ctrl+R search skipped the rules in zsh and fish.

## Skipping

`BEFORE_ENTER=off git push -f` skips the rules for that command.
Rules about the whole line are then skipped as well.
Rules for the other commands on the line still act.
Exporting `BEFORE_ENTER=off` turns the tool off for that shell.

## What the person sees

- Warnings print above the prompt,
  each with the name of its rule.
- A rewritten line replaces the typed one before it runs,
  and history keeps the rewritten one.
  The typed line is printed above it,
  so both can be seen,
  whether the rewritten line runs at once or is held.
  The owner (2026-12-16T22:47:26-05:00):
  "the best result is both the original line and the rewritten line are displayed."
  When it runs without a question,
  the names of the rules that changed it and have no `warn` stand behind the typed line in parentheses.
  bash takes the line off the screen before it calls a hook,
  so there the program draws the prompt and the line above its question and takes both away with it
  ([issue 7212](https://github.com/Aquaticats/Monochromatic/issues/7212)).
- A rule with `notify` also posts a desktop notification through `package/desktop-notification/core-rust`,
  from a second process of the program,
  and the check does not wait for it.
  Without a desktop,
  the printed warning is all there is,
  and the reason is written into the program's state folder.
- If any rule that acted holds,
  or parallel rules clash,
  the person is asked.

### The question

The program asks on the terminal itself and keeps it until the person has decided.
The shell then gets one answer and has nothing to remember.

```text
$ claude --yolo
  before-enter: rule "claude-yolo": this skips every permission check
> 1  claude --dangerously-skip-permissions
  0  claude --yolo                             as you typed it
  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

- The changed lines count from 1 and stand first,
  and the first of them is marked.
  The line as it was typed is always 0 and stands last.
  When no rule changed anything it is the only one.
- Enter runs the marked line and a number runs its line.
- Tab puts the marked line back at the prompt.
  What is typed there is checked again.
- Esc and Ctrl+C drop the line.
- Each key counts in every encoding a terminal may use for it.
  With the [Kitty keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/) Esc is `ESC [ 27 u`,
  and some shells and terminals leave that on while the question stands.
- Every key counts as soon as the question stands.
  What was typed before that is thrown away,
  and the question says so.
  A pasted text is no answer:
  the terminal marks it,
  so this needs no waiting either.
  Only Escape takes a moment (0.05 seconds),
  because the arrow keys begin with the same byte.
- Long lines and messages are wrapped.
  When not everything fits,
  the marked line always stays visible,
  each line shows the rows in which it differs,
  and the last row says how many lines are hidden.
- Characters that cannot be seen or that a terminal obeys are shown by name.
- The question disappears afterwards,
  and the chosen line stands at the prompt as if it had been typed.
  Only the `afterwards` of the rules behind that line is printed then.

What a reviewer found in the first version of it is in
[what the review of the question found](../../package/before-enter/cli/doc/what-the-review-of-the-question-found.md).

## When something is wrong

- A file that is not valid `.jsonc` is off as a whole.
- A mistake in one rule turns off that rule and every rule that names it.
  Such mistakes are an unknown key,
  an unknown rule or string name,
  names that form a circle,
  a pattern that does not compile,
  and a name already taken,
  where the first one read keeps it.
- When several keys of one rule are wrong,
  the first one found is reported,
  and the next one after it is mended.
- Everything else still works.
- Each mistake is reported once for each shell,
  with its file and the rule or string it is in,
  and again when a file changes.
  Only a file that is not valid `.jsonc` is reported with a line,
  because nothing in it has a name yet.
  The owner:
  "Mistakes don't really need line number and column to get found,
  I believe?"
  A joined pattern is reported with its joined text.
- A missing program is reported once for each shell.
- In all these cases,
  and when the program fails,
  the line runs as typed.

## The program

- Package `package/before-enter/cli`,
  crate `monochromatic-before-enter`,
  program `before-enter`.
- Libraries:
  `regex`,
  `monochromatic-jsonc-edit`,
  `tree-sitter`,
  `tree-sitter-bash`,
  `tree-sitter-zsh`,
  `tree-sitter-fish`,
  `clap` as in the sibling tools,
  and `portable-pty` for tests.
- `before-enter init bash|zsh|fish` prints the hook for the shell's start file.
- `before-enter check --shell=<shell>` is what the hook runs:
  the text on standard input,
  and on standard output one line with `run`,
  `edit` or `drop` and how many lines of messages follow,
  then the messages,
  then the text to use.
  With `--ask` it asks on the terminal when a line is held.
  Without it nobody can be asked,
  and the line runs as it was typed,
  after its messages.
  The messages are part of the answer because zsh and fish draw over anything
  that is printed while their line editor is active,
  so only the hook can show them in the right place.
  An answer that lacks any of it counts as none.
  Any exit code but 0 means the line runs as typed.
  Before it asks,
  the program prints a line with `ask`:
  when it ends after that without an answer,
  for whatever reason,
  the line stays at the prompt.
- `before-enter explain --shell=<shell>` reads a line the same way and prints which rules matched,
  their joined patterns,
  and what each did,
  without running anything.
  It lists every mistake in the rule files each time,
  because a rule that seems dead is the usual reason to ask.
- `before-enter info` prints the rule folder,
  how many rules there are,
  and for each rule file its path,
  how many rules and named strings it has and their names,
  and its mistakes.
  It answers while the folder is missing or the program is switched off,
  because these are reasons why no rule acts.
  It leaves out what `ls` tells,
  such as the size of a file and the time of its last change.
  `--help` names the folder and this command.
  The owner asked:
  "before-enter should show where its config file is and its metadata.",
  and explained:
  "By "metadata" I meant the path and whatever users can't find through standard file or ls calls,
  like how many rules are there."
  Neither rules nor mistakes have line numbers:
  "No line numbers too,
  that's too magical."
- It starts once for each submitted line and leaves nothing running.
  What that costs is in the package's `README.md`,
  section "What it costs".
- It never stores or sends what was typed.
- Files are read in the byte order of their names,
  directly in the folder,
  and names starting with a dot are passed over.

## The hooks

- Loading a hook again in the same shell,
  as `source ~/.bashrc` does,
  changes nothing.
- zsh replaces the `accept-line` widget and then calls the one it replaced.
  It acts only while a command is being typed,
  which zsh's `CONTEXT` says.
- bash binds Enter and Ctrl+J to a readline macro that runs the check and then a second key sequence,
  which the hook sets to accept the line or to keep it.
  `PROMPT_COMMAND` marks that a prompt is showing and `PS0` clears the mark,
  beside whatever the person already has there.
- None of them remembers a line.
  Until the question came to the program,
  each hook kept the held text and compared it at the next Enter,
  and most faults that were found in the hooks came from that.
- fish binds Enter and Ctrl+J in its modes for inserting,
  for commands and for replacing.
  With vi keys its own binding also goes back to inserting,
  and the hook does the same when the line runs or is dropped.
  It puts itself in front of Enter at the start and once more at the first prompt,
  because fish runs `fish_user_key_bindings` only then.
  Messages about a line that runs are printed at its `fish_preexec` event,
  because a repaint at Enter would mix up lines that were typed ahead.
- Other ways to submit a line,
  such as Ctrl+O in bash or Enter in its vi mode for replacing,
  are not covered.
  That is acceptable for a nudge.

## How it will be proven

Tests drive real bash,
zsh and fish through a pseudo-terminal with a disposable home,
and count files a command created rather than reading the screen.
They cover:
a line runs exactly once,
a held line does not run before it is confirmed,
each answer to the question does what it says,
keys typed ahead answer nothing,
parallel rules that clash offer each result or hold the line,
a rewritten line replaces the typed one,
history holds one copy,
Up arrow in each shell,
an unfinished command and a here-document,
an answer at a prompt,
Ctrl+C while a check runs never runs the line,
a broken file,
a missing program and a failing program all let the line run,
and the skip variable.
The owner's hand-written `codex` functions were removed on 2026-12-17,
after the owner had tried the rule ("I just tested it and it's good").

## Installed rules and the migration, 2026-12-27T03:41:51-05:00

[The decision](../decision/javascript-style-rewrite-templates.md) supersedes the proposal in `8ab1df206a8`.
In the folder reported by `before-enter info`,
13 of 14 `rewrite.with` values used captures and all 13 used braced names.
The new binary read all 17 rules in 12 files,
and `before-enter explain --shell=bash` changed `sudo hx notes.txt` to `sudo helix notes.txt`.

There is a reason to keep [named strings](#a-string) separate.
With a saved string `word` containing `fixed` and a capture `word` matching `data`,
`{ "concat": ["echo ", { "string": "word" }, " ${word} $${word}"] }` in `rewrite.with`
gave `echo fixed data ${word}` in `before-enter explain --shell=bash`.
The program joins the pieces when it reads the rule,
fills captures for each match and leaves the escaped reference for the shell.
Using `${word}` for both the saved string and the capture would lose that distinction.

## Held-command tests, 2026-12-27T04:54:34-05:00

The [test report](../../package/before-enter/cli/doc/when-the-shell-tests-time-out-after-a-question.md)
covers the adopted change and its regression tests.
Only the test driver waits for a new prompt before checking the command's effects.
