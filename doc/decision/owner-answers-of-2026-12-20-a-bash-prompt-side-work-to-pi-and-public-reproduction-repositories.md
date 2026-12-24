# Owner answers of 2026-12-20: a bash prompt to replace Starship, side work to Pi, and public reproduction repositories

The owner answered in one conversation on 2026-12-20,
between about 08:13 and 09:25 (-05:00),
in two sittings of the question tool and in typed messages.
Each answer covers only what its words said;
they are quoted here.
The requirements the owner stated for the prompt before these answers,
with the measurements behind them,
are in [the planning record](../planning/bash-prompt-to-replace-starship.md).

## Which requirement gives way

Asked which gives way,
asynchronous rendering or keeping readline,
the owner typed an answer instead of choosing an option:
"Allow replacing readline,
but each segment needs to be async vs each other and displayed async vs each other too."

The option it answers was "Allow replacing readline",
whose text was:
"Flyline or ble.sh become candidates.
Pros:
async exists today in Flyline's widgets,
and would arrive for Starship through ble.sh if its streaming work merges.
Cons:
changes line editing,
completion and history;
before-enter must be re-hooked;
young code running inside the bash process."

## Whether a broad search for candidates runs

Asked who runs the broad search the `choosing-technology` skill offers,
the owner typed:
"We've seen enough and we can conclude there's no such thing ready-made."
No registry or web enumeration was run.

## Whether a template may express the mask

The owner chose "A template is fine (Recommended)".
The option's text:
"Pros:
existing tools with template functions stay eligible.
Cons:
it is still an expression to write and read,
as the sample shows."

## Where side work goes, and upstream work on tools being dropped

The owner asked,
when the main session built Starship itself for an upstream prototype:
"Hey why are you building starship,
parallelizable work,
and soon to be deprecated by us,
yourself?"
Asked which rules to change,
the owner typed:
"Side work goes to Pi,
but add that in the skill instead of AGENTS.md.
Upstream work on dropped tools is still expected."
And of the skill's description:
"the skill's description needs to be enhanced too because the skill's description is the only thing that always loads no matter what."
Rule `SWK` and the description of the `pi-as-subagent` skill carry this.

## One task for each subagent

Told that one Pi run was vetting Flyline,
ble.sh and plain readline,
the owner wrote:
"what happened to one task per subagent?
I count 3."
The run was narrowed to Flyline,
and a run of its own was started for each of the other two.

Asked whether the skill should close off the reading that one shared report makes one task,
the owner chose "Add the rule (Recommended)".
The option's text:
"Adds to the pi-as-subagent skill,
after A1T:
"V1C:
Each candidate of a vet is its own task and its own agent,
even when the candidates share one report.""

## Whether wrapping a whole segment binds the line editor

Told that Flyline wraps a right-aligned part character by character,
and asked whether "wrap the entire clock" binds the line editor as shipped or the finished prompt,
the owner typed:
"Finished prompt,
but surely we can do more declaratively?
flexbox does this perfectly on web."

The option it answers was "Finished prompt (Recommended)",
whose text was:
"Flyline stays a candidate,
and the wrap is met by changing it:
a fix sent upstream,
or a patched build carried here until it merges.
Pros:
keeps per-segment async that exists today;
the change sits in one function.
Cons:
depends on upstream accepting it or on carrying a patch to code that runs inside your shell;
nothing is built yet."

Asked next which features of flexbox the layout should leave out,
the owner wrote:
"I was saying flexbox only as an inspiration..."
So flexbox is not the model to copy,
and no list of its features was settled.

## Whether `before-enter` must keep working under a replaced readline

The owner chose "In full (Recommended)".
The option's text:
"Rewrite,
warn,
ask and refuse must all work.
Pros:
the guard stays what it is.
Cons:
Flyline qualifies only if refusing can be made to work there,
which needs a test;
if it cannot,
Flyline is out."

## Which line editor the prompt is built on

