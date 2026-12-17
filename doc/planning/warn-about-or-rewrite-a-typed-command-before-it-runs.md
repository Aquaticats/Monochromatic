# before-enter: warn about or rewrite a typed command before it runs

`before-enter` matches the command line a person just typed in bash,
fish or zsh against rules in `.jsonc` files,
then warns about it,
rewrites it,
or both.

## Status

Design written 2026-12-16T20:19:38-05:00.
Nothing is built,
and the owner has not yet confirmed a shared understanding.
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

Put to the owner and not objected to:
one small Rust program does the matching,
`monochromatic-jsonc-edit` reads the rule files,
it works in interactive shells only,
each shell gets a thin hook printed by the program (an exception to the rule against shell scripts),
and the hand-written `codex` warning becomes the first rule.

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
      // A rule with no "warn" and no "rewrite" only gives a condition a name.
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
      "when": { "all": ["^codex\\b", { "not": { "rule": "codex-without-shared-server" } }] },
      "warn": "Codex started without --no-daemon. A shared server restart can leave follow-ups queued.",
    },
  ],
}
```

```jsonc
// ~/.config/monochromatic-dev/before-enter/git.jsonc
{
  "rules": [
    {
      "name": "force-with-lease",
      "when": "^git push\\b",
      "rewrite": { "replace": "\\s(?:-f|--force)(\\s|$)", "with": " --force-with-lease$1" },
      "warn": "Rewrote --force to --force-with-lease.",
    },
    {
      "parallel": [
        { "name": "pipe-to-shell", "on": "line", "when": "\\bcurl\\b.*\\|\\s*(?:ba|z|fi)?sh\\b", "warn": "This runs a download unread.", "hold": true },
        { "name": "npm-to-pnpm", "when": "^npm\\b", "rewrite": { "replace": "^npm\\b", "with": "pnpm" } },
      ],
    },
  ],
}
```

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
An unknown name,
or strings that name each other in a circle,
is an error in the file.
An error in a joined pattern is reported at the rule that uses it,
with the joined text.

### A rule

- `name`:
  required and unique across all files.
- `when`:
  a condition.
- `on`:
  `"command"` (the default) or `"line"`.
- `warn`:
  text to print.
- `rewrite`:
  `replace` is a pattern and `with` is its replacement,
  with `$1` and `${name}` for captured text.
  Every match of `replace` in the text the rule sees is replaced.
  A rule whose `replace` matches nothing changes nothing,
  prints no warning,
  and holds nothing.
- `hold`:
  `true` keeps the line for a second Enter.
  The default is `false`.

### A condition

A pattern,
`{ "rule": "<name>" }`,
`{ "all": [...] }`,
`{ "any": [...] }` or `{ "not": ... }`,
nested freely.
Naming a rule tests that rule's `when` against the text being looked at now,
whether or not that rule acted.
Rules that name each other in a circle are an error in the file.

### A group

`{ "sequence": [...] }` and `{ "parallel": [...] }` hold rules and groups,
nested freely.
In a sequence,
each rule sees the text the one before it left.
In a parallel group,
every member sees the text the group started with,
and their changes are merged.
Each rule is tried once for each line,
so rules cannot undo each other forever.
When two members of a parallel group change the same text,
a warning names both,
the line is held whatever the rules say about `hold`,
and the result is undefined:
the program must not crash,
and promises nothing else about the text.
The hold shows the person that text before a second Enter runs it.

## What a rule sees

- The text of a command starts at its command name,
  after any `NAME=value` in front of it,
  so `^git` matches `FOO=1 git push`.
  Commands inside `$(...)` count as commands too.
- Nothing is expanded:
  aliases,
  variables and `!!` are seen as typed.
  A wrapper such as `sudo` is the command,
  so `^codex` does not match `sudo codex`.
- When the grammar reports an error,
  rules for commands see the whole line instead.
- In bash and zsh each line of an unfinished multi-line command is checked by itself when it is submitted.
  fish hands over the whole text,
  as all three do for a paste.

## Skipping

`BEFORE_ENTER=off git push -f` skips the rules for that command,
and the rules about the whole line,
which would touch it.
Other commands on the line are still checked.
Exporting `BEFORE_ENTER=off` turns the tool off for that shell.

## What the person sees

- Warnings print above the prompt,
  each with the name of its rule.
- A rewritten line replaces the typed one before it runs,
  and history keeps the rewritten one.
- If any rule that acted holds,
  or two parallel rules changed the same text,
  the line stays.
  Enter on the unchanged line runs it without checking again;
  an edited line is checked again.

## When something is wrong

- A broken file is reported once for each shell,
  with its name and line,
  and again when the file changes.
  Its rules are off,
  and the other files still work.
  A rule elsewhere that names one of them is off too,
  and the notice says so.
- A missing program is reported once for each shell.
- In both cases,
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
  the line on standard input,
  the line to use on standard output,
  warnings on standard error.
- `before-enter explain --shell=<shell>` reads a line the same way and prints which rules matched,
  their joined patterns,
  and what each did,
  without running anything.
- It starts once for each submitted line and leaves nothing running.
  Its own cost is unmeasured;
  starting any program costs about 1 ms here.
- It never stores or sends what was typed.

## The hooks

- zsh replaces the `accept-line` widget and then calls the one it replaced.
- bash binds Enter and Ctrl+J to a readline macro that runs the check and then a second key sequence,
  which the check sets to accept the line or to keep it.
- fish binds Enter in its insert and default modes.
- Other ways to submit a line,
  such as Ctrl+O in bash,
  are not covered.
  That is acceptable for a nudge.

## How it will be proven

Tests drive real bash,
zsh and fish through a pseudo-terminal with a disposable home,
and count files a command created rather than reading the screen.
They cover:
a line runs exactly once,
a held line does not run,
a clash between parallel rules holds the line,
a rewritten line replaces the typed one,
history holds one copy,
a broken file,
a missing program and a failing program all let the line run,
and the skip variable.
The owner's hand-written `codex` functions are removed only after the rule has replaced them in daily use.
