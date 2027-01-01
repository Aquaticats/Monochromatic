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
- **A key that a slow connection cuts right behind its first byte** drops the line,
  because that byte alone is Esc.
  A longer wait would hold up everyone who presses Esc.
  Cut anywhere else the key is put together again or ignored.
- **A background job that prints while the question is open** writes across it.
  The line that runs is the right one,
  any key draws the question again,
  and the shells' own prompts behave the same way.
- **Rules that clash in a chain** double the number of lines with each group:
  12 groups in a row gave 4096 lines and took 2.3 seconds.
  It takes that many groups whose rules all hold and all change the same text,
  and Ctrl+C works during the wait.
- **A pasted block that does not fit into the window together with the question**,
  with the cursor in its first line in fish,
  leaves rows of the question behind.
  All commands run as they should.
- **The end of a block can be covered in fish** when the cursor is further up.
  fish draws the lines inside `for` or `if` four columns further in,
  which is not counted,
  and that matters only for a line that just fits into a row.
  The same happens when the terminal takes longer than 0.2 seconds to say where the cursor is.
  All commands run as they should.
- **Without marks for pasted texts** (`set enable-bracketed-paste off` in bash),
  a pasted text counts as keys,
  as it does at the prompt itself.
- **`kill -INT` sent to fish itself** while the question is open does not drop the line.
  It takes another program to do that.
- **Esc at the second prompt** of an unfinished command drops only the new line.
  The shell has taken the earlier ones already,
  and Ctrl+C drops them.

## Found in `0.1.0-alpha.5` and `0.1.0-alpha.6`

A second Claude Sonnet reviewer checked the list of fixed faults in real shells,
where all of them held,
and then the new way of reading keys.
These are fixed and have tests that fail with `0.1.0-alpha.6`,
unless it says otherwise:

- A long text that a tool pasted right behind Enter lost its first part,
  with the mark for pasted texts,
  to the keys typed ahead.
  The rest counted as keys:
  it answered the question,
  and up to 1217 of its lines ran.
- A key such as Ctrl+Down sends `ESC [1;5B`.
  When a slow connection cut it behind `ESC [`,
  the 1 ran the first line.
- The character of Ctrl+C inside a pasted text dropped the line,
  and the shell ran the rest of the text.
- A signal that only interrupted the waiting for a key (`SIGSEGV` from outside) ran the held line.
  The question now goes on.
  After any other failure while it is open the line goes back to the prompt (no test).
- With vi keys,
  dropping a line from the mode for commands left that mode on in all three shells.
- A binding for Enter in `fish_user_key_bindings` took the place of the hook,
  and nothing was checked.
- A note that was too long for its row ended without a sign that something was missing.

## Found in use in `0.1.0-alpha.7`

The owner could not leave a question with Esc or Ctrl+C in bash.
The terminal was OdyTTY with `shell_key_enhancement = on`.
Its start file for bash turns on the Kitty keyboard protocol while the prompt is shown,
and the question is asked before that is turned off again.
Esc then arrives as `ESC [ 27 u` and Ctrl+C as `ESC [ 99 ; 5 u`,
which the question took for keys it does not know.
Enter,
Tab,
the arrows and the digits went on working,
because this mode leaves them as they were.

Neither review and no test had found it:
the tests pressed every key only in the classic encoding.
They now press Esc,
Ctrl+C,
the arrow down and Enter on the number pad in the newer ones as well,
in all three shells.

Real key presses in OdyTTY 0.17.5,
in an invisible window of `monochromatic-nested-wayland-session`,
showed the same.
With `0.1.0-alpha.7` Esc,
Ctrl+C and Enter on the number pad did nothing in bash and zsh,
and the next Enter ran the marked line.
With the correction each of them did what it should.
fish was never affected,
because it turns the encoding off while the program runs.

## Not covered

The reviewers had no tmux and no real terminal window,
so these are untested:
resizing with the question at the bottom,
slow connections,
the Linux console,
and how wide characters line up.
