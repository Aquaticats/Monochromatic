# What the gate review found before the first release

Two Claude Sonnet reviewers worked on 2026-12-17,
one on the program against its design and one on the hooks in real bash,
zsh and fish.
They come from the same vendor as the author,
so this was a second pass and not an independent review.
Each finding named here was reproduced before it was believed.

## Fixed

Each of these has a test that fails without the fix,
unless it says otherwise.

In the program:

- An unfinished line such as `git commit -m "a` ended the program,
  because the grammar counted the added line end to the command.
  The line ran unchecked,
  and the system kept a core dump with the typed text in it.
  A panic now unwinds,
  which leaves no core dump (no test).
- Parallel rules clashed when they changed different commands or wrote different variables.
- Variables were written in front of lines that start no command,
  such as `FOO=1`,
  and behind `sudo -e`.
- `export` and `unset` were not found between other commands.
- `explain` listed each mistake in the rule files only once for each shell.
- `explain | head` ended with an error.
- The line was taken apart again for every rule.
  With 300 rules a check now takes 0.25 times as long as before (0.20 to 0.29),
  measured in alternation.

In the hooks:

- Loading a hook a second time left bash and fish unable to run anything.
- bash and zsh checked only the last line of a pasted or recalled command.
- Options of zsh such as `posixidentifiers` and `ksharrays` switched a hold or all checks off.
- An answer with missing parts was run as a command.
- bash lost `$_`.
- A held line was still remembered after Ctrl+C in bash and fish.
- In fish,
  Enter in the completion menu ran a rewritten line,
  and lines typed ahead became one command
  ([why](../../../../doc/troubleshooting/fish-runs-lines-typed-ahead-as-one-command-after-a-repaint-in-a-key-binding.md)).
- `bash -c` printed warnings about keys.
- A rewritten line of 100,000 characters took more than ten seconds in bash and zsh.
  It is now as fast as a short one to the eye (no test).

Afterwards the second reviewer's scripts ran again on the new hooks,
with 26 bash options,
the zsh options,
vi keys,
nested shells,
signals and broken answers,
and each case behaved like a shell with default options.

## Left alone

Nobody has met these,
and in each of them the line still runs as it was typed or is checked a little less well:

- a byte-order mark at the start of a rule file gets a misleading message;
- a key written twice in one rule silently counts the second time;
- a typing mistake in `sequence` or `parallel` is reported,
  and the rules inside are off;
- `env -iu NAME` and other joined options of `env` are not understood by conditions;
- thousands of nested brackets end the program,
  and thousands of `$` in a row keep zsh's grammar busy until Ctrl+C;
- a `PROMPT_COMMAND` that is exported as plain text prints an error in a bash that does not load the hook;
- the text of a history reference that bash could not resolve is sent along with the next line.
