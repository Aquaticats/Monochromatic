# What the review of the question found

A Claude Sonnet reviewer tried on 2026-12-17 to break the question about held lines,
in real bash,
zsh and fish on a pseudo-terminal.
The reviewer comes from the same vendor as the author,
so this was a second pass and not an independent review.
The program under test was the one released as `0.1.0-alpha.3`.

## Fixed

Each of these has a test.

- In fish with vi keys,
  Enter in the mode for commands left that mode on.
  The next command was read as keys that move and delete:
  `mark second-b` ran as `rk second-b`.
- A signal that the hooks did not know (`SIGQUIT`,
  `SIGABRT`,
  `SIGUSR1`,
  `SIGALRM`) ended the program and ran the held line.
  After any signal,
  Ctrl+C did nothing in bash and zsh,
  and the rows of the question stayed on the screen.
- Lines and messages were cut at the edge of the window.
  With a change near the end of a long command both lines looked the same.
- On a screen with fewer rows than the question,
  the marked line could be hidden,
  and Enter ran it.
  On a terminal that gives no size nothing was shown at all.
- In fish the question covered the rest of a wrapped command when the cursor was at its start.
- Lines typed ahead were thrown away without a word.
- No-break spaces,
  soft hyphens and other characters that cannot be seen were not named.
- Enter on the number pad did nothing.

While these were fixed,
two more ways past the hooks turned up.
fish also runs a line from its vi mode for replacing,
which is covered now.
bash does so too,
and there `rl_vi_replace` in readline's `vi_mode.c` sets Enter itself,
so no hook can see it.

## Left as it is

- **A second Enter shortly after the first one** answers the question,
  and for a rule that only holds it runs the very line the rule asked about.
  `0.1.0-alpha.5` let Enter count only after 0.7 seconds.
  The owner took that back the same day:
  a person who is sure should not have to wait.
- **An arrow key whose parts come 80 milliseconds apart** drops the line.
  Only a slow connection takes a key apart like that,
  and a longer wait would hold up everyone who presses Esc.
- **A background job that prints while the question is open** writes across it.
  The line that runs is the right one,
  any key draws the question again,
  and the shells' own prompts behave the same way.
- **Rules that clash in a chain** double the number of lines with each group:
  12 groups in a row gave 4096 lines and took 2.3 seconds.
  It takes that many groups whose rules all hold and all change the same text,
  and Ctrl+C works during the wait.
- **A pasted block that is taller than the window**,
  with the cursor in its first line in fish,
  leaves rows of the question behind.
  All commands run as they should.
- **`kill -INT` sent to fish itself** while the question is open does not drop the line.
  It takes another program to do that.
- **Esc at the second prompt** of an unfinished command drops only the new line.
  The shell has taken the earlier ones already,
  and Ctrl+C drops them.

## Not covered

The reviewer had no tmux and no real terminal window,
so these are untested:
resizing with the question at the bottom,
slow connections,
the Linux console,
and how wide characters line up.