Told that Flyline as shipped fails `before-enter` in full,
that a small change to Flyline mended refusing and editing but not the Ctrl+C fault,
and that the repaint under plain readline works in the plain case and is wrong until the next prompt in others,
the owner chose "Plain readline (Recommended)".
The option's text:
"Keep readline;
our own program computes each segment,
lays out the first line and repaints it.
Pros:
before-enter unchanged;
layout declared by us,
whole-segment moves included;
no third-party code inside the shell.
Cons:
the first line is wrong until the next prompt after a wrapped input line,
a completion listing,
clear screen or a late segment,
unless we build fixes for each;
everything is ours to write."

## Which segments the first version shows, which shells, and how a value is transformed

Asked which segments the first version shows,
the owner chose every one offered:
"Folder and git branch (Recommended)",
"Git status",
"Masked gcloud account",
"Clock",
"Prompt character (Recommended)",
"Command duration",
"Tool version" and "Shell marker".
With them the owner typed:
"Also support fish,
zsh,
pwsh."

Asked whether the mask is a plain setting or a template,
the owner typed:
"Support `regex`,
like before-enter does."

## How the program reads Git status, and where PowerShell runs

Shown the three vets of reading Git,
the owner chose "Run git (Recommended)".
The option's text:
"Start git status --porcelain=v2 --branch --show-stash as a child process for the segment and parse it,
with optional locks off.
Pros:
Git's own answer in every case;
ending the process cancels it cleanly;
no new dependency or license question.
Cons:
each prompt pays for one process through this repo's git wrapper (about 0.06 to 0.07 s here);
an operation in progress needs its own check."

That option was marked "(Recommended)" before the gates of the `choosing-technology` skill were complete:
each candidate had stopped at source evidence,
none had been run for the vet,
and the question's line that running `git` "took about the same time here as gix did inside Starship" set timings from separate rounds side by side.
Rounds that alternated the two afterwards are in the planning record,
section `What was measured`:
`git` through the wrapper took less time than Starship's status command in each.
The owner was told so on 2026-12-20.

Asked whether PowerShell means Linux only or Windows too,
the owner chose "Windows too",
against the recommendation of Linux only.
The option's text:
"pwsh on Linux and on Windows.
Pros:
the same prompt wherever you use PowerShell.
Cons:
a second platform to build,
run git on,
and test in a terminal there,
before anything ships."

## What is kept from `before-enter`, and three choices of what the prompt shows

Shown the list adopted from `before-enter`,
the owner chose "Keep all (Recommended)".
The list as the question gave it:
"(1) written in Rust;
(2) config as .jsonc under ~/.config/monochromatic-dev/,
read with the repo's own JSONC parser;
(3) nothing stays running between prompts;
(4) text width counted with the unicode-width crate;
(5) layout computed by our own code from rules in the config,
with no layout library;
(6) tested against real shell sessions through a pseudo-terminal;
(7) a package under package/ built by Pants like its sibling."
The option's text:
"Pros:
one language,
parser and test style across both programs;
nothing new to vet.
Cons:
item 5 keeps layout rules of our own without reading a flexbox library for Rust such as taffy,
which nobody has vetted."

Asked whether the first version shows a rebase,
merge,
cherry-pick,
revert or bisect in progress,
the owner chose "Show it (Recommended)".
The question said how:
"the program would make one more git call beside it to find Git's folder,
then check the marker files Git keeps there (rebase-merge,
MERGE_HEAD and the like),
which is how Git's own prompt script finds it."
The option's text:
"Pros:
you keep the sign that a rebase or merge is unfinished.
Cons:
a second git process per prompt inside a repository,
run in the background beside the status call."

Asked what one segment wider than the window shows,
the owner chose "Cut with an ellipsis (Recommended)".
The option's text:
"Show what fits and mark the cut with …;
which end is cut is a setting on the segment.
Pros:
the prompt keeps its height and the cut is visible.
Cons:
part of the text is not shown."

Asked how tool-version segments such as bun's are defined,
the owner chose "Both",
against the recommendation of the declared kind alone.
The option's text:
"Built-ins for common tools plus the declared kind.
Pros:
nothing to write for common tools.
Cons:
the most code,
and two ways to get the same segment."
The declared kind as its own option gave it:
"The config names the files that switch the segment on (bun.lock,
package.json),
the command to run (bun --version) and an optional regex for its output."

