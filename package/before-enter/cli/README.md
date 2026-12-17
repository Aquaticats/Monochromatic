# before-enter

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Checks a command line typed in a shell against rule files before it runs:
it can warn, hold the line for a second Enter, or rewrite it.
This round ships the program, the rule-file reader and the two commands
`check` and `explain`;
the shell hooks that call them are a later round.

## Commands

`before-enter check --shell=<shell>` reads one typed line and the hand-over
state from standard input and prints a line to put back, or the warning.
`before-enter explain --shell=<shell>` prints which rules matched and what
they would do.
See `--help` for the input shape and exit codes.
