# A bash prompt to replace Starship

State on 2026-12-20T08:45:00-05:00:
a proposal with nothing accepted.
No program was installed and no configuration was changed.
A Claude Code session gathered the evidence for the owner;
no second reviewer checked it.

## What the owner requires

Each requirement is in the owner's words from the conversation of 2026-12-20.

- Asynchronous rendering:
  "A prompt should be (almost) completely async,
  even if displayed weirdly."
  And:
  "It's fine if the display is very broken - I know there has to be some sacrifices
  and I'm willing to sacrifice that for async."
- A masked account in place of the Google Cloud email address:
  "show my email masked?
  (only the length,
  first char,
  last char)".
  And:
  "Length of email needs to be preserved."
- No script to get that mask:
  "So we need to write our own turing complete lang just to mask an email.
  That's a no no."
- A segment that does not fit moves as a whole:
  "I would expect a better prompt to be able to intelligently wrap the entire clock."
- bash stays:
  "I'm not moving to fish and I'm not changing anything other than the prompt."
  The owner's later answer on readline narrows the second half.
- A replacement for readline is allowed,
  and segments are independent of each other:
  "Allow replacing readline,
  but each segment needs to be async vs each other and displayed async vs each other too."
- A template may express the mask:
  asked whether it must be a plain setting,
  the owner chose "A template is fine".
- Wrapping a whole segment binds the finished prompt,
  and the layout is to be declared:
  "Finished prompt,
  but surely we can do more declaratively?
  flexbox does this perfectly on web."
  Flexbox is the inspiration,
  not the model to copy:
  "I was saying flexbox only as an inspiration..."
- `before-enter` keeps working in full under a replaced readline:
  the owner chose "In full",
  which covers rewriting,
  warning,
  asking and refusing.
- Nothing ready-made is expected to fit:
  "We've seen enough and we can conclude there's no such thing ready-made."

The owner's reasons for leaving Starship,
chosen in a question on the same day:
clutter or wrapping,
the email address showing in screenshots,
speed or lag,
and past breakage.

## What was measured

All in the `Monochromatic` checkout,
41,834 tracked files,
with Starship 1.28.0 and runs interleaved.

- Starship renders the whole prompt in 0.078 to 0.098 s across the batches,
  and the hook an interactive bash runs before each prompt takes 0.088 to 0.092 s.
- The check `before-enter` makes when Enter is pressed takes 0.004 to 0.008 s,
  so the wait before a prompt is the prompt's own.
- Git's own `git-prompt.sh` with its dirty,
  stash,
  untracked and upstream flags takes 0.68 to 0.83 s through the `git` first on `PATH`,
  the git-policy wrapper,
  and 0.16 s through `/usr/bin/git`.
- One Starship run took 0.52 s and showed `[$]` while files were deleted and modified.
  Starship stops its scan of the working tree at `command_timeout`,
  500 ms by default,
  and then shows no status and no warning:
  [the troubleshooting record](../troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md).
  A repository of 40,000 files showed the same with the limit set to 5 ms.
  Why that one scan passed 500 ms is not known:
  it overlapped a search of the whole checkout,
  and three later runs with that search running again took 0.09 to 0.12 s.
- The clock that wraps by one character is Starship's own fill:
  [the troubleshooting record](../troubleshooting/starship-fill-prints-its-symbol-with-no-column-left-and-wraps-an-exact-fit-line.md).
- Starship's bash integration sets `PS1` from `starship prompt` before every prompt,
  so bash waits for the whole render.
  Upstream issues 301,
  "Fetch git status asynchronously",
  and 1617,
  "Starship takes over 50 seconds to load with some git repos",
  were open on that day.
- The `gcloud` module can alias a region or a project and cannot change the account.
  A `custom` module whose `command` is a bash script printed the mask at the same length and the same speed;
  the owner rejected a script for this.

## Candidates against the requirements

None of these was run except Starship.
The claims about the others come from their documentation on 2026-12-20.

- **Starship.**
  It renders synchronously,
  masks only through a script,
  and has nothing that moves a segment which does not fit.
- **Flyline.**
  Its prompt widgets run in the background and show their previous output meanwhile.
  It replaces readline,
  which the owner now allows.
- **Tide,
  Oh My Posh streaming,
  `fish-async-prompt` and powerlevel10k.**
  Each needs fish or zsh,
  and the owner keeps bash.
  Oh My Posh's documentation says of streaming:
  "For any other shell,
  the setting has no effect".
- **Oh My Posh in bash.**
  Its templates carry string functions,
  a regular-expression replace among them,
  its `gcp` segment exposes the account,
  and a right-aligned block takes `overflow` with `break` or `hide`.
  In bash it renders synchronously.
- **Starship's own streaming.**
  Upstream pull request 7772,
  open on that day,
  adds `starship prompt --stream`.
  Its closed predecessor 7708 says:
  "Bash streaming requires ble.sh 4.0 or later.
  Without ble.sh,
  Starship renders the completed prompt synchronously."
- **A prompt program of this repository's own.**
  Not designed.

## What is not known

- Whether plain bash,
  with readline kept,
  can show a prompt at once and repaint its first line when a background render finishes.
  The idea rests on the prompt having two lines:
  readline owns the second,
  and a background process writes the first with the cursor saved and restored.
- Whether Oh My Posh's `overflow` works for a right-aligned block in bash,
  what its render costs in this checkout,
  and whether one template line gives the mask at the same length.
- Why one Starship scan passed 500 ms.

## What is chosen

- **The line editor is readline as bash ships it,
  with a repaint of our own.**
  The owner chose it on 2026-12-20 over a patched Flyline and over testing both in OdyTTY first
  ([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  section `Which line editor the prompt is built on`).
  The evidence behind it:
  [the repaint prototype](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md),
  [the `before-enter` test under Flyline](bash-prompt-to-replace-starship-evidence/before-enter-in-full-under-flyline-2026-12-20.md),
  and [the vet report](../audit/tech-a-line-editor-for-bash-that-lets-the-segmen-vet-2026-12-20.md) with its two evidence files.

## What is still to choose

A program of our own is to be designed,
and its dependencies come first.
None of these is chosen,
and the candidates named are unvetted:

- Which segments the first version shows.
- The language of the program.
  This repository's other program on the shell's hot path,
  `before-enter`,
  is the precedent to read.
- How a segment gets its value:
  reading Git in process or through `git`,
  reading the Google Cloud configuration file,
  asking a tool for its version.
- How the layout is declared and computed:
  rules of our own,
  or a layout library.
- How a value is transformed,
  the mask among them:
  a plain setting,
  or a template.
- The configuration's format and its parser.
- Whether one process serves one prompt or one helper stays with a shell.
- How the width of text is counted.
- How it hooks into bash,
  beside `before-enter`'s own hooks.
- How it is tested against a terminal's screen,
  and whether it is run in OdyTTY before it is trusted there.
- Where the package lives and how it is installed.

## Next step

Read `before-enter` as the precedent,
then put the dependencies to the owner,
one question each.
Open work is in [the handover](../handover/bash-prompt-to-replace-starship.md).