## How a narrow line is laid out, which tools get a built-in, and the name

Asked what happens when the first line is too narrow for all its segments,
with each option drawn at 44 columns,
the owner chose "Flow whole segments (Recommended)".
The option's text:
"Picture B.
Segments fill the line in order and the ones that do not fit start a new row,
never split;
the right-hand group (the clock) sits at the right edge of the last row.
Pros:
nothing is cut or hidden;
one rule covers the clock and everything else.
Cons:
the prompt gets taller in narrow windows,
and can grow by a row while you type as late segments arrive (zsh and fish handled that in the prototypes;
bash needs rows reserved up front,
a later question)."
Picture B as the owner saw it:

```text
# picture B, in a window 44 columns wide
Monochromatic main [!?] b*****m(us-east1)
bun 1.3.9                           12:21:07
ba ❯
```

Asked which tools get a built-in version segment in the first version,
the owner chose "What Starship detects",
against the recommendation of bun only.
The option's text:
"I survey which Starship modules fire in your projects and each of those becomes a built-in.
Pros:
nothing you see today goes missing.
Cons:
the most code,
and a survey before the list is known."

Asked what the program and its package are called,
the owner chose "async-prompt",
against the recommendation of `fill-in-prompt`.
The option's text:
"Pros:
the word you used for the requirement.
Cons:
a programmer's term,
and other prompts use it too."

## Conditional segments, the configuration's shape, how a built-in is made, and reserved rows

These four were first asked on 2026-12-20 and waited two hours unanswered;
asked again the same day,
the owner answered all four.

Asked which segments that Starship shows only under a condition the first version shows,
the owner chose all three offered:
"User and host (Recommended)",
"Background jobs" and "Container or namespace".
Their texts:
"Your user name when you are root or not your usual user,
and the host name over SSH,
as Starship shows them.";
"The number of background jobs,
when there are any.";
"A marker when the shell runs inside a container or a network namespace.
Pros:
what Starship shows today.
Cons:
only shows where async-prompt is installed inside that container."

Shown the draft of the configuration in the question itself,
the owner chose "Lines with start and end (Recommended)".
The option's text:
"As drafted.
Pros:
the order of each line is readable in one place;
plain JSON with no language inside strings.
Cons:
a segment is named twice when you also change its settings."
The draft as the question held it is in the planning record,
section `A draft of the configuration`.

Asked how a built-in tool version is made,
the owner chose "Entries,
code where needed (Recommended)".
The option's text:
"Each built-in ships inside the program as an entry of the declared kind (files,
command,
pattern) that you can read and override;
code is written only where one command cannot give what Starship shows.
Pros:
nothing you see today goes missing,
with little code.
Cons:
two kinds of built-in to explain."

Asked how many rows bash and PowerShell reserve before late segments arrive,
the owner chose "Remember per folder (Recommended)".
The option's text:
"Reserve what the last prompt in this folder at this window width ended up needing,
kept in a small state file as before-enter keeps one.
Pros:
the right height in the common case,
no blank rows.
Cons:
the first prompt in a new folder can be a row short,
and what does not fit is cut until the next prompt;
one more file to keep."

## Folder names in a pushed commit, and what a segment shows until its fresh result

Told that a commit pushed to this public repository on 2026-12-20 named two folders under the owner's home directory in the planning record,
that the next commit to that record replaced the names with descriptions,
and that the names stay readable in the first commit's history,
the owner chose "Leave it (Recommended)".
The option's text:
"Change nothing more.
Pros:
no risk to the work of the other sessions committing to main right now.
Cons:
the two folder names stay findable in that commit by anyone who looks."
The other option was a rewrite of the history with a forced push.

Asked what a slow segment shows on a new prompt until its fresh result arrives,
the owner chose "Last value,
marked old (Recommended)".
The option's text:
"Show the value from the last prompt in the same folder,
dimmed and with a mark,
until the fresh one replaces it.
Pros:
useful at once;
an old value cannot pass for a current one.
Cons:
last values are kept in the state file;
one more mark on the line to learn."

