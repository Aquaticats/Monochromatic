# before-enter

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Checks a command line typed in a shell against rule files before it runs:
it can warn,
hold the line for a second Enter,
or rewrite it.
This round ships the program,
the rule-file reader and the two commands `check` and `explain`;
the shell hooks that call them are a later round.

## Commands

`before-enter check --shell=<shell>` reads one typed line and the hand-over
state from standard input and prints a line to put back,
or the warning.
`before-enter explain --shell=<shell>` prints which rules matched and what they would do.
See `--help` for the input shape and exit codes.

## For the hook round

### Input and output

`check` and `explain` read the text to check from standard input.
One trailing LF,
and a CR before it,
is treated as the pipe terminator and stripped;
every other byte is part of the text.
In bash and zsh an unfinished command is sent as all its lines so far,
joined by LF,
with the newest line last.
The check looks only at commands whose syntax node reaches into that newest line,
and keeps only edits at or after the start of the newest line,
so earlier lines are never changed.
A rule on such a command still sees the whole command text across those earlier lines.
In fish the hook sends the finished command once,
whole,
and `check` evaluates the whole input as one line.

Output is a status line `run` or `hold`,
then the line to use followed by LF.
Warnings go to standard error,
each naming its rule.
Any non-zero exit means the hook must run the typed line unchanged.

### Remembered mistakes

Each shell has a state file at `${XDG_STATE_HOME:-$HOME/.local/state}/monochromatic-dev/before-enter/<shell>.state`.
Each line records the rule file path,
the file content hash,
the line,
the column,
and a hash of the message.
The typed line is never stored.
A mistake prints when its record is absent from that shell's state file,
so an unchanged mistake stays silent and a changed file reports its mistakes again.

## Choices where the design left room

- The top-level `rules` list is a sequence.
- A warning prints once per rule for a line even when several commands match that rule,
  while every match of a rewrite is changed.
- When a rule has a `rewrite`,
  it acts only if `replace` matches at least once,
  so its warning,
  hold and environment changes do not happen for an empty match.
- A condition on `env` in a line rule sees only exported variables.
  On a command rule it sees variables written in front of that command first,
  then exported ones;
  a typed value or a typed removal hides an exported variable.
- A variable the person typed in front of a command stays as typed for both setting and removing.
- An empty line has no commands and no rules run.
- Fish here-document bodies and delimiter lines are masked before the fish grammar parses them,
  because that grammar parses their body lines as commands.
- The shell hooks,
  `before-enter init`,
  and the missing-program notice are not part of this round.
