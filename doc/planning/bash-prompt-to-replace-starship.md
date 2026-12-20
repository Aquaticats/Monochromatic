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
- It shows when a rebase,
  merge,
  cherry-pick,
  revert or bisect is in progress:
  the owner chose "Show it".
- One segment wider than the window is cut and the cut marked with `…`,
  and which end is cut is a setting on the segment:
  the owner chose "Cut with an ellipsis".
- A tool's version comes from both kinds of segment,
  built-ins for common tools and a kind the configuration declares:
  the owner chose "Both".
  The declared kind names the files that switch the segment on,
  the command to run and an optional regular expression for its output.
- When a line is too narrow for its segments,
  whole segments flow onto more rows and none is split,
  and the group at the right edge sits at the right edge of the last row:
  the owner chose "Flow whole segments".
- The built-in tool versions are the ones Starship shows in the owner's projects:
  the owner chose "What Starship detects".
- The program and its package are called `async-prompt`.
- It shows,
  each under its condition as Starship does:
  the user name when root or not the usual user and the host name over SSH,
  the number of background jobs,
  and a marker inside a container or a network namespace.
  The owner chose all three offered.
- The configuration names each line's segments in a `start` list and an `end` list:
  the owner chose "Lines with start and end",
  "As drafted".
- A built-in tool version ships as an entry of the declared kind that the owner can read and override,
  with code only where one command cannot give what Starship shows:
  the owner chose "Entries,
  code where needed".
- bash and PowerShell reserve the rows the last prompt in the same folder at the same window width needed,
  kept in a state file:
  the owner chose "Remember per folder".
- Until a slow segment's fresh result arrives,
  it shows its value from the last prompt in the same folder,
  dimmed and with a mark:
  the owner chose "Last value,
  marked old".
- The branch is read from Git's `HEAD` file when the prompt appears:
  "Read HEAD instead."
  In a repository that keeps its references in reftable it waits for the status call's own branch line,
  which replaces what `HEAD` gave wherever the two differ:
  the owner chose "Wait for status".
- The segment for an operation in progress reads Git's marker files in the folder found for `HEAD`,
  with no `git` call of its own:
  the owner chose "Reuse the folder".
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

- On 2026-12-20T12:16:36-05:00,
  in rounds that alternated the two in this checkout,
  `git --no-optional-locks status --porcelain=v2 --branch --show-stash` through the wrapper took 78 to 105 ms,
  and `starship module git_status` of Starship 1.28.0 took 105 to 247 ms.
  The Starship command took 1.24 to 2.35 times as long as `git` in the same round,
  and 1.42 times in the middle round.
  The Starship figure includes its own start and its configuration read,
  so it bounds `gix` from the slow side and does not measure `gix` alone.

### Which Starship modules show in the owner's projects

Run on 2026-12-20 with Starship 1.28.0,
for the built-in tool versions the owner tied to "What Starship detects".
Folders outside this repository are described and not named,
because this repository is public.

How it was run,
in two passes:

- A script walked the home folder five folders deep,
  skipping hidden folders and folders named `temp`,
  `tmp`,
  `node_modules`,
  `target`,
  `dist` and `build`,
  and kept each Git repository whose `origin` names the owner's GitHub account or that has no `origin`.
  For each tracked folder it applied the `detect_files`,
  `detect_extensions` and `detect_folders` lists of `starship print-config --default`,
  entries starting with `!` counted as exclusions,
  and for each module that matched it ran `starship module <name>` in one matching folder.
- A second pass ran `starship timings` in sample folders,
  so a module with no detection list is seen too:
  each repository's root,
  each matching folder of the first pass,
  and up to three folders for each kind of package manifest.
  It also read the origin of every repository the first pass skipped,
  and ran in one plain folder of the owner's that is no repository.

What it found:

- This repository is the owner's,
  and so are two small repositories elsewhere under the home folder,
  which have no `origin`.
  Four more are clones whose `origin` is under another account,
  and were left out.
- In the two small repositories,
  nothing beyond the segments shown everywhere printed text.
- In this repository,
  these printed text in a matching folder,
  with the count of tracked folders that match:
  `bun` in 1 (the root,
  `via 🥟 v1.5.0`),
  `nodejs` in 1247,
  `rust` in 660,
  `python` in 34,
  `kotlin` in 15 (its symbol alone,
  with no version),
  `c` in 10,
  `java` in 7,
  `gradle` in 3,
  `deno` in 1,
  and `terraform` in 1 (the workspace name `default`,
  with no version).