## The branch is read from Git's HEAD file

The first draft of the design had the branch arrive with the `git status` call,
showing its remembered value until then.
The owner was told that this differed from the branch being offered as known at once,
and that "Reading Git's HEAD file directly would make it instant;
the draft leaves that choice open."
The owner wrote:
"Read HEAD instead."

## Reftable, the Git folder for an operation in progress, and a rule on folder names

Asked what the branch segment does in a repository that keeps its references in reftable,
where `HEAD` holds only a placeholder,
the owner chose "Wait for status (Recommended)".
The option's text:
"Show nothing for the branch until the git status call's own branch line arrives (78 to 105 ms here),
and let that line replace HEAD's answer wherever the two differ.
Pros:
no new code;
always Git's own answer in the end.
Cons:
in a reftable repository the branch is not known at once."

Asked whether the segment for an operation in progress uses the Git folder found for `HEAD` instead of one more `git` call,
the owner chose "Reuse the folder (Recommended)".
The option's text:
"Check Git's marker files (rebase-merge,
MERGE_HEAD and the like) in the folder found for HEAD.
Pros:
one git process fewer per prompt;
the segment shows at once.
Cons:
our folder search has to match Git's in every case,
which it already must for the branch."

Asked whether `AGENTS.md` gains a rule that docs in this public repository name no folder of this machine outside it,
proposed after a commit named two of the owner's home folders,
the owner chose "No rule".

## The Stop hook fix

After the Stop hook blocked a stop of this session that announced a step waiting on a running Pi run,
the owner wrote:
"Fix the hook too."
The same words named the Stop hook on 2026-12-15
([that record](owner-answers-of-2026-12-15-on-the-stop-hook-peer-waits-and-admitted-gap-phrases.md)).
No question was put:
the behaviour to fix was one,
and its own definitions already said the stop should be released.
A Pi run fixed it in `package/claude-code-plugin/source` and measured it,
in `package/claude-code-plugin/stop-reminder/doc/running-job-step-dependency.md`;
it merged on 2026-12-20.
The run made 4,697 paid judge calls;
its brief set no ceiling.

## The async-prompt design is accepted, with three choices of what the person sees

Put to the owner on 2026-12-20 after two reviews and the prototypes they asked for,
the owner chose "Accept (Recommended)" for
`doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`.
The option's text:
"The design,
with its proposals as written and your answers here,
becomes the plan,
and building starts.
Pros:
work moves on a reviewed design.
Cons:
anything you would change later is a change to an accepted plan."
The question named the proposals it covered:
"one worker per prompt that ends with its child processes when a command starts or a new prompt appears;
a plain prompt if async-prompt is missing or fails;
one state file per folder,
readable by you alone;
bash's prompt holding the values known at once;
bash and PowerShell cutting what does not fit their reserved rows instead of overwriting the prompt row;
Google Cloud read exactly the way gcloud reads it."

Told that in bash and PowerShell on Linux the worker paints over the start of a wrapped or multi-line typed command,
which goes beyond the earlier option's "the first line is wrong",
the owner chose "Stop on continuation (Recommended)".
The option's text:
"The worker ends when bash shows a continuation line (PS2),
as the PowerShell on Linux Enter handler already does at the first Enter of a multi-line command.
Pros:
multi-line commands are never painted over.
Cons:
results not yet arrived are not shown for that prompt;
a single long line that wraps can still be painted over;
not yet tested in bash."

Asked whether a tool-version entry can switch on by extension,
folder and environment variable as well as by file name,
the owner chose "Yes (Recommended)".
The option's text:
"Entries switch on by file names,
extensions,
folder names or environment variables,
and can be switched off by a name's presence.
Pros:
what Starship shows you today keeps showing.
Cons:
a richer config entry to read and write."

Asked what the account shows when its mask cannot run,
the owner chose "Stars,
same length (Recommended)".
The option's text:
"Show * repeated to the address's length,
plus a notice naming the config file and rule.
Pros:
the length is kept and you see the mask did not run.
Cons:
the first and last letters are not shown until the rule is fixed."

## Public reproduction repositories

