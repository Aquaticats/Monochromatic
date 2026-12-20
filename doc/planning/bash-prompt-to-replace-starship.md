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
- The first version shows the folder and Git branch,
  Git status,
  the masked Google Cloud account with its region,
  a clock,
  the prompt character,
  the last command's duration,
  a tool's version and a shell marker:
  the owner chose every segment offered.
- It supports more shells than bash:
  "Also support fish,
  zsh,
  pwsh."
  PowerShell means Windows as well as Linux:
  the owner chose "Windows too".
- A value is transformed with regular expressions:
  "Support `regex`,
  like before-enter does."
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

- **Git status is read by running `git`.**
  The program starts `git status --porcelain=v2 --branch --show-stash` as a child process,
  with optional locks off,
  and parses what it prints.
  The owner chose it on 2026-12-20 over `gix` and `git2`
  ([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  section `How the program reads Git status, and where PowerShell runs`).
  The evidence behind it:
  [the vet report](../audit/tech-a-way-for-a-rust-program-to-read-the-status-vet-2026-12-20.md) with its two evidence files.

## What is adopted from precedent

Rule `EPR` of `AGENTS.md` says to adopt the answers of a precedent this repository runs.
`before-enter` is that precedent,
read in [the precedent record](bash-prompt-to-replace-starship-evidence/before-enter-as-the-precedent-for-a-program-on-the-shells-hot-path-2026-12-20.md).
These are adopted without a question to the owner,
who may veto any of them:

- The program is written in Rust,
  with the release profile `before-enter` uses for a short start.
- Its configuration is `.jsonc` under `${XDG_CONFIG_HOME:-~/.config}/monochromatic-dev/`,
  parsed with this repository's `monochromatic-jsonc-edit` and `serde`.
- Nothing stays running between prompts:
  what a prompt starts ends with that prompt.
- The width of text is counted with `unicode-width`.
- The layout is computed by code of our own from rules the configuration declares,
  with no layout library.
- It is tested against real bash sessions through a pseudo-terminal with `portable-pty`,
  and checked by hand in OdyTTY before it is trusted there.
- The package lives under `package/` with a `cli` crate,
  is built by Pants tasks like its sibling,
  and reaches `PATH` through the same launcher.

## What each shell's prototype showed

Each ran in a container under `tmux`,
and none in OdyTTY.

- bash with readline has no way to draw its prompt again,
  so a process of our own paints rows the prompt reserves
  ([the bash record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md)).
  Segments arriving while the user typed and history search came out right.
  Clear screen,
  a completion listing,
  a wrapped typed line and a command of several lines left the first line wrong until the next prompt.
- zsh draws its whole prompt again with `zle reset-prompt`,
  reached from a `zle -F` descriptor handler or a guarded signal trap
  ([the zsh record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-zsh-2026-12-20.md)).
  Clear screen,
  a completion listing,
  history search and a wrapped typed line came out right,
  and a whole segment moved to a row of its own with no row reserved.
  The first line was not drawn again while a command of several lines was being typed.
  A trap without its guard printed an error into a command's output.
- fish draws its prompt again with `commandline --function repaint`,
  reached from a signal handler or a handler for a job's exit
  ([the fish record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-fish-2026-12-20.md)).
  The cases that came out right in zsh came out right,
  and a command of several lines with them.
  fish cuts a prompt line wider than the window from the left.
- In every shell tried,
  a result that arrives after Enter is painted into the next prompt unless the work a prompt started is ended at Enter,
  and no shell ends that work unasked.
  In fish a handler at `fish_preexec` that ended the jobs made it hold;
  bash and zsh were not run with one.
- In every shell tried,
  a single segment wider than the window cannot be shown whole.

## What is still to choose

None of these is chosen,
and the candidates named are unvetted:

- How the segments beside Git status get their values:
  reading the Google Cloud configuration file,
  asking a tool for its version,
  noting when a command starts.
  `before-enter` has no answer here.
- How an operation in progress is found,
  which the chosen `git status` call does not print.
- How PowerShell lets a prompt be repainted,
  on Linux and on Windows,
  and what Windows changes:
  the build,
  starting and ending processes,
  and the terminal.
- What a segment wider than the window shows.
- The form of a regular-expression rule in the configuration.
  One pattern of the engine `before-enter` uses keeps a length:
  `(?P<f>^.)?(?P<m>.)(?P<l>.$)?` with the replacement `${f}*${l}`,
  applied to every match,
  turned a text of 33 characters into its first character,
  31 `*` and its last character,
  and `a@b` into `a*b`
  (run with ripgrep 16.0.0 on 2026-12-20).
  A text shorter than three characters comes out differently:
  `ab` became `a*`.
  An earlier line of this record said such a rewrite cannot keep a length;
  that was wrong.
- How it hooks into each shell beside `before-enter`,
  whose variables,
  bindings,
  `PROMPT_COMMAND` and `PS0` uses the precedent record lists.
- The name of the program and of its package.

## Next step

Read the PowerShell prototype when it ends,
and put what is still to choose to the owner,
one question each.
Open work is in [the handover](../handover/bash-prompt-to-replace-starship.md).