- `package`,
  which has no detection list,
  printed a package's own version in sampled package folders (`is 📦 v0.2.0` in one).
  The first pass could not see it.
- In the owner's plain folder,
  `typst` printed its version.
- `cmake` printed its version only in one of the clones left out.
- These matched and printed nothing:
  `docker_context`,
  and `cpp` and `mise`,
  which Starship has off by default.
- At each repository's root,
  `starship timings` showed text for `directory`,
  `git_branch`,
  `gcloud`,
  `time`,
  `shell` and `character`,
  and for `git_status` where there was something to report.
- The owner's Starship configuration sets nothing for the modules that show only under a condition,
  so Starship's defaults hold:
  `jobs`,
  `battery`,
  `container`,
  `netns`,
  `username`,
  `hostname` and `package` are on,
  and `status`,
  `os`,
  `sudo` and `localip` are off.
  This machine has no battery (`/sys/class/power_supply/` is empty).

What it missed:
folders deeper than five under the home folder,
untracked folders below a repository's root,
folders the second pass did not sample,
modules that show from the environment and not from files (a Python virtual environment is one),
and tools not installed on this machine,
for which Starship prints less or nothing.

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

- **An operation in progress is found from Git's own marker files.**
  One more `git` call beside the status call finds Git's folder,
  and the program checks the files Git keeps there,
  `rebase-merge`,
  `MERGE_HEAD` and the like,
  as `git-prompt.sh` does.
  The owner chose showing it on 2026-12-20
  ([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  section `What is kept from before-enter, and three choices of what the prompt shows`).

- **The program is `async-prompt`.**
  By the shape of its sibling `package/before-enter/cli`,
  that is the package `package/async-prompt/cli`,
  the binary `async-prompt`,
  and the configuration folder `async-prompt` under `monochromatic-dev`.
  The owner chose the name on 2026-12-20
  ([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
  section `How a narrow line is laid out, which tools get a built-in, and the name`).

## What is adopted from precedent

Rule `EPR` of `AGENTS.md` says to adopt the answers of a precedent this repository runs.
`before-enter` is that precedent,
read in [the precedent record](bash-prompt-to-replace-starship-evidence/before-enter-as-the-precedent-for-a-program-on-the-shells-hot-path-2026-12-20.md).
These were adopted without a question to the owner,
who was then shown the list and chose "Keep all" on 2026-12-20
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section `What is kept from before-enter, and three choices of what the prompt shows`):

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

What the wider scope leaves open in these.
`before-enter` hooks bash,
zsh and fish,
and has no PowerShell hook:

- Its configuration folder comes from `XDG_CONFIG_HOME` or `HOME`,
  and it fails when neither is set
  (`package/before-enter/cli/src/reading_rule_files/reading_the_rule_folder.rs`,
  function `config_directory`),
  so where the configuration lives on Windows is not answered.
- Its manifest names archive formats for the `windows-msvc` targets
  (`package/before-enter/cli/Cargo.toml`,
  the `binstall` overrides);
  whether a release builds them,
  and how a program reaches `PATH` on Windows,
  was not checked.
- Whether `portable-pty` drives a console on Windows was not checked,
  and OdyTTY does not run there.
- A layout library was not vetted;
  `taffy`,
  a flexbox engine for Rust,
  is one the owner may want read before rules of our own are kept.

## What each shell's prototype showed

Each ran in a container under `tmux`,
and none in OdyTTY.
Each record's section `Case results` holds the screens these lines are read from.

- bash with readline has no way to draw its prompt again,
  so a process of our own paints rows the prompt reserves
  ([the bash record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md)).
  Segments arriving while the user typed and history search came out right,
  and a whole segment moved to a second row when the prompt reserved that row.
  After clear screen the first line stayed blank until a segment arrived or the next prompt came.
  A completion listing left the first line off the prompt until a segment arrived.
  With a wrapped typed line or a command of several lines,
  the writer painted over typed text on the screen,
  while what the shell ran was unchanged.
  A result that arrived after Enter was written where the old prompt had been:
  it left a stale row,
  and during a command's output it replaced a row of that output for good.
- zsh draws its whole prompt again with `zle reset-prompt`,
  reached from a `zle -F` descriptor handler or a guarded signal trap
  ([the zsh record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-zsh-2026-12-20.md)).
  Clear screen,
  a completion listing,
  history search and a wrapped typed line came out right,
  and a whole segment moved to a row of its own with no row reserved.
  After a change of window size,
  whole segments were laid out again only with a `TRAPWINCH` handler that rebuilt the prompt.
  The first line was not drawn again while a command of several lines was being typed.
  A result that arrived after Enter was painted on the prompt then showing,
  damaging neither output nor typed text;
  one that arrived during a command's output was shown on the next prompt or dropped,
  by the route used.
  A trap without its guard printed an error into a command's output.
- fish draws its prompt again with `commandline --function repaint`,
  reached from a signal handler or a handler for a job's exit
  ([the fish record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-fish-2026-12-20.md)).
  Clear screen,
  a completion listing,
  history search,
  a wrapped typed line and a command of several lines came out right,
  and fish moved the prompt row itself when the prompt grew by a row.
  After a change of window size fish ran the prompt function again at the new width;
  the layout in that case did not wrap,
  and fish cut the over-wide line from the left,
  losing its start.
  A result that arrived after Enter was painted on the prompt then showing and again on later prompts,
  until a handler at `fish_preexec` ended the prompt's jobs and gave each prompt its own folder of results.
  Lines typed ahead ran each as its own command while the signal handler and the job-exit handler asked for repaints,
  with that cleanup and without it;
  the same harness reproduced the recorded fault of a repaint asked for in a key binding at Enter.
- PowerShell on Linux draws its prompt again with `[Microsoft.PowerShell.PSConsoleReadLine]::InvokePrompt()`,
  reached from an event action,
  with the prompt's extra rows declared through `Set-PSReadLineOption -ExtraPromptLineCount`
  ([the PowerShell on Linux record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-linux-2026-12-20.md)).
  It ran `pwsh` 7.4.7 with PSReadLine 2.3.6,
  and then the current `pwsh` 7.7.1 with PSReadLine 2.4.5 for every case that had come out wrong.
  Typing,
  clear screen,
  a completion listing,
  history search,
  a wrapped typed line and a command of several lines came out right,
  and a whole segment moved to a second row when the prompt declared that row.
  While nothing is typed,
  the first late result is painted and later ones wait for keys,
  on both releases:
  on the current one a short prompt's repaint returns at once,
  and the wait moved to cursor reads in PSReadLine's idle loop.
  On both releases a result that arrived during a command's output drew the prompt over that output and lost rows of it,
  a prompt that grew past its declared rows left a stale line and moved the prompt down,
  and a repaint after a change of window size was wrong and stayed so.
- PowerShell on Windows draws its prompt again the same way
  ([the PowerShell on Windows record](bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md)).
  It ran `pwsh` 7.7.1 with PSReadLine 2.4.5 in a Windows Server 2025 guest,
  under a pseudo console read through a terminal emulator library,
  not in Windows Terminal.
  `InvokePrompt()` returned without a key,
  so late results were painted while nothing was typed.
  The cases that came out right on Linux came out right.
  A result that arrived during a command's output wrote over that output,
  and a prompt that grew past its declared rows broke as it did on Linux.
  A key handler for Enter that stopped the prompt's child process with `Stop-Process` kept its late result off the next prompt;
  without the handler the process ran on and painted there.
- No shell tried ends the work a prompt started when Enter is pressed.
  The fish run was repeated with that work ended in `fish_preexec`,
  and the PowerShell on Windows run with it ended in a key handler for Enter;
  each kept the late result off the next prompt.
- No shell tried shows a single segment wider than the window whole:
  it is cut,
  or wrapped inside the segment.

## A draft of the configuration

Status:
a draft by the session on 2026-12-20.
The owner chose its shape "As drafted" the same day
([owner answers](../decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md),
section `Conditional segments, the configuration's shape, how a built-in is made, and reserved rows`).
What it leaves out is not chosen,
and no code reads it.

```jsonc
// ~/.config/monochromatic-dev/async-prompt/prompt.jsonc
{
  // A line holds segments by name.
  // "start" fills from the left in order, and "end" sits at the right edge.
  // Segments that do not fit start a new row and are never split.
  "lines": [
    {
      "start": ["folder", "git-branch", "git-status", "git-operation", "bun", "rust", "zig", "gcloud", "duration"],
      "end": ["clock"],
    },
    { "start": ["shell", "character"] },
  ],
  "segments": {
    // A built-in segment needs an entry only to change it.
    "gcloud": {
      "rewrite": {
        "value": "account",
        "replace": "(?<first>^.)?(?<middle>.)(?<last>.$)?",
        "with": "${first}*${last}",
      },
    },
    // Which end goes when the segment alone is wider than the window.
    "git-branch": { "cut": "start" },
    // A segment the configuration declares: when to show it, what to run, what to keep of the output.
    "zig": {
      "when-folder-has": ["build.zig"],
      "run": ["zig", "version"],
      "rewrite": { "replace": "^(\\S+)[\\s\\S]*$", "with": "zig $1" },
    },
  },
}
```

What the draft takes from decisions already made:
the folder and the `.jsonc` form,
whole segments flowing onto more rows with one group at the right edge,
`rewrite` with `replace` and `with` as `before-enter` writes it,
which end of an over-wide segment is cut,
and a declared segment that names its files,
its command and a regular expression for the output.

What the draft added beyond earlier decisions,
which the owner saw in it when choosing the shape:

- The names `lines`,
  `start`,
  `end`,
  `segments`,
  `cut`,
  `when-folder-has` and `run`.
- A `value` beside `replace` and `with`,
  because the Google Cloud segment has an account and a region and the mask is for one of them.
- That a segment shows only when a line names it.

What the draft leaves out:
colours,
symbols,
the text between a segment's values,
and the gap between segments.

## What is still to choose

None of these is chosen,
and the candidates named are unvetted:

- How the Google Cloud segment and the duration segment get their values:
  reading the Google Cloud configuration files,
  noting when a command starts.
  `before-enter` has no answer here.
- Which built-in tool versions need code beside their entry.
  The survey names the tools,
  in section `Which Starship modules show in the owner's projects`:
  `bun`,
  `nodejs`,
  `rust`,
  `python`,
  `kotlin`,
  `c`,
  `java`,
  `gradle`,
  `deno`,
  `terraform` and `typst`,
  and beside them `package`,
  a package's own version.
  `cmake` showed only in a clone of someone else's repository and is left to the declared kind.
  Starship does more for some of them than run one command:
  `terraform` printed a workspace name and `kotlin` a symbol alone.
- Colours,
  symbols,
  the text between a segment's values and the gap between segments,
  which the draft of the configuration leaves out.
- What Windows changes beside the repaint,
  which is shown:
  the build,
  where the configuration lives,
  how the program reaches `PATH`,
  and Windows Terminal itself,
  which no run drew.
- How PowerShell on Linux paints later results while nothing is typed;
  the route tried holds them until keys on the current release too.
- How painting is kept off a running command's output in bash and PowerShell,
  where a late result wrote over output rows.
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
  `before-enter` replaces every match,
  which this pattern needs:
  its design says "Every match of `replace` in the text the rule sees is replaced"
  (`doc/planning/warn-about-or-rewrite-a-typed-command-before-it-runs.md`,
  the `rewrite` entry),
  and `package/before-enter/cli/src/applying_rules_to_a_line/applying_one_rule.rs` walks `captures_iter`.
  The pattern itself was run with ripgrep,
  not with `before-enter`.
- How it hooks into each shell beside `before-enter`,
  whose variables,
  bindings,
  `PROMPT_COMMAND` and `PS0` uses the precedent record lists.
  One recorded fault bears on fish:
  a repaint asked for in a key binding at Enter merged lines typed ahead into one command
  (`doc/troubleshooting/fish-runs-lines-typed-ahead-as-one-command-after-a-repaint-in-a-key-binding.md`).
  Repaints asked for from a signal handler or a job-exit handler did not merge typed-ahead lines in the fish prototype,
  so the fault belongs to the key-binding path.

## Next step

Write the design of `async-prompt` from what is chosen,
have it reviewed,
and put it to the owner for acceptance before anything is built.
Open work is in [the handover](../handover/bash-prompt-to-replace-starship.md).
Open work is in [the handover](../handover/bash-prompt-to-replace-starship.md).