Told that a readiness item had not been run because a reproduction repository needs the owner's permission,
the owner wrote:
"I'm permitting public repro repos."
The `troubleshooting-doc` skill now states it as a standing permission.

## A dependency younger than the release-age rule, and no new brief rule

A run that built the configuration piece met `cargo-shadow` refusing to check release age offline,
regenerated `Cargo.lock` with `/usr/bin/cargo` instead,
and so locked `libc` 0.2.192,
published less than a day earlier.
The session caught it before merging,
held the merge until that version came of age,
and asked whether every Pi brief should carry a rule against running cargo around the shadow.
Answered at about 2026-12-20T23:09Z,
the owner wrote:
"No,
and we shouldn't wait for that version to come of age;
go back to an allowed ver instead for now."
So no rule was added,
and the session locked `libc` at 0.2.191,
the version `package/before-enter/cli` already locks;
`cargo-shadow` then verified every version newly locked against `main`,
and the piece merged.

## The session-start hook that failed at resume

After Claude Code re-read this session's context at about 2026-12-20T23:56Z,
the owner wrote:
"And fix this too:
SessionStart:resume hook failed
The hook exited with code 144.
See /hooks."
The session read it as authority to fix the failure.
The CPU watcher (`claude-cpu-watch`) had ended the hook:
its `file-enforcer` child waits on the `file-enforcer` daemon's answer over a socket,
with no processor time or I/O of its own,
and the watcher ends a hook run whose process tree stands still for two of its intervals
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"A hook run makes no progress when nothing of it moved across two of the watcher's own intervals").
The fix takes the narrower of two readings:
the session-start entry writes the claim deciding hooks already write,
so the watcher leaves it alone until its own deadline;
every other hook that decides nothing keeps the old rule.
Letting every hook claim its deadline is the broader reading,
not built.

## Who runs the broad search for the Windows job object

The vet `doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md` found seven finalists from memory and repository precedent,
and its crates.io search stopped at the first page.
Asked who runs the broad search the `choosing-technology` skill checks in about,
the owner chose "A Pi run (Recommended)" on 2026-12-21.
The option's text:
"This session starts one Pi writer run that runs the queries above to the end of each result list and adds what it finds to the vet report.
Pros:
cheap,
starts now,
same record format.
Cons:
a cheap model may miss a candidate a human would spot."
The run is `pi-discover-ways-to-make-the-windows-job-object-1`.

## How the segments look, and how an old value is marked

Asked on 2026-12-21 how the segments should look,
with "Your Starship look (Recommended)",
"Colour,
no symbols" and "Plain text" offered,
the owner wrote:
"<https://starship.rs/presets/no-nerd-font> ,
because it's the future default of starship."
At Starship 1.28.0 and on its default branch on 2026-12-21 the preset's file,
`docs/public/presets/toml/no-nerd-font.toml`,
is the same 328 bytes:
it changes the symbols of `azure`,
`battery`,
`erlang`,
`nodejs` and `pulumi`,
and every other module keeps Starship 1.28.0's default style,
symbol and format.

Asked how a slow segment's last value looks while its fresh value is still coming,
the owner chose "Dimmed (Recommended)".
The option's text:
"The old value in its own colour,
made faint (the terminal's dim attribute).
Pros:
same width,
so nothing moves when the fresh value replaces it.
Cons:
on a terminal that ignores dim it looks like a fresh value."

## The worker holds its own job object on Windows

Asked on 2026-12-21 whether async-prompt's worker on Windows may run under a small launcher process that owns the job object,
or must hold its own job,
the owner chose "Worker holds its job (Recommended)".
The option's text:
"The worker creates the job and assigns itself before starting children;
candidates that can only contain children they start exit.
Pros:
same shape as Linux,
no extra process per prompt,
three validated libraries already pass.
Cons:
rules out libraries with supervisor features (restart,
async runtime) the design does not use."
The session reads the text's "The worker creates the job" as also ruling out the PowerShell hook making it,
and the .NET libraries that route would load;
the owner may say otherwise.
The vet applying it is `doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`.

## How the owner tries async-prompt, and the two libraries it builds on

Asked on 2026-12-21 how async-prompt should reach the owner's machine,
with "Release an alpha (Recommended)",
"Build and copy here" and "Wait" offered,
the owner chose "Release an alpha (Recommended)".
The option's text:
"Publishes a GitHub release of async-prompt in this public repo and installs it the way before-enter is installed:
a launcher under ~/.local/share/monochromatic-dev/toolchain-global,
linked from ~/.local/bin.
Pros:
you try exactly what ships,
and later versions arrive through the normal release.
Cons:
the release is public while the screen tests and Windows are still missing."
The question added that the owner adds the `init` line to their own shell start file either way.

Asked which library makes the Windows job object the worker holds,
with "windows (Recommended)",
"windows-sys" and "win-custody" offered,
the owner chose "windows (Recommended)".
The option's text:
"Microsoft's typed Win32 bindings.
Pros:
already in the repo's Rust catalog;
returns typed errors;
actively maintained,
with Windows CI;
passed every validation test.
Cons:
about 1.9 million generated lines and six direct dependencies (only Windows builds would compile them);
we still write the create,
assign and close calls ourselves.
It scores first once catalog fit is weighted 3 or more."
The question ranked `windows`,
then `windows-sys`,
then `win-custody`,
and said the vet had a source for only two of its seven weights.
The vet is `doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`.

Asked which library reads the shell's screen in the tests,
with "alacritty_terminal (Recommended)",
"vt100" and "wezterm-term" offered,
the owner chose "alacritty_terminal (Recommended)".
The option's text:
"The terminal core of the Alacritty terminal.
Pros:
handles every cursor-save form,
reflows text on resize,
and answers shell queries;
matched tmux in all 72 non-resize Linux cases and on Windows;
maintainers respond.
Cons:
a much larger dependency surface (it also compiles its tty and platform code);
some fixes are on master but not yet released;
its five resize cases differ from tmux,
through documented reflow plus a gap in our harness."
The question gave the scores at equal weights,
`alacritty_terminal` 78.1,
`vt100` 75.0 and `wezterm-term` 62.5,
and said that weighting dependency surface at 2 or more puts `vt100` first.
The vet is `doc/audit/tech-a-terminal-emulator-library-that-a-rust-tes-vet-2026-12-20.md`.

## Where async-prompt keeps its files on Windows, and what a slow segment shows

Asked on 2026-12-21 where async-prompt keeps its configuration file and its state on Windows,
with "Same layout under home (Recommended)" and "Windows folders" offered,
the owner answered in the question's own words field:
"Windows folders,
and open issue to make all tools we control follow windows folders as well."
The "Windows folders" option's text:
"Configuration in %APPDATA%\monochromatic-dev\async-prompt,
which roams with a domain account,
and state in %LOCALAPPDATA%\monochromatic-dev\async-prompt.
Pros:
where Windows programs usually keep these,
so roaming profiles carry the configuration.
Cons:
a second layout to document and test,
and it differs from chromapm."
The issue is [#7146](https://github.com/Aquaticats/Monochromatic/issues/7146).

That option did not say whether a set XDG variable still wins on Windows.
Asked,
the owner chose "A set XDG variable wins (Recommended)".
The option's text:
"Windows folders by default;
an XDG variable that is set and absolute takes precedence,
as on Linux.
Pros:
respects someone who set it deliberately (for example to share one folder with WSL or Git Bash);
tests use the same variable on every system.
Cons:
on Windows there are two places to look when a file seems missing."

Asked what the prompt does while a segment's command takes very long or hangs,
with "Until Enter (Recommended)" and "Give up after a limit" offered,
the owner chose "Until Enter (Recommended)".
The option's text:
"No give-up limit:
the segment's dimmed old value (or nothing,
when there is none) stays until the fresh value arrives or Enter ends the worker.
Pros:
no number to measure or tune;
a slow but working segment,
such as git status in a huge repo,
always arrives in the end.
Cons:
a truly hung command leaves a dimmed value,
and its process,
for as long as you sit at the prompt."

## What the prompt says for each shell, the clock and durations, and how the masked account reads

On 2026-12-21,
trying `0.1.0-alpha.4` in bash,
the owner wrote:
"it should read "ba" for "bash",
"fi" for "fish",
and so on."
Their `~/.config/starship.toml` sets `bash_indicator = "ba"`,
`zsh_indicator = "z"` and `fish_indicator = "fi"`,
the clock's format as `[$time]($style)` and the duration's as `[$duration]($style) `.
Asked whether async-prompt's built-in look takes all of those or only the shell names,
the owner answered in the question's own words field:
"The shell names,
pw for pwsh.
Duration and clock doesn't keep at or took."
So the shell segment reads `ba`,
`z`,
`fi` and `pw`,
the clock shows the time alone,
and a duration shows the number alone.

The owner also wrote:
"And I want to make the masking be like b*(x20)m or something."
Asked how the masked account reads,
with "b*(x20)m (Recommended)" and "b*20*m" offered,
the owner chose "b*(x20)m (Recommended)":
the first character,
one star,
the count of hidden characters in parentheses after `x`,
and the last character.

The question on how the configuration says that count began
"A regular-expression replacement cannot write a count";
the owner answered "that's not necessarily true?",
and the session agreed the claim was too wide:
one replacement with the `regex` crate's template syntax can only place literal text and captured text,
but a chain of rewrites,
or one rule for each length,
can write a count.
The owner's answer to that question:
"Pending further investigation.
I am thinking another regex engine might be able to do this."
Both async-prompt and `before-enter` use the `regex` crate
(`package/async-prompt/cli/Cargo.toml`,
`package/before-enter/cli/Cargo.toml`),
and a segment holds one `rewrite`.

Asked whether a mask that cannot run should shorten the same way,
the owner answered "N/A";
that case stays one star per character.

## How the configuration writes the count in the masked account

Research for the owner's question:
`doc/planning/a-regex-replacement-that-writes-a-match-length-for-the-account-mask.md` (commit `5d7b58c651d`)
found no regex engine whose replacement template writes a match length;
only host code does it.
Asked on 2026-12-21 how the configuration writes `b*(x20)m`,
with "A length token (Recommended)",
"A built-in mask setting" and "A list of rewrites" offered,
the owner chose "A length token (Recommended)".
The option's text:
"The template gains ${len:name},
the number of characters a named group matched.
The shipped mask:
replace ^(?<first>.)(?<middle>.+)(?<last>.)$ with ${first}*(x${len:middle})${last};
an account under three characters keeps today's stars (an email always has three or more).
Pros:
one readable rewrite,
any length,
stays in the Rust regex engine,
no language.
Cons:
a new construct in the template syntax,
its parser and docs;
the len:
prefix is reserved."
Asked whether `before-enter`'s templates get the same token,
the owner chose "Both (Recommended)".
The option's text:
"The same ${len:name} token in before-enter's templates,
built and tested there too.
Pros:
one template syntax across both programs.
Cons:
a change and a release in a second package."

## Nothing is hidden because the window is narrow

On 2026-12-21,
trying `0.1.0-alpha.6`,
the owner showed a prompt whose first row ended in `…` after a late tool version pushed the clock off the row,
and wrote:
"This shouldn't be ellpised:
We should never hide info just because display area is too narrow.
Always wrap".
That replaces the answer "Cut with an ellipsis (Recommended)" for long segments
(section `How a narrow line is laid out, which tools get a built-in, and the name`):
a segment wider than the window wraps,
and no row is cut with `…`.

Asked what happens in bash and PowerShell on Linux when a late result needs more rows than were reserved,
with "Insert rows (Recommended)",
"Show it at the next prompt" and "Reserve a spare row" offered,
the owner chose "Insert rows (Recommended)".
The option's text:
"The worker inserts the missing rows above the prompt row (the terminal's insert-line),
moving the prompt and your typed text down intact,
and paints the late value there.
Pros:
nothing hidden,
nothing delayed.
Cons:
the shell does not know its prompt moved,
so until the next prompt its own redraws (a wrapped typed line,
a completion listing,
clear screen) can land that many rows off;
the earlier prototypes that painted past the reserved rows erased the prompt row,
so the run must prove with screen tests that inserting keeps it."

## One space between things by default

On 2026-12-21 the owner asked "And what's up with the extra spaces?";
the layout put one space between segments on top of the trailing space each Starship format ends with.
Shown that Starship's branch symbol is the glyph U+E0A0 and its cloud symbol is "☁️" with two spaces after it,
the owner wrote
"The branch glyph displays fine."
and,
in the question's own words field,
"Keep Starship's,
and trim to one space by default."
Asked to confirm the setting that "by default" implied,
the owner wrote:
"No setting available."
So Starship's symbols stay,
and every run of spaces in the drawn prompt becomes one space,
with no setting to keep Starship's spacing.

## The OdyTTY erase-in-line report is filed with its fix

The troubleshooting doc `doc/troubleshooting/odytty-erase-in-line-after-a-full-width-row-keeps-pending-wrap.md` found that OdyTTY 0.17.5 keeps its pending wrap across `CSI K`,
built a one-line fix that passes its tests,
and made a public reproduction whose two runs fail on the asserting step.
Asked whether to file the report and the pull request under the owner's account,
with the risk to the account stated,
the owner chose "File issue and PR (Recommended)" on 2026-12-21.

## The alacritty_terminal reproduction is public, and says it is not filed

Told that the `alacritty_terminal` reproduction stayed private because Alacritty's `CONTRIBUTING.md` forbids reports made with language models,
the owner wrote on 2026-12-21:
"Make the repo public anyway and state in the public README we can't file it upstream."

## How the fixes from the alpha.8 review ship

Asked on 2026-12-22 how the fixes from a review of `0.1.0-alpha.8` should ship,
the owner chose "Everything at once",
over the recommendation to release one of the fixes ahead of the rest.
The option's text:
"All fixes in one release,
in the order the review gives.
Pro:
one round of release checks."
The text also named the wait it puts on the earlier fix.

Asked whether user and host,
background jobs,
and the container or network namespace marker should be on by default,
the owner chose "Turn on (Recommended)".
The option's text:
"Add them to the default lines.
Pro:
matches what you chose and what Starship shows.
Con:
the line gets longer over SSH,
with jobs,
or in a container."

## How async-prompt reaches Windows, and the check by hand

Asked on 2026-12-23 how async-prompt should reach a Windows machine,
whose releases then built Linux archives only,
the owner chose "Downloads by hand (Recommended)".
The option's text:
"Releases also build Windows downloads (x86_64 and ARM64),
and the README says to put async-prompt.exe in a folder on PATH.
Pro:
small;
the publish workflow already does this for other crates.
Con:
every update is by hand.
First:
usable at once with the least new machinery."
The options passed over were a Scoop manifest and `chromapm` on Windows.

Asked the same day to use the installed `0.1.0-alpha.10` in a new OdyTTY terminal,
the owner answered "Looks right".

## Windows PowerShell 5.1

Asked on 2026-12-23 whether async-prompt should also work in Windows PowerShell 5.1,
which Windows ships and where `0.1.0-alpha.11` keeps the shell's own prompt and says PowerShell 7 is needed,
the owner chose "PowerShell 7 only (Recommended)".
The option's text:
"Keep it as released.
Pro:
nothing more to build,
and one PowerShell to test on Windows.
Con:
on a stock Windows machine you install PowerShell 7 first.
First:
the cost is one install,
once."
The option passed over was also supporting 5.1.

## The second review of async-prompt, and speed tests

On 2026-12-23 the owner gave a second outside review,
of `0.1.0-alpha.11`,
and asked to have it explained.
After the explanation the owner said:
"Do what we need to do."
[What was done](../planning/resolving-the-review-of-async-prompt-0.1.0-alpha.11.md).

While the fixes were built the owner wrote:
"This is part of why automatic performance testing is so important."
and "You'd have to do gh CI or rented machine for consistent perf."
So `.github/workflows/async-prompt-speed.yml` compares every change with the last release on a GitHub runner,
and no release is made without it.
Rules `HFM`,
`TRW` and `FBW` in `AGENTS.md` came from the same exchange;
[their reasons](../philosophy/agents.md) quote it.
