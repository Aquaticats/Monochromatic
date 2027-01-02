# AGENTS.md philosophy

## Purpose

`AGENTS.md` is for non-obvious,
actionable guidance that neither an AI agent nor a human developer can infer from context or general knowledge alone.
It supplements,
not replaces,
common sense.

## What a fault can affect

Assume everything is deeply flawed.
Never require or rely on a perfect state.
Work around the flaws or fix them.

A failed recovery in a single worktree can make running Git there unsafe.
It cannot invalidate the branch name in an independent checkout.
The same distinction applies to builds,
downloads,
guest operations,
agent runs and maintenance jobs.
Identify the state or result a failure puts in doubt.
Keep an operation that relies on that state from acting on a guess.
Operations with independent inputs can still produce results.
Report the failure where it can be acted on and preserve the results of work that succeeded.
A shared prerequisite can affect many operations.
Sharing a repository or process alone establishes no dependency.

## Writing style

`AGENTS.md` is written caveman style:
telegraphic,
shortest expression for every rule.
It loads on every session,
so each token there is paid again every time;
brevity is a hard requirement,
not a preference.
Drop articles ("the",
"a",
"an"),
copulas,
and connective filler wherever meaning survives;
cut "in order to",
"make sure to",
"you should",
and any clause that merely restates the rule.
Use the shortest accurate synonym (conf,
src,
docs,
dir).
Fragments beat sentences.

This style binds `AGENTS.md` alone.
This philosophy doc and every other doc under `doc/` stay normal prose:
reference loaded rarely,
where clarity outranks token thrift.

Never compress away the load-bearing strings:
tokens,
paths,
commands,
identifiers;
code blocks;
section headings (external and internal cross-references resolve by name);
hook-matched literals.
Caveman compresses prose,
never the strings the rules act on.

## What does not belong

### Prose hook trigger inventories

Do not list the phrases caught by prose-quality hooks in `AGENTS.md`.
Naming exact triggers teaches agents a vocabulary game:
avoid the literal string while keeping the same unsupported claim.
Keep `AGENTS.md` focused on the underlying discipline:
measure facts,
cite sources,
and state unresolved uncertainty after investigation.
Put exact trigger strings in hook config and tests,
where enforcement can change without becoming prompt material.

### Skill invocation pointers

The harness auto-loads every skill's description,
which already states when to use it.
A section that only says "invoke skill X when doing Y" duplicates that description and earns nothing;
drop it.
Keep only the residue a skill description does not carry:
project-specific tokens,
exemptions,
paths,
or a behavioral mandate the description omits.
The `css` section was removed whole for this reason;
`choosing-technology` likewise;
the `troubleshooting-doc` and `runbook` mentions were cut to the project-specific bits (exemptions,
handover paths) their descriptions do not state.

### Explanations in skills (SKX)

The owner on 2026-12-24,
after a session had squeezed a rule of the visual design skill until its reader had to look elsewhere
for what a word in it meant:
"a skill isn't AGENTS.md - skills don't have the incentive to be very short,
so extended explanations and whatever can just go after the rule.
That,
however,
isn't a mandate or recommendation to write unnecessary words for this one."
`AGENTS.md` is read in every session and pays for each word;
a skill is read only by who needs it.

The session's first wording allowed "only what a reader needs to follow the rule".
The owner called that dangerous and gave the measure that stands now:
"only what could cause a reader to interpret a rule better",
with examples named beside explanations.
As the session understands it:
a rule can be followed to the letter and still be misread,
and a writer who asks only what is needed leaves out the example that would have prevented it.


### Repository identity and high-level structure

Do not describe what the project is,
what its core features are,
or sketch its architecture unless those facts carry constraints an agent would not otherwise know.
A capable agent reading the codebase will infer these faster and more accurately than a written description.

Removed:

- "Repository Information";
   obvious from package names and directory structure
- "Core Features";
   obvious from the packages directory
- "Architecture";
   was empty;
   real architecture constraints belong in specific technical sections

### Generic section titles

Avoid titles like "Important Reminders",
"Notes",
or "Miscellaneous".
Content with such titles belongs in a topically relevant section.
When no section fits,
add one with a specific name.

### Runtime environment checks

Do not put detection logic or compatibility warnings in `AGENTS.md`
when a hook can enforce the same constraint automatically and silently.
`AGENTS.md` text is passive;
an agent reads it once and may not apply it consistently.
A hook fires on every session start and injects a warning directly into context only
when the condition is actually violated.

### Removed: "Detecting the Current Shell"

The original section told agents how to detect whether the shell is bash-compatible (checking `$SHELL`,
recognizing `pwsh`,
etc.) and how to adjust syntax accordingly.
This was removed because:

1. AI agents already assume bash-compatible syntax by default and do not need to be told to.
2. The detection instructions were only useful if something was already wrong;
    a condition better caught by automation.
3. A `SessionStart` hook covers the failure case with no `AGENTS.md` noise for the common case.

### Hook setup

The replacement is a `check-shell.ts` SessionStart hook registered in your agent's global personal settings.
It runs on every session start,
reads `SHELL`,
and injects a warning into the session context when the shell is not in `{bash, zsh, sh, dash, ksh}`.
On a compatible shell it exits silently.

`check-shell.ts`:

```ts
/**
 * SessionStart hook: warns the agent if the current shell is not bash-compatible.
 * AI tooling assumes bash syntax; non-compatible shells cause silent command failures.
 */
const shell = process.env.SHELL ?? '';
const shellName = shell.split('/',).at(-1,) ?? '';
const bashCompatibleShells = new Set(['bash', 'zsh', 'sh', 'dash', 'ksh',],);

if (shellName && !bashCompatibleShells.has(shellName,)) {
  console.log(
    JSON.stringify({
      hookSpecificOutput: {
        hookEventName: 'SessionStart',
        additionalContext:
          `Shell warning: current shell is ${shellName} (SHELL=${shell}), which is not bash-compatible. Use bash-compatible syntax for all shell commands, or prefix commands with \`bash -c\`.`,
      },
    },),
  );
}
```

Global personal settings (relevant excerpt):

```json
"SessionStart": [
  {
    "hooks": [
      {
        "type": "command",
        "command": "node <global-hooks-dir>/check-shell.ts"
      }
    ]
  }
]
```

### Tool usage examples and rationale

Do not include syntax examples for standard tools (e.g. `rg`,
`gh`,
`curl`) or explain why a well-known tool is useful.
Any competent agent or developer already knows how to use `ripgrep` or when to reach for official documentation
over source code.
Explaining these things wastes tokens on every context load and signals distrust of the reader.

Removed:

- `rg` examples (`-t ts`,
   `--type ts`,
   `-A 5 -B 5`):
   standard ripgrep flags,
   universally known
- "Reach for this first when working with a third-party library:
   the official docs are usually faster...";
   states the obvious

What belongs instead:
the name of the tool,
what it covers in this project's context,
and any non-obvious constraint (e.g. "raw source is still useful when docs are incomplete").

### Negative prompts

Avoid "Never assume X" when the positive instruction already makes the intent clear.
The positive rule carries the action;
the negative restatement is redundant noise.

### Code examples for rules that are self-explanatory

Code examples belong in `AGENTS.md` only when the rule itself is ambiguous without one.
When a rule is clear from its text (e.g. "prefer `const` over `let`"),
the example adds tokens without adding understanding.

Examples that illustrate **what to flag during review** belong in the code-review skill,
not in `AGENTS.md`.
This way the examples load only when a review is happening,
not on every session.

### Explanatory rationale for standard practices

Drop rationale like "for better tree-shaking" or "to improve build performance" when the practice is widely understood.
Keep rationale only when the reasoning is project-specific or counterintuitive.

### Detailed sub-rules for generic workflows

Compress multi-bullet expansions of a single rule into one line when the sub-bullets are obvious consequences.

Example:
"Never modify files in cloned third-party repositories;
use configuration,
env vars,
or wrapper scripts" replaces five bullets explaining why modification is bad and what the alternatives are.

### Inline pointers to this philosophy doc

Do not add per-rule "(see doc/philosophy/`agents.md`)" / "(rationale in doc/philosophy/`agents.md`)" pointers to
`AGENTS.md`.
Normal operation needs the rule,
its cue,
and the tokens to act,
not the rationale;
an inline pointer implies the agent must read this doc to operate,
which it must not.
Rationale,
mechanism,
and examples relocated here stay discoverable through the single global note at the top of `AGENTS.md` plus the
section-name correspondence
(each subsection under "Relocated rule rationale" is named for the `AGENTS.md` section it came from,
or for the skill or package doc where the rule now lives).
If a rule is genuinely crippled without relocated detail,
move the detail back into `AGENTS.md` rather than pointing here.
A specific reference (exact section heading) is acceptable only when unavoidable;
a vague "see PHILOSOPHY" never is.

### Implementation details behind a `mise run` task

How a task is wired internally is not an agent-facing rule.
Agents run tests with `pants --no-pantsd run //:test` (or a package's `:test`),
so they never need to know that Rust packages run on `cargo nextest run` instead of `cargo test`,
that the fuzz crate scopes its run to `--lib`,
or that Rust unit tests live in co-located `<name>_tests.rs` sidecars declared from the source file
with `#[cfg(test)] #[path = "..."] mod tests;`.
The runner choice lives in the mise tasks;
the sidecar layout lives in the source files themselves.
An agent editing a Rust file sees the existing `mod tests;` stub at the bottom and the sibling `*_tests.rs` beside it,
and follows the pattern by example,
the same way it infers any local convention from the code in front of it.
Restating that in `AGENTS.md` spends tokens every session to describe what the code already shows in context,
and it invites the rule to drift from the implementation it documents.
Keep `AGENTS.md` to rules that change what an agent decides at a fork it would otherwise get wrong;
leave runner choice and test-file mechanics to the tasks and the code.
This is the test-tooling instance of the general rule above
("Code examples for rules that are self-explanatory" and "Detailed sub-rules for generic workflows"):
a convention an agent will copy from its surroundings does not need a written rule.

### Removed: 2026-09 rule-by-rule optimization

Every rule was reviewed with the user and measured;
the record,
including each rule's approved text and the evidence behind every removal,
is `doc/planning/agents-md-optimization.md`.
Rules left `AGENTS.md` for three reasons:

1. A lint rule already enforces them and its diagnostic names the fix,
    so the always-loaded copy only repeated the error message.
    Compact principles standing in for many lint rules (IMM,
    PP1,
    ST9) stayed,
    because one clause prevents many lint round-trips.
2. They duplicated another rule,
    so they merged into the more-cited code.
3. They governed one product,
    one package,
    or one kind of task,
    so they moved beside that material:
    the `visual-design-review` skill,
    the `choosing-technology` skill,
    or the owning package's docs.
    Moved rules keep their codes.

Retired codes are reserved in the local forbidden-strings appendix so they are never reused.

### Removed: 2026-12 size and wording pass

The user had every rule reviewed again;
the record,
with the approved text and what each rule no longer says,
is `doc/planning/agents-md-size-pass-of-2026-12-17.md`.
Three things left the rules:

- Reasons.
   "Also reasoning behind a rule doesn't belong in AGENTS.md."
   They are listed under "Reasons taken out in the 2026-12 pass".
- A "never" whose rule already says the same the other way round.
   One that is the rule,
   or that names a wrong habit,
   stayed.
- Rules only a session that briefs agents or meets an AppArmor or OpenSnitch denial needs.
   They keep their codes in the `pi-as-subagent` and `troubleshooting-doc` skills.

A file a rule sends its reader to is a link now,
and unclear phrases such as "target workload" became plain words.

## Relocated rule rationale

The explanatory "why/how" for each rule below was moved here so `AGENTS.md` keeps only the terse enforceable rule,
cue,
and tokens.
Headings name the `AGENTS.md` section each rule came from,
or the skill or package doc where the rule now lives;
moved rules keep their codes there.

### Reasons taken out in the 2026-12 pass

- `TAG`:
   The code is a stable handle across sessions.
- `CK9`:
   Obligation direction is the classic misread.
- `RSN`:
   Everyone is reasonable from where they stand.
- `WGH`:
   A reviewer told to find issues returns issues whether or not any are worth fixing.
- `MWR`:
   Reading code always turns up things to change.
- `LXO`:
   Local resources save money.
   A preference is no hold:
   Windows guests run only on this machine's `libvirt`,
   and a session that held them for memory left the work waiting,
   until the owner said on 2026-12-21:
   "Use Win vm locally anyway.
   The rule says only "prefer".
   And enhance the rule."
   Until 2026-12-25 the line was 60%.
   That night programs here waited for the disk 72% of the time and for the processor 22%,
   so whoever looked at the processor saw room that was not there.
   The owner:
   "Change the 60% rule to 50% and make it explicitly spell out disk (as in `busy`) too."
   `busy` is the share of time a disk has work to do,
   the `%util` of `iostat -x`.
   Half an hour later the owner added the work itself to what is looked at:
   "Change the 50% rule to also send out when someeething would push a resource hereee over 75%."
   [What had filled the computer that night](../decision/owner-answers-of-2026-12-25-on-the-overloaded-computer.md).
- `SNB`:
   The limits for this computer were read backwards.
   The owner,
   2026-12-25:
   "subagents are not to be blocked from starting by the rule,
   because a competent subagent would know to follow the rule too and send work to the cloud.
   And I'm seeing many agents interpreting that rule backwards,
   holding on starting subagents but not holding on running more (bash) things on this pc."
   And minutes later:
   "And work should always go on,
   because we have ( soon to be 3 vendors) in mvm."
   "And mvm's stuff are turing complete."
   Beam,
   Google Cloud and AWS rent machines with graphics cards too.
   So a thing stays here only for this very hardware:
   a connected device,
   or a timing that is about this computer.
   One large build on an idle computer passes the first line and would still fill it.
- `CPF`:
   The owner,
   2026-12-25:
   "And the cpus we ask for should be suited for each task."
   A first message to the sessions then said to ask for what a job uses,
   and the owner answered:
   "that's not the full picture.
   Sometimes it's better to ask for a stronger machine because it finishes faster and therefore drains less compute and money overall."
   Measured before that:
   77 machines at Google in two hours,
   6,195 processor-minutes rented and 1,996 used.
   Low use alone does not say which size was wrong:
   the idle part of a compile's machine is its setup,
   which a smaller machine would not shorten,
   while a job that waits for a person idles on any size.
   Time times price of the whole job tells them apart.
- `NDF`:
   The owner,
   2027-01-01,
   on 127 files that only the music player's release uses:
   "My impression:
   Even the music player shouldn't need these scripts.
   Maybe we are overcomplicating the release process too."
   And:
   "How can we prevent this from recurring?"
   All of them were written in December 2026.
   A linter rule against shell in workflows named only the way out,
   a TypeScript program,
   so one commit made 8,254 lines of programs and tests out of 1,298 lines of workflow.
   Then an agent was about to move them all into a package of their own,
   after measuring what they import and not whether anybody needs them.
- `TBG`:
   The owner,
   2027-01-02,
   asked whether big packages should keep choosing single test files:
   "large packages who wants to run fewer tests should be split apart anyway."
   And,
   on a sentence that sounded as if Pants did the splitting:
   "Packages code and whatever should be split."
   The programs that picked test files had 3,500 lines
   ([decision](../decision/pants-decides-which-checks-run-and-remembers-what-passed.md)).
- `RNT`:
   The Git wrapper's rented gate leaves its machine up after a run,
   because its images shorten the next one.
   The owner said on 2026-12-22:
   "On rented machines:
   Destroy as soon as idle",
   and "Spot's reclaim risk raises with time."
   A machine kept for later costs money and may be gone when it is needed.
   A machine for a whole task waits between its runs since 2027-01-01,
   and is not a spot machine for that reason
   ([decision](../decision/a-rented-machine-that-stays-for-a-task-is-not-a-spot-machine.md)).
- `OMT`,
   `NSP`:
   The owner,
   2027-01-01:
   "Whenever we want some persistent machines to do everything
   (this wording is vague but you get what you mean now
   but agents wouldn't get what this means if you keep this exact wording),
   no spot.
   Otherwise,
   auto."
   Until then an agent rented a machine for every test run and built everything from nothing on it,
   five times per task at the median.
- `PVQ`:
   A summary reads as a placeholder left in the draft.
- `QRX`:
   Transcript prose may go unread.
- `QCR`:
   Declared field names like `apiKeyEnv` hide the source.
- `CB1`:
   A failed tool is not a failed capability.
- `GC2`:
   They hide ignored files.
- `NHX`:
   Any sense of hurry lowers the work.
- `PWT`:
   `pgrep --full` matches its own shell,
   and PID 1 never exits.
- `BGL`:
   A leftover loop keeps its worktree locked.
- `EDR`:
   Parallel tool calls may run in any order,
   so the command can see the file from before the edit.
- `RGP`:
   `-r` silently rewrites matches in output;
   without a path `rg` may read stdin.
- `ATH`:
   Reboots wipe `/tmp` and the scratchpad;
   trust checks reject group and other bits;
   the device behind `/tmp` is unknowable.
- `APQ`:
   Auto-push fires in third-party clones,
   and a worktree shares this repository's `.git/config`.
- `RNX`:
   `systemd-run` expands `${NAME}`,
   a whole `$NAME` and `$$` in its command before the shell reads it.
- `HXR`:
   Containers ignore their launcher's `IOWeight`.
- `NQH`:
   Other sessions load one and dirty the other.
- `RBT`:
   A reboot can make data on this machine's garbage SSD permanently unreadable.
- `RLW`:
   An empty variable widens what gets deleted.
- `VKI`:
   Key-down can cancel the caller before key-up,
   wedging desktop input.
- `CM6`:
   Nothing type-checks automatically.
- `NMJ`:
   Node runs TypeScript directly,
   and autofix runs have corrupted `.mjs`.
- `ST6`:
   Build tooling resolves them.
- `TY8`:
   `const` narrowing does not reach function declarations.
- `AP4`:
   Without it Unix falls back to `/bin/sh` and hangs.
- `TRV`:
   An unawaited lazy suite exits 0 while running nothing.
- `VB7`:
   Lint misses CommonMark emphasis edge cases.
- `ABR`:
   Open pages keep animating,
   and WebAudio unlocked by scripted clicks plays on system speakers.
- `MD1`:
   Text then reads without editor wrapping.
- `GLB`:
   GitHub turns each newline there into a line break.
- `MD8`:
   Otherwise the closing delimiter renders literally.
- `DL5`:
   Those break when targets move.
- `NHW`:
   The Git wrapper exists for that concurrency.
- `CPN`:
   `git add F` then `git commit -- other/paths` omits `F`,
   leaving imports unresolvable at that commit.
- `XSG`:
   A separate `git add` stays staged if the commit fails,
   and another session's commit then takes it.
- `OWK`:
   Leaks can endanger people or break networks.

### Rule details

#### Architecture decisions: why AD3 names concrete pattern only

AD3 is a narrow architecture rule:
prefer calling async functions directly over building descriptor objects that another interpreter executes.
It is not a shortcut license.
The earlier "apply YAGNI to architecture" clause compressed that intent into a slogan,
and agents misread the slogan as permission to skip verification,
tests,
documentation,
or design work.
`AGENTS.md` should name concrete forks agents face,
not broad slogans that can override other rules in practice.

#### Essential commands: why `bun test` is banned for this harness

`bun test` specifically:
never substitute it for a missing mise task.
The custom `@monochromatic-dev/test-harness-core` harness runs tests as a side effect of import,
so `bun test <file>` prints `PASS` log lines (from the harness)
and then reports `0 pass / 0 fail` (bun's runner finds no `bun:test` registrations).
The misleading summary suggests the run was broken when in fact every test passed.
Use `mise run //package/<path>:test:unit`;
if no such task exists,
run the file directly with `node <file>`,
matching the Node-based test task template.
A `PreToolUse` hook (`ccgr`,
source at `package/claude-code-plugin/source/src/handler/guardrail.ts`) blocks the call when configured.

#### Type system: why `const` narrowing does not reach function declarations

TypeScript does not propagate `const` narrowing into function declarations (both tsc and tsgo);
the compiler only extends flow analysis across `FunctionExpression`,
`ArrowFunction`,
and method/accessor closures,
because declarations are hoisted and could be called before the narrowing guard.
Fix:
use a helper that returns non-null (`function requireElement<T>(sel): T { ... throw ... }`),
or reassign to a new `const` with an explicit type annotation after the null check.

#### TypeScript: export-for-testability API seams

Built-artifact tests import package output.
Sometimes the right seam is a small helper factored from production code,
not only the top-level behavior.
Exposing that helper is acceptable because the package boundary is also the testing boundary.
Do not block the choice merely because it expands public surface.
Once exported,
treat it like normal supported API:
document it,
type it,
name it clearly,
and keep behavior stable unless intentionally changed.

#### Git cleanup and worktree safety reviews: the cli-git tool-cache allowlist

When the review touches `cli-git`'s linked-worktree guard,
account for the baked-in tool-cache allowlist
(`default_allowed_worktree_dirs` in `package/git-policy/cli/src/native/effective_target.rs`,
currently uv's git cache):
repositories whose git-dir resolves under an allowed dir bypass that guard,
so destructive git is not actually blocked there.

#### Command execution conventions: the bash-output path substitution

`~` in Bash tool output is a display substitution for the account's home path,
applied by the `bash-output-filter` hook,
plus stripping of the current cwd prefix.
It applies only at the start of a line,
so paths inside JSON or error messages are unaffected.
Filesystem values are unchanged;
this is display-only.
To skip the filter for one command,
include any blocklist trigger:
`eval 'your command here'` is simplest;
others are `export`,
`source`,
`$(...)`,
backticks,
`> file` redirect.

#### Command execution conventions: shell cwd does not persist (WCD)

A shell command's working directory is not reliably stable across calls,
and the instability is broader than the Bash tool alone:
any shell-running tool can have its cwd reset between commands.
It was first observed inside linked git worktrees,
where the cwd silently resets to the primary checkout between commands,
most visibly after a background task completes or a notification arrives,
and even after an `EnterWorktree` reports the session moved.
An unprefixed `mise`,
`pnpm`,
`git`,
or `bun` then runs against the wrong tree,
so a build or lint quietly targets the wrong directory and reports success for code that was never touched.
`Read`,
`Write`,
and `Edit` take absolute paths and are immune,
so file edits land correctly while shell commands drift,
which makes the mismatch hard to notice.
The preservation behavior turned out to be more unstable than the worktree-only framing suggested,
so the rule is now unconditional:
pin the target dir explicitly on every shell command,
by prepending `cd <abs-path> &&` or by passing absolute paths,
rather than trusting an inherited cwd.
In a worktree the pinned dir is the worktree absolute path.
This is the one place where the usual "avoid `cd`" and "never prepend `cd` to a git command" guidance is overridden,
because the working directory is unreliable rather than known.
The cue is being about to run any shell command without explicitly pinning its target directory.

#### Hazardous commands: the resource-exhaustion example set

The "may exhaust the host" set is broader than the destructive-command set:
anything that allocates much memory,
spawns many processes,
opens many file descriptors,
runs unbounded loops,
or consumes resources without a tight upper bound.
Examples:
stress harnesses and load generators (`mise run //:forge:stress`,
`pants --no-pantsd run //:test` with thousands of cases,
k6/wrk runs);
builds that fan out across many packages without concurrency caps;
benchmarks that allocate large blobs or fork many workers (`bun bench`,
`mitata` runs);
scenarios that loop over `git.packObjects` / `git.indexPack` or other heavy isomorphic-git ops;
subprocess fan-outs with no `--writers=` / `--concurrency=` ceiling;
anything that imports a server runtime that opens libSQL,
warms caches,
or schedules timers in a tight loop.

#### Simplification: max-lines split pattern examples

Remediate a max-lines violation by splitting:
re-export from `index.ts`;
move helpers to siblings (e.g. `crc32.ts`,
`headers.ts`),
constants to `constants.ts`,
types to `types.ts`.
Pattern examples:
`package/hyperscript/core/src/index.ts` (76 lines,
pure re-exports),
`package/llm/image-diff/src/index.ts` (75 lines,
pure re-exports).

#### Name the verification step: the inline-citation examples

Examples of a confident claim paired inline with what backs it:
"the bug is in `ci.py:851` (read the source)";
"the codebase has 158k TS LOC across 1,903 files (`tokei` output above)";
"express 4.x is supported (verified by reading the package's README at the cloned repo)".

#### Communication style: cite-the-right-source detail

The harness system prompt's rule sources include the Git Safety Protocol,
tool-use guidelines,
and format instructions.
A rule can sound like it lives in any source,
and a quick recall feels like enough;
it is not.
Failure shape:
writing "`AGENTS.md` says never amend" when "never amend" lives in the harness Git Safety Protocol;
the user asks "which line?
" and the grep returns nothing.

#### Communication style: AGENTS.md growth discipline

Never substitute "I'll keep it in mind" or any promise to a future self:
sessions have no memory;
rules persist only in `AGENTS.md`,
a skill,
or a hook.
The mechanism is monotonic by default (every unmet expectation adds rules),
leading to unbounded growth.
Counteract:
`AGENTS.md` should grow only when no existing rule covers the failure mode.

The rejected `/grill-with-docs` follow-through rule is an `AGENTS.md` growth example:
it is too narrow for every session,
and the cost of not adding it is at most one follow-up prompt from the user.
Record that rejection rationale here rather than loading a bespoke rule into every agent context.

#### Proactivity calibration: the git-commit guardrail example

The git-commit guardrail typifies the harness "too proactive" defaults this project overrides:
"It is VERY IMPORTANT to only commit when explicitly asked,
otherwise the user will feel that you are being too proactive.
" The same calibration applies to every similar default.

#### Measure-vs-ask: measurement recipes

- Codebase size:
   `tokei` or `find . -name '*.ts' | xargs wc -l`
- Build time:
   `time mise run build`
- Test count:
   count test files or run with reporter
- Dependency count:
   `pnpm ls --depth=0` or count entries in `package.json`
- Fix complexity:
   read the src code path that would change
- User commit cadence:
   `git log --format='%aI' --since=<date> | cut -dT -f1 | uniq -c` for commits-per-day distribution
- Daily commit span (proxy for working hours):
   per-day min and max hour from `git log --format='%aI'`
- Defect-recovery rate:
   count of `revert`/`regression`/`fix.*broken` commits over total commits in the window
- Concurrent-session evidence:
   compare `git log --since=<conversation-start>` timestamps against this conversation's UserPromptSubmit hook times

#### Name the verification step: search-result failure modes

Every search result carries two claims:
(a) the search ran correctly,
(b) the lines you're seeing are the matches.
Both can fail silently.

Zero-match silent failures:
invalid `--type` argument (e.g. `rg --type tsx`,
where `tsx` is not a registered ripgrep type;
the `ts` type already covers `*.tsx`);
wrong path or glob excluding the intended files;
`2>/dev/null` masking the actual error message;
stale or empty target dir;
stdin-reading mode triggered by missing path argument (see "Before running a command").

Non-zero-match silent failures (same shape,
opposite direction):
`head -N` truncating before later files have a chance,
where one noisy file consumes the cap and buries everything alphabetically later (remove or raise the cap,
or surface that the result is truncated);
denylist filters (`rg -v 'a|b|c'`) hide whatever you forgot to keep
and discard whatever you forgot to include (prefer allowlist patterns:
a positive shape like literal `' cat '` with surrounding spaces for prose-form English usage of a word
that is also a shell command);
`-l` (filenames only) hides the context needed to tell real matches from noise (default to full lines,
switch to `-l` only after confirming the noise cost is concrete);
narrow `--type` on the first pass feels thorough but skips matches in unexpected file kinds (widen first).

#### Third-party libraries: investigation and replacement-audit detail

The source-clone investigation rule,
cloned-repo modification boundary,
troubleshooting write-up gate,
and `.out-of-scope/` upstream-filing check now live in the `troubleshooting-doc` skill.
Replacement-audit depth now lives in the `choosing-technology` skill.
They fire only during external-tool diagnosis or technology selection,
not every session,
so `AGENTS.md` retains only immediate API and CLI lookup rules.

#### Third-party libraries: the `.out-of-scope/` upstream-tracking exemptions

`.out-of-scope/` lists external-tool bug classes that still get a `doc/troubleshooting/<topic>.md` writeup but no
upstream GitHub issue,
because filing one is wasted effort here.
The `troubleshooting-doc` skill carries the active check;
examples here explain why entries exist.
Examples include:

- Claude Code (`.out-of-scope/claude-code-upstream-bugs.md`):
   upstream very unresponsive,
   so tracking issues produce clutter without changing the outcome;
   encode the workaround as a rule in `AGENTS.md` instead.
- JSR (`.out-of-scope/jsr.md`):
   the workspace consumes no JSR-hosted packages (`doc/philosophy/tool-choices.md` covers tool selection),
   so install-path bugs there do not affect it.
- `bun install` (`.out-of-scope/bun-install.md`):
   the workspace uses pnpm as the package manager,
   not `bun install`,
   so those install-path bugs are never hit.

#### Choosing technology and vendors skill: the encoded checklist

The `choosing-technology` skill encodes context-fork questions,
the six vendor vetting layers (layoffs,
reviews,
outages,
funding,
signup friction,
security),
the open-source default,
constraint-fit before stack-fit,
replacement parity audit,
the alternative survey rule (name at least two with rejection reasons),
and the `doc/decision/<project>.md` maintenance rule.
The available-skill description supplies the trigger;
the enumerated detail lives in the skill.

#### Before claiming inability: how each manual-action bridge works

GUI clicks:
`agent-browser` drives most web UIs;
the repository's nested compositor isolates native Wayland UI tests;
application HTTP/IPC surfaces bridge authorized live UI;
a caller-independent broker owns global virtual input through key release.
The host uses native Wayland,
so X11-only `xdotool` cannot bridge its application input.
A direct `ydotool` caller sends key-down and key-up separately.
If injected input cancels that caller,
the persistent virtual device retains the pressed key until `ydotoold` restarts.
See [`doc/troubleshooting/ydotool-interrupted-key-release.md`](../troubleshooting/ydotool-interrupted-key-release.md).
"Click" usually has a keyboard shortcut to synthesise,
or a backing HTTP/IPC endpoint that bypasses the UI.
Interactive auth:
scripted with `expect`,
or skipped via API tokens.
Hardware activation:
almost always a CLI.
`AGENTS.md` keeps the one-line token index (the tools to reach for);
this is how each one substitutes for the manual action.

#### Verify on a throwaway: why a guard test needs a throwaway

When the behavior under test is whether a guard blocks a destructive operation,
running that operation against real state means a broken guard (the exact failure you are testing for) damages real
state,
while a passing guard tells you nothing a throwaway would not have.
So build both the allowed case and the rejected case as fixtures.

#### Measure-vs-ask: categorical-dismissal examples (QF1)

Categorical dismissals that feel like recall but are one search away:
"the project doesn't use X",
"X doesn't apply here",
"X is already handled by Y".
These overlap the hedge-phrase list;
QF1 keeps the rule (measure assumed facts,
cite inline) while the examples live here and in the hedge section.
`AGENTS.md` and tsconfig count as confs where X may be wired up.

#### runbook skill: the encoded sections and rules

The `runbook` skill encodes the required sections (Setup,
Steps,
What to check,
Restore),
the bold-every-UI-element rule,
the expected-outcome-per-step rule,
and the exact-strings-not-paraphrases rule.
`AGENTS.md` keeps the "invoke it for any manual-action document" rule and the canonical example path.

#### Match action scope to the request verb: the security-alerts example

"Decide which security alerts we can fix immediately" is triage;
the deliverable is the categorized list.
Applying the fixes is a separate decision the user has not yet made;
surface a concrete proposal and wait for green-light.

#### Package completeness: the sync/async test example

A test file covering sync matchers but skipping async matchers is the same as no async tests;
the bug ships silently.

#### Enforcement mechanisms: why hook existence is not in AGENTS.md

When a deterministic check tells the writer about a violation,
put the instruction in the diagnostic and leave it out of `AGENTS.md`.
Linter messages count.
Keep the parts that require judgment or that the check misses.
The [scope of just-in-time notices](../decision/markdown-section-titles-and-just-in-time-notices.md)
also covers command wrappers and hooks.
For `RT1`,
"named paths other than repo root" preserves the search-scope restriction.
Deleting only the enforcement clause would leave "named path",
which could be read as permitting the repository root.
For `RGP`,
keep the replacement-flag explanation because an agent can resolve ripgrep directly.
Regenerate `CLAUDE.md` through file-enforcer after changing its `AGENTS.md` source.

Avoid adding an always-loaded rule announcing that enforcement details are being withheld.
The implementation remains inspectable,
and this documentation edit makes no claim of measured improvement in agent behavior.

`AGENTS.md` deliberately does not expose the existence of Claude Code hooks,
not merely their names:
the stop hook (`ccsr`) enforcing hedge-phrase and trailing-question rules
and refusing stops that state says another turn could still advance,
the PreToolUse guardrail (`ccgr`),
the roadmap PostToolUse type-check.
Flagging the machinery at all lets agents game the surface pattern
(swapping one hedge for a novel one that passes but carries the same epistemic gap)
and reframes an internalized rule as an external gate to dodge.
The rule the agent must own stays (the hedge-phrase list);
the fact that a hook backstops it is omitted.

`ccsr`'s forced-continuation detector was the one exception to that reasoning while it read none of the response text:
there was no surface pattern to swap,
so knowing it existed could not help an agent rewrite its way past it,
and satisfying it meant doing the work.
Since 2026-10-18 it asks Luna what situation the final message describes
(announces a next step,
waits on background work,
waits on the user,
pauses,
or is closed),
so it now conditions on wording too,
and the reasoning for not naming it applies again.
Two properties keep it from being a pure wording gate:
the state-based releases (depth limit,
no tool call since the last block) still read no text,
and a background wait is blocked only when no background task is running and the turn's transcript lacks host
evidence of a live peer session,
which is state the agent cannot rewrite.
Every other detector conditions on wording,
which is exactly why naming them would let an agent rewrite around them.

It is not unbeatable,
and the way it can be beaten is worth naming rather than leaving implicit.
The depth guard that bounds the chain also bounds the enforcement:
an agent that produces nothing useful for enough consecutive blocks exhausts the limit and is then allowed to stop.
So the detector cannot be defeated by rewording,
only by outlasting it,
which costs the agent every one of those turns
and leaves the whole run in the transcript.
That tradeoff is deliberate:
an enforcement with no exit is an unbounded loop,
and the bound has to sit somewhere.
The rule it backstops (`PXQ`) stayed in `AGENTS.md` and was measured failing there for a month,
which is the evidence that an internalized rule needs a gate when the model will not own it:
`doc/troubleshooting/claude-code-opus-5-premature-turn-end.md`.
The trailing-question rule is dropped from `AGENTS.md` entirely rather than reworded:
"ask via the question tool,
never end on a bare question" restates standard harness behavior the `AskUserQuestion` tool
and its description already carry,
so it fails the Purpose test for non-obvious project knowledge.
Exception:
the `bash-output-filter` `~` substitution stays named,
because its observable effect (line-start paths rewritten in tool output) must be understood precisely to debug paths,
and it carries no gaming risk.
Hook identities and implementation details otherwise live only in this doc.
This follows the same principle as the "Runtime environment checks" rule in "What does not belong":
passive text in `AGENTS.md` is weaker than an active hook.

#### Before claiming inability: the document-pointer worked example

A ToS that says "Services are governed by separate subscription agreements,
not these Website Terms" points at a separate document where the substantive provisions live;
fetch it before drawing conclusions about its contents.

#### Linting: why the oxlint-disable placement matters

The disable goes before the TSDoc so the TSDoc remains the immediately preceding comment.
The enable goes on the very next line after the declaration;
leaving a disable open longer than necessary silences unrelated violations.
`// oxlint-disable-next-line` applies only to the literal next physical line,
so placed between TSDoc and declaration it lands on the TSDoc and the suppression is lost;
use the block-level disable + enable pair wrapping TSDoc and declaration tightly instead.

#### Simplification and Unbounded input: why no recursion or accumulator over linear input

JS guarantees no tail-call elimination (V8 has none),
so recursion whose depth tracks input length is a stack-overflow bug at scale;
accumulator recursion (`acc + c`,
`[...acc, x]`) is additionally O(n^2) because each step rebuilds the whole string or array.
A loop,
or a regex being removed,
must therefore become a single linear pass (`map`/`filter`/`reduce`,
`for...of`,
or one counter loop in O(n) time and O(1) extra stack),
never recursion over a string or flat array.
Recursion is safe only for bounded structural walks (AST,
tree,
grid,
filesystem) whose depth tracks the data's nesting.
The trap is the degenerate spine:
a member chain (`a.b.c`),
call chain,
or left-associative operator chain (`a + b + c`) nests once per operand,
so its depth equals operand count and tracks length,
not nesting;
before recursing over any tree,
ask whether it can degenerate into a spine on large or adversarial input,
and if so flatten iteratively with an explicit work-stack.
A removed regex carries an extra hazard:
a backtracking pattern can be superlinear (the ReDoS this ban guards against),
so the replacement must prove O(n) on its own merit for attacker-controlled or unbounded input,
not inherit linearity from the regex.
Post-mortem of this exact misapplication:
`doc/audit/chain-flatten-skewed-tree.md`.

#### Simplification: the `.rs` max-lines budget

The `rust/max-lines` rule (`monochromatic-lint`) counts only code lines:
blanks and comments are excluded via the real lexer,
so the dum-dum-non-ts comment style does not consume the budget.

#### Variables and values: why the no-function-root-let escapes are sanctioned, not dodges

`let` inside `ForStatement.init` is exempt,
so a counter `for (let i = 0; ...)` loop is the sanctioned tool for an indexed or lookahead scan,
not a rule to dodge.
The helper-shape allowlist suppresses the report when a function ends in `return <local-binding>`,
which is why extracting such a helper is a clean remediation rather than a workaround.

#### Variables and values: why magic-number policy lives in the lint config

`no-magic-numbers` ships with `detectObjects: false` (`package/config/oxlint/src/rule/style.ts`),
so a numeric literal used directly as an object-literal property value is never flagged by the tool.
The former `AGENTS.md` rule restating this check was deleted in the 2026-09 optimization:
`denyWarnings` makes every `no-magic-numbers` finding fail,
and the config is the one source of truth for its exemptions.

Failure that shows why the config,
not a plain-language rule,
must decide:
a redesign of `package/wc/app/src/styles-colors.ts` extracted five inline `l` channel values inside
`cssOklch({...})` calls (e.g. `l: 0.16,`) into standalone named constants (`L_BLACK`,
`L_NEAR_BLACK`,
`L_MID`,
`L_NEAR_WHITE`,
`L_WHITE`),
each referenced exactly once,
on the assumption the linter required it.
`detectObjects: false` had already exempted that exact pattern for months (since commit `3515cd5cb`),
so the extraction served no lint-compliance purpose and added five single-use constants of pure ceremony.

#### Security: why source escapes are not portable across a syntax boundary

A Markdown `\<`,
a shell quote,
JSON escaping,
URL encoding,
or regex escaping makes text safe only in its own grammar;
carried into another language it is either inert or actively wrong.
The destination grammar is the only authority,
so normalize source semantics as needed
and encode for the exact destination subcontext at the final interpolation boundary.
The rule reaches every text-emitting transformer:
serializers,
code generators,
formatters,
autofixes,
docs generators,
renderers,
CLIs,
and tests.
Happy-path formatting and idempotence tests are not enough;
the adversarial boundary cases are where the boundary actually breaks.

#### Third-party libraries: the unforked-upstream-clone exception mechanics

The `troubleshooting-doc` skill's exception is a disposable prototype clone created solely to test or prepare an
upstream-fix patch diff,
made only after origin verification and run without exposing credentials or this repo to third-party scripts.
That narrowness (disposable,
origin-verified,
credential-free) is what keeps it from eroding the `troubleshooting-doc` no-modify rule.

#### Verify at the user boundary: why the resource-gated check runs first (URF)

A verification that depends on a resource the user just made available (a connected device,
a running service,
a live login,
temporary access,
physical hardware) is time-limited in a way ordinary work is not:
the resource can vanish (unplugged,
timed out,
revoked) while you do something else,
and then the check is no longer possible.
So it runs before unrelated work and before other parts of the same task.

The trap is the "these are all part of the same task" rationalization:
a scope expansion ("do all of X too") or a long multi-item task list feels like a license to keep working through the
list and leave the resource-gated check for the end.
It is not.
The resource's availability window,
not the task-list order,
decides what runs next;
finish the resource-gated verification end to end before starting the next unit,
even when that next unit is nominally in scope.
And "done" means the resource was actually exercised,
not that the code that would use it was written.

Failure that produced this rule:
given "my Android device is connected" plus a scope expansion to instrument every Rust crate with tracing,
the on-device logcat verification was deferred behind the desktop,
linter,
terminal,
forbidden-strings,
and forbidden-regex crates and left for the final verification pass.
By then the user,
assuming the check was already done,
had disconnected the phone.

On 2026-11-28 the rule was widened from verifying a provided resource to using it.
The owner had provided OVHcloud keys so that guests could run there,
two billed runs failed,
and the session put a design proposal and its reviews in front of the third run for three hours
while it kept starting guests on this machine.
The owner asked why,
and chose the wording `URF` has now:
the resource is verified and then carries the work it can,
and neither a grown scope nor a design question defers that.

#### Documentation standards: why WR5 bans positional references

Positional pointers ("above",
"below",
"the previous section",
"as noted earlier") go stale silently when content moves:
lines get reordered,
files split apart under MXL/MXR (MXR and RDC:
retired from `AGENTS.md` 2026-09-29;
`rust/max-lines`,
`rust/require-rustdoc` and `MXL` now),
headings get renumbered,
or a doc gets promoted out of a package under DL1.
A name-based reference (rule tag,
heading text,
file path,
symbol name,
dependency name) survives every one of those moves,
because it does not depend on where the referenced content currently sits.
The rule reaches TSDoc and code comments,
not only markdown prose:
this is the exact failure fixed in `package/terminal/app/Cargo.toml` and `package/music-player/desktop-app/Cargo.toml`,
where "the slint dependency above" became "the slint dependency in this file".

#### Before claiming inability: why one failed probe is not proof of absence (RPB)

Connect-gated and authorize-gated resources report empty until they are reconnected,
authorized,
or the server is restarted:
an empty `adb devices`,
a refused connection,
or a 404 is consistent with both "absent" and "present but not yet established."
When the user has stated the resource is there,
the probe disagreeing with them is weak evidence,
not a verdict.
Re-probe,
and ask the user to reconnect,
re-authorize,
or restart it,
before concluding it is unreachable or moving on.

Failure that produced this rule:
an empty `adb devices`,
run once,
was read as "the sandbox can't reach your device,"
when the device was merely unplugged or unauthorized at that moment;
a single reconnect by the user made it appear immediately,
and the on-device verification then succeeded.

#### Architecture decisions: the clearnet leak behind OWK

OWK keeps a concern that spans components inside the owner the user named or approved,
and its trigger names the three moments such a leak can pass:
designing,
briefing,
and merging.

Failure that produced this rule (issue #1819,
2026-10-31):
the user asked "Make our wg auto make update traffics go through clearnet",
which named the `package/wg/*` tools as the owner.
The coordinating session's brief proposed that the toolchain re-execute itself into the slice the wg exemption watches,
framed as a suggestion ("The likely shape is ...").
The worker built it in both the TypeScript toolchain and `mpm-shadow`,
and the merge review checked only that traffic from the slice left the tunnel,
not which component decided.
The user's correction:
"mpm-shadow should never determine itself goes through clearnet.
Our wg set of pkgs should determine that!"

The severity sentence carries the two harms the user named:
a tool routing around a VPN on its own can expose someone whose safety depends on the tunnel
("Imagine somewhere where if some people detect you're accessing crates.io you're paid a visit"),
and the bypass route can itself fail on unusual networks.
The user rejected "Tunnel leaks" as too specific,
so the sentence speaks of leaks in general.

"Named or approved" excludes an owner an agent adopted and recorded on its own,
which `QGR`'s "adopt + record unasked" would otherwise let it quote back as authority.
Approval means the user accepted the ownership itself:
approving a release that carries a design is not approving who owns the concern,
and that release approval is how the self-placement nearly shipped in `mpm-shadow` 0.2.1.
"Cross-component" keeps the rule from asking who owns every helper inside one package.

How the wg tools present their bypasses (warned on every start,
no toggle,
always enforced) is the user's policy for those tools;
it lives in their READMEs,
not in `AGENTS.md`.
The interview that settled this wording is recorded in `doc/planning/agents-md-ownership-and-brief-rules.md`;
the rejected drafts `CWN` and `LKF` are reserved codes.

#### Before briefing an agent: why a task past one hour is split again (A1T)

The owner,
2026-12-16T22:46:05-05:00:
"No subagent should run that (this) long.
If something is projected to run >1h,
we're not breaking down the task enough."

The whole `before-enter` program had gone to one agent as one brief:
rule files,
conditions,
groups,
command splitting and the command line together.
It ran for 77 minutes,
held thousands of lines uncommitted for most of them,
and told of an accidental push only in its final report.
Its successor got the hooks of three shells and their tests as one task and was on the same course.
A shorter task commits sooner,
reports sooner and can be looked at before the next one builds on it.

#### Before briefing an agent: why a task is tested by halving it, and one run goes first (A1T, FBR)

On 2026-12-24 a session cut 3055 clusters of a duplicate-code report into lists of up to 50,
gave each list to one agent,
and called a filled list one result.
The skill was loaded,
the brief had one result and one check,
and every run stayed under an hour,
so `A1T` as it stood was met word for word.
One agent judged 50 clusters of 43 kinds in 36 turns,
and the defect it found first had a wrong explanation and a remedy that would not have worked.
The owner:
"Didn't you break the rule of one subagent one thing?",
and later:
"And the existing one agent many things work has to be discarded."

Naming the kinds of work that slip into one brief had not held before,
and this was another kind.
So `A1T` now asks a question that fits any work:
what is lost when half of it goes to another agent.
Nothing is lost between two unrelated clusters.
Something is lost in a long review,
which judges changes that interlock,
so that stays one task.

`FBR` is about the second mistake.
The session counted rows,
checked a few claims it had picked,
said the trial had passed and started 62 more runs,
while the run on the most common kind of code was still going.

#### Writing a rule: why only its characters are limited (RLM)

`RLM` held a rule to 50 words and 200 grapheme clusters.
On 2026-12-24 the owner typed "Also remove the 40 words limit."
and,
when the session began to drop both halves:
"No,
do not drop the 200 grapheme clusters limit."
So a rule has no word limit,
and its length in grapheme clusters is what counts.
The owner then asked that the rule "also say broken caveman English is fine",
so a rule short of room drops grammar before it drops meaning.

#### Every reply: why a made-up word is explained (VHI)

In the same work the session wrote of "batches" and a "review queue",
and the owner answered:
"Batches?
Review queue?
Sorry,
I don't follow."
`VHI` had asked for plain words in handoffs only.

#### After a failure: why an edit has to fit the step that went wrong (GAP)

The session first proposed a rule about asking before spending money.
The owner answered:
"No,
what?
That's not the issue here.
Money well spent is money well spent."
Its other edit named copied code as one more kind of task.
Neither would have stopped the next failure of the same sort.
`GAP` now asks whether the edit would have.

#### Before briefing an agent: why code, vetting and records are separate tasks (A1T, 1FA)

The owner,
2026-11-13,
as a brief was being written with a merge,
a test fix and a possible second branch in it
(`doc/decision/cli-git-wrapper-owner-answers-2026-11-13.md`):
"Avoid giving any one agent 2 things at once,
or giving them one different thing after another."
That became `A1T` in `AGENTS.md`,
and the size pass of 2026-12-17 (`538353edbb2`) moved it into the skill that briefing sessions load.

On 2026-12-19 a session briefed a Pi writer with "piece one" of a new command:
the call path,
vetting `cargo_metadata` for `rust-catalog.toml`,
and a note in the design proposal.
Another brief asked for a repair package and a troubleshooting record together.
The skill was loaded when both were written,
so the rule was in view;
its words let "one task" stretch to a bundle with a shared name.
The owner,
2026-12-19T05:06:22+00:00:
"Hey what happened to one thing per subagent?
Your "Piece one" is more than one thing."
and then:
"Can you tighten AGENTS.md ?"

`A1T` now says what one task is,
a deliverable that one check shows done,
and names the three kinds that slipped into one brief.
A dependency's vetting decides whether the code may use it,
and a record says what the code does,
so each has a check of its own and finishes at its own time.
The half about fresh agents became `1FA`,
because the tightened `A1T` would pass the length limit of `RLM`.
`1FA` also says what the 2026-11-13 record already did:
an author sent back to answer the review of its own change is still on its one task.

#### Before briefing an agent: why the split is checked right before the start (A1T, K1T, 1HR, H1R)

The owner,
2026-12-23T02:38-05:00:
"Strengthen the rule about one thing one subagent and one hour one subagent."

It was the fifth time since 2026-11-13,
and as on 2026-12-19 the skill was loaded and the rule in view when it was broken.
One brief had asked for a recipe,
images for libvirt and Podman,
their tests,
trial runs and the documentation;
the run ended at its turn limit after 118 minutes with eight files uncommitted,
and the session resumed it with five more tasks.

The times of the twelve runs that had ended that night show the cause.
Eight had one task each and took 11 to 56 minutes.
The other four had several and took 76,
83,
83 and 118 minutes.
Each had been started with `--wall-seconds` far past an hour,
so nothing stopped them.

Stricter words alone had not held,
so the rule now has a step at the moment of the start:
the skill asks for the result and its check as one sentence before the prompt is written.
`1HR` puts the hour into the command,
`H1R` says what becomes of a run that reaches it or gains a second result,
and `K1T` names the kinds that keep slipping in,
now with trials on real machines and lint errors.
The first line of the skill's description carries the rule as well,
because that is what always loads.

Asked whether the start program should refuse a time limit above an hour,
refuse it without a reason,
warn or do nothing,
the owner chose "Warn" on the same day,
and a few minutes later:
"Sorry,
I changed my mind.
Use a flag instead.
--no-enforce-... ,
otherwise refuse."
So the start commands refuse such a limit and name the flag,
as the Git wrapper's policies do.
The refusal found that the driver's own defaults broke the rule:
a batch entry without a limit got two hours,
a review four,
and a fix or a send-back six.
They are the hour now.

About warnings in general the owner had said:
"JIT warnings get agents to follow very well.
We don't need to question their sufficiency."
That stands for other rules:
a warning at the moment of the act is taken as enough where the owner asks for one.

#### Before declaring work complete: why a flag's name holds no number (MGN)

The owner,
2026-12-23T02:47-05:00,
about a first name of that flag that had the hour in it:
"cli flags shouldn't contain magic numbers."
A name with the value in it is false as soon as the value changes,
and every script that uses it has to change with it.
So the flag is `--no-enforce-task-time-limit`,
and the hour stands in one constant that the messages read.

#### Pre-response checklist: why code may change under its reviewers (MWR)

The owner,
recorded 2026-12-17T00:06:01-05:00:
"You'll inevitably find things to change while adding comments,
so don't hold back yourself from changing things and just notify the reviewers."

It was said while the comments of `package/before-enter/cli` were being written and a review of it had started.
Writing down what a step is for had already shown code written several times over,
a crash on characters of more than one byte and a file written at every Enter.
Holding such changes back until a review ends leaves known faults in place,
and a reviewer who is told what moved loses little.
PX1 told agents not to change the inputs of a running verification.
That still holds for a command,
whose result means nothing once its input has changed,
so its sentence now says so.

#### When documenting: why history stays out of what is read often (HZH)

The owner,
recorded 2026-12-16T23:35:48-05:00:
"History doesn't belong in the skill itself.
Add an AGENTS.md rule to say history doesn't belong in read hotspots."

The first wording listed the places known that day (`AGENTS.md`,
skills,
briefs,
READMEs).
The owner:
""read hotspots" shouldn't be limited to just what you think are today and written in."
So the rule names the property and no list:
what is read often is a hotspot,
also when it is a kind of file,
a message or an output that does not exist yet.

A sentence about who decided something and when,
or how often something went wrong,
costs every reader attention and changes nothing in what they do.
The same sentence is worth keeping for whoever asks why a rule exists,
so it goes where that question is answered,
such as `doc/decision/`,
`doc/troubleshooting/`,
or this page for rules of `AGENTS.md`.
The first case was `.agents/skills/dum-dum-non-ts/SKILL.md`,
whose history is now `doc/decision/comments-and-constructs-in-non-typescript-code.md`.

#### Before briefing an agent: why BRQ quotes sources and demotes derivations

On 2026-10-31 (issue #1819) three instructions reached workers in the coordinating session's own wording:

- The clearnet mechanism,
   already framed as a suggestion ("The likely shape is ... for example ..."),
   was built as written.
   OWK,
   firing at brief time,
   rejects that design;
   BRQ makes such ideas revisable rather than binding.
- An opt-in,
   off-by-default,
   fail-closed policy for the wg bypasses,
   inferred from the user's remark about severity,
   went to a worker as a requirement.
   The user's actual policy was the opposite.
- A note told a worker to name "0.2.0's archive per the bootstrap design".
   The bootstrap decision says "a prebuilt `mpm-shadow` archive with its SHA-256 in the lock" and names no version;
   the worker wrote a tag-pinned request that `PIN` forbids.
   A citation sat beside a paraphrase that contradicted it,
   which a quote would have exposed.

So requirements are only what the user said or decided,
quoted with their source,
and "notes" covers mid-task corrections,
since the third instance was a note rather than a brief.
Derivations are suggestions because the opt-in policy was presented as following from the user's words.
The policy clause closes the relabel path:
without it,
a coordinator could send "Suggest making every bypass opt-in" and let a worker build it.

Considered and not chosen:
tightening `ASK` to "ask before acting on them or briefing an agent with them",
defining "settled" in `QGR`,
and a policy-versus-scope clause in `VR2`.

#### Measure-vs-ask: why TVC allows no absolute time as a finding

On 2026-11-13 a session measured an upstream library's parse cost and wrote its results as medians in milliseconds,
and held a test run back so that a timing run would have the machine to itself.
The owner's correction:
"You should always assume the machine doesn't just have you using it and all timings are unpredictable
and cannot stand on their own and comparative timing is better."

Other sessions' agents and builds run on this machine all the time,
so the same code measured twice in one hour differed by a quarter in single rounds and more.
An absolute time therefore says how busy the machine was as much as how fast the code is.
A ratio between two arms run one after the other in the same round carries that load on both sides,
and its range over the rounds shows how far it can be trusted.

The rule already beside it,
`QNB`,
asks for the spread of unchanged input before two measurements are compared;
the rule on a quiet host among the hazardous-command rules says never to wait for one.
Neither says what form a reported result takes,
which is what `TVC` adds.

Considered and not chosen by the owner the same day:
a rule to time and test only on the runtimes this repository runs on,
proposed after the same session had timed on Deno alone.

#### Measure-vs-ask: why DSK judges disk work by its calls

On 2026-12-23 a session reported that the music player's desktop app shows a library of 5,000 tracks
in 55 ms with its new file and in 89 ms without,
and briefed writers to keep things "as fast as today on a fast disk".
The owner's warning:
"Be very careful about perf masking on desktop:
This computer has an enterprise SSD,
and our cloud VMs use enterprise SSDs too."

Such a drive answers a forced write from its protected memory and a small read in well under a millisecond,
so code that waits for the disk in the wrong place looks fine in every measurement made here.
The same day's reading of the player found one:
the thread that fills one second of sound wrote its session file with an `fsync` at each change of track
while the music folder could not be written.
A busy hard disk can take longer than that second.
The owner's answer to it:
"That fsync is unnecessary."
So the first question about a costly call is whether it is needed at all,
before moving it to another thread.

What carries over to another disk is the number of calls,
the thread that makes them and what waits for them.
`strace` counts them,
and its `--inject` option delays them for the traced process alone,
which is no load on the machine.

`TVC` asks for a ratio to a control in the same round.
On this drive both arms are fast,
so the ratio hides the same thing.

#### Measure-vs-ask: why speed has automatic tests, and where they run (HFM, SPB, TRW, FBW)

async-prompt `0.1.0-alpha.9` to `0.1.0-alpha.11` painted each late segment half a second late in bash
whenever Linux named bash's wait for a key anything but `do_select`.
The delay was a fallback written on purpose.
Its test asserted that the segment arrives,
and passed.
This computer's kernel gives the known name,
so no ordinary run here reached the wait;
an outside review on a different kernel found it on 2026-12-23.

The owner wrote that day:
"This is part of why automatic performance testing is so important."
Then on where it runs:
"You'd have to do gh CI or rented machine for consistent perf."
Then,
on a draft of `TRW`:
""alternating" is fine-ish on this machine,
gh ci or rented machine is when you want consistent perf."
Asked to confirm,
the owner accepted that taking turns here shows which version is slower,
and that automatic tests,
which need the same numbers from run to run,
run on GitHub CI or a rented machine.

Two drafts were sent back.
`HFM` first covered "whatever a person waits for",
which the owner called too narrow;
it now covers everything we build.
Offered processor,
memory and disk use as well,
the owner chose speed only.
`FBW` first listed "fallback,
grace period,
retry,
poll",
which the owner called "Too jargon-ish."

`SPB` came on 2026-12-31,
when the ordinary Rust tests lost `--release` and the tests of speed were to keep it.
The owner asked whether those should not be checked only on releases.
[The decision](../decision/speed-tests-run-on-every-build-that-is-handed-out.md) adds the builds from `main`
that are installed here without a release.

#### Before editing code: why an fsync needs a reason (FSY)

On 2026-12-23 the owner read about an `fsync` in the music player's session file and answered:
"That fsync is unnecessary.",
and then:
"In fact,
as a general observation,
most fsync in most software is unncessary."

An atomic rename already keeps a crash or a kill from leaving half a file.
What an `fsync` adds is only for a power loss,
and for finding out that a write failed where nothing else says so:
a full SD card on Android accepts every write and refuses the `fsync`.
A cache that can be made again,
a last position or a notice that was shown needs neither.
Its price is hidden on this machine's drive (rule `DSK`) and paid by everybody with a hard disk,
a USB stick or a phone.

#### Visual design review: why the cause of a message decides its place (UXM, UXL)

On 2026-12-23 the owner said of the music player:
"There are only two types of warning messages.
1. user triggered and is expecting - like for example,
when deleting a track,
we show a snackbar with undo.
2. others - most should be a system notification,
some persistent,
some non-persistent."

Four messages had moved out of the app before,
one at a time,
each after the owner had seen it built inside.
What they had in common is that nobody had just done anything:
the person may be in another window or have the phone in a pocket,
so a message in the app is not seen,
or is gone before it is read,
or covers what they came for.
Who waits for an answer looks at the place where they acted.

The owner added the empty player:
opening it is an action too,
and because nothing else in the window can be used then,
the answer takes nearly all of it.

And:
"Also be aware some OSes don't properly support persistent notifications (or they don't follow Android semantics).
Deal with them in the best UX possible."
[Since Android 14 a person can dismiss an ongoing notification](https://developer.android.com/about/versions/14/behavior-changes-all),
[a Linux notification server keeps one only if it says that it can](https://specifications.freedesktop.org/notification-spec/latest/protocol.html),
and [Apple advises against several notifications for the same thing](https://developer.apple.com/design/human-interface-guidelines/notifications).
So the notification only knocks:
what is still true is read in the app.

The session then had a substitute built:
a message in the app whenever no notification could be posted.
The owner:
"consider running on a system that can't show a notification at all or notification denied user error
and let what's going to happen happen" (UXN).
The reason goes beyond the needless work:
"It's the system standard interface for sending users things they might want to know about.
If a user denies or uses a system that doesn't have it,
then we can assume the user does not want to receive things they might want to know about.
Going around the system standard interface for sending users things they might want to know about,
even in the app,
can be considered a dark pattern."
The music player's D123 had said "No fallback" two months before;
the session had not looked it up when it asked for the substitute.

What a person finds where they look is not told to them:
a line in Settings,
or "No sound output" at the playback controls.
It comes to nobody,
covers nothing and asks for nothing.

"Most" is meant:
a state that a row,
a page or a settings line shows already needs no message at all.
The sorted list of one app's messages is D148 in `package/music-player/design/decisions.md`.

#### Visual design review: why the ideal first screen is no screen (1SN)

The owner's words on 2026-12-24:
"An ideal first screen is no screen (metaphorical)."
It came while the music player's Android app was to get a first screen of its own,
with a headline,
buttons and an explanation,
in place of the player.
A person who opens a player for the first time wants music and not a page about the player.
"No screen" is meant metaphorically:
something can still be asked for,
such as which folder to play,
but inside the app as it always looks.

The session first wrote that whatever comes before the app "has to earn its place".
The owner:
"'earn its place' - too weak.
'block core app functions' is better."
Nearly every welcome page can claim to earn its place;
whether a core function is blocked without it can be checked.
The owner also:
"System dialogs are exempt because they aren't really app screens."
The rule therefore says nothing about when a system dialog may open;
for permissions the music player's D151 does.

And then:
"even when showing what would otherwise block core app functions,
try not to make any future transition abrupt - example:
load chrome."
Chrome is the owner's example and not the only means.

#### Visual design review: why a picture alone does not show whether a layout is good (JMP, VCK, RDR)

On 2026-12-23 the owner got pictures of four ways for the music player to say that it has no tracks.
Each looked tidy by itself.
Three had lost the header or the playback controls,
so half of the window would have rebuilt itself the moment the tracks came,
and the comparison with the state before and after was not on the page.
The owner:
"Huge unnecessary layout changes are banned.
'Today' doesn't violate this rule.
Consider overall feel/transition(term used loosely)."

The same pictures had words across the middle of the wide window,
which the player's design has kept free of text for the fold's crease since September,
and unevenly spaced letters,
because the preview program drew with its own default renderer.
The brief had named neither,
and the session that wrote it had looked at the pictures before showing them without holding them against either.
So the check names what to look for:
the standing rules of the design,
and today's state as the one to beat.

#### Before editing code: why concurrency locks are kept as few as possible (NLK)

The rule said "lock-free first" and bounded a lock that could not be avoided;
it did not say that the count of locks is itself a cost.
On 2026-12-20 the daily update held its run lock for 43 minutes,
and three finished branches waited behind it,
because the Git wrapper installs no merge while that lock has a live holder;
one merge saved under it was then given up when a plain commit moved `main`.
The lock had been added to keep the update from writing a stale catalog over a merge's entry;
issue 7054 had named a second way,
a guard in the update against writing back a stale read,
which holds nothing up and was not built.
The owner asked that day to add "use as few concurrency locks as possible" to `AGENTS.md`,
and the rule now opens with those words.

#### Communication style: why a reworded instruction keeps what each word implied (OWV)

On 2026-12-19 the owner asked that `ASK` say blocking on the owner is almost always better than "going down a wrong rabbit hole".
The session wrote "waiting almost always beats a wrong path",
and the owner answered:
"There is a reason I used 'rabbit hole' instead of path:
You're supposed to make the wording imply only long paths are included."
A rabbit hole is long;
a path can be a step,
so the rewording widened the rule to every small guess.
The owner then asked for a rule
"to assume every word choice of mine could be meaningful - but that's not a ban on paraphrasing."

#### Communication style: why a denial is no praise (NEG)

On 2026-12-23 the owner turned down pictures of a new layout and gave a rule against huge unnecessary layout changes,
adding:
"'Today' doesn't violate this rule."
The session read that as "keep today's layout",
stopped the work on new variants and began to record the choice as made.
The owner:
"I wasn't telling you to drop the redo."
The session then read that as "every variant starts from today's layout".
Both sentences only took one wrong conclusion away.
The owner that day:
"when user tells you 'not asking you to drop A',
they're not necessarily saying A is the best either.
The subtleties of English language!"

#### Communication style: why a change fits the size of the remark (OVC)

On 2026-12-28 the owner looked at the plan against waste and wrote:
"I see a lot of things that can't ever be enforcable?"
The session agreed,
and was about to regroup all 122 open entries by how they are enforced,
and to take out those that nothing can enforce.
One of them was there because the owner had asked for it that morning.
The owner:
"Try not to overcorrect based on my prompts."
and then:
"I didn't tell you to just drop them."
What the remark called for was one sentence in each of the eight entries it was true of.

The opposite mistake had been made on the same plan hours before.
The owner corrected its main idea
(waste is not spending),
and the session took out the one part that was named and left everything else built on the same idea.
So a question gets an answer,
a correction also reaches what rests on the same mistake,
and the change is no larger than the remark calls for.

The owner turned down two earlier wordings.
"Then change all it makes wrong,
and nothing else" was too absolute.
With "more only with good reason" as its end it was still wrong:
as the session understands it,
the sentence ordered a change even after a plain question,
and "all" invited the very sweep the rule is against.
What a denial leaves open is still to be compared,
and is asked about when it is the owner's to choose.

#### Measure-vs-ask: why a question blocks the work (ASK)

On 2026-12-19 an agent was briefed on an issue the project's model made invalid,
and remote builds kept going to virtual machines where containers would do;
each time a question to the owner would have cost one answer,
and the guess cost runs and money.
The owner wrote:
"Update the rule about asking me to say it's almost always better to block on me rather than going down a wrong rabbit hole."

#### Measure-vs-ask: why waste is cut without being asked (BG1)

On 2026-12-19 the owner asked again and again that no money or compute be wasted,
and found three wastes in one evening:
an agent briefed on an issue the project's model made invalid,
an agent stopped by a stale record,
and remote builds and lints sent to virtual machines when a container would do
("Container support was obviously necessary ... work that can run containers shouldn't run in VMs!").
The owner then wrote:
"Make the don't waste anyone's money or compute rule stronger.
Reducing waste should be automatic."
So `BG1` cuts waste unasked.
A separate list of cheap choices was added as `BG4` and removed the same evening,
after the owner wrote "BG4 is redundant and obviously so.":
`BG1` and `BG3` already say to take the cheapest step and the cheapest hand.

On 2026-12-26 a session asked the owner whether a change of the programs that run the tests has to test every package.
The words that answer it,
"rerun only affected checks",
stood in `RQB` under "When to release",
so the session read them as being about releases.
The owner wrote:
"The "only affected" decision should have been automatic because of the rule."
So `RQB` stands beside the other rules about waste,
names CI and says that this is no question for the owner,
and `WNR` holds the sentence about when to release.
The owner chose that split in the question tool the same night.

#### Measure-vs-ask: why what belongs together is done in one go (1GO)

On 2026-12-26 the release of the system monitor had a job that looked for a test run somewhere else,
started one on a branch of its own when it found none,
and waited.
In trial run 51924114304 it waited 13 minutes and tested nothing,
while the whole Intel/AMD build took under 8.
The owner wrote:
"On publish - the publish workflow should include the tests directly
and we shouldn't waste time and compute to run tests separately."
Then,
about the rule:
"make it embarrassingly generic,
because sometimes it doesn't just apply to publish."
So `1GO` names neither tests nor releases.
**Written by Claude**:
the sentence about splitting,
which keeps apart what cannot be done together or would cost more that way.

A few minutes later the owner added:
"And it should also prohibit running one part before running the whole anyway."
That sentence stands last,
after the exception,
because the exception is not meant for it:
"the part fails sooner" would otherwise excuse every such run.

#### Pre-response checklist: why a precaution names a failure nothing else catches (HLD)

On 2026-12-28 a session almost landed a version whose checks were red.
It then ran all push checks at GitHub for its branch before each landing,
and waited for them,
although the push to `main` starts the same checks again.
`HLD` allowed that:
it asked only for a recorded failure,
and the session had one.
It did not ask whether something else catches that failure anyway,
and it did not count an extra check as a precaution.
The owner ended the extra run
([decision](../decision/a-change-goes-to-main-without-a-whole-github-run-first.md)).

A rule of its own about landing was proposed first.
The owner called it "way too specific",
and agreed to extend `HLD`,
which covers every check or wait a session makes up.
The owner also said that this will not be enough,
so what else is needed is still open.

#### Pre-response checklist: why a work item's premise is checked before the work (IPM)

On 2026-12-19 the coordinating session briefed an agent on issue 1658,
which asks that a package's unit tests build first,
after reading only its hold record ("Hold until Pants").
The testing skill says unit tests read the built `dist` on purpose
and `//:buildAndTest` builds and then tests,
so the issue's premise contradicted the project's model.
The owner asked:
"that issue is invalid under our model.
Did you not realize that?"
The agent was stopped and the issue closed as not planned.
The same day an agent on issue 7025 changed nothing because a record still called that issue held.
Asked to word a rule against this,
the owner wrote:
"Reword it to be more generic.
This doesn't just apply to 'briefing' and 'issue'."
and then:
"Do better from now on,
just generally.
Don't waste my money or anyone's compute."
A premise checked first costs one read;
a premise checked after the work costs the whole run.

#### Pre-response checklist: why RSN treats a stupid-looking choice as reasonable

Recorded 2026-11-19T18:05:08-05:00.
The owner asked for a rule worded "Don't assume the user,
owner,
client,
or yourself is an idiot",
and gave the reasoning:
"most atrocities in history are made by reasonable persons due to how they thought or what they heard or whatever.
Therefore,
not dismissing any stupidity as just that person being an idiot could be hugely beneficial."

"Idiot" explains nothing an agent can act on:
it ends the search and leaves no doc,
rule,
brief or belief to change.
"Reasonable given what they knew or heard" names a cause,
and the cause is what gets kept,
asked about or fixed.

`RSN` states the positive claim,
that everyone is reasonable from where they stand,
because the "Negative prompts" section of this doc steers away from "never assume X".

Reasonable does not mean right.
The rule covers real mistakes as well as choices that only look wrong,
and its last clause lists what happens to the cause once found:
a sound reason keeps the choice,
an unknown one gets asked about,
and a false or stale belief gets fixed at its source.
Applied to the agent's own mistake,
"I was careless" is the same non-explanation,
so the agent names the input that led it there.

The rule is about the reasons behind choices and mistakes.
Facts still get measured,
and defects in things this repository controls still get fixed.

"Client" means a person the work is for,
by the owner's answer the same day.

Considered and not chosen by the owner the same day:
a separate rule on writing for a competent reader,
skipping explanations of what the reader has shown they know;
and a short maxim that named no action.
Offered as a fallback and not taken:
splitting `RSN` into a rule for choices before overriding them
and a rule for mistakes after they happen.

#### Hazardous commands: what "normal here, never an excuse" asks for (NHR, NHP)

`NHR` and `NHP` list conditions that are normal on this machine and say they are never an excuse.
On 2026-11-28 a session read that as carrying on beside the condition:
no name resolved for a quarter of an hour,
and the session started a command that waited for names to resolve again,
in the form `NWC` describes,
without first tracing the failure to the VPN's resolver or telling the owner which part had failed.
Asked whether a new rule was needed,
the owner answered:

> It seems the problem is your interpretion of "normal not excuse".
> Normal not excuse doesn't mean drag with it,
> means work with it.

The session's reading of those words:
a normal condition is worked with.
Trace it to its failing part,
change what is ours to change,
tell the owner at once what is theirs,
and move the work onto a path the condition does not block.
A wait is what is left when none of those is possible,
and only then does `NWC` say how to wait.
The incident's measurements are in `doc/troubleshooting/ivpn-3-15-inverse-split-tunnel-overrides-wireguard.md`,
"Name lookups ride the tunnel for every program".

#### Pre-response checklist: why spending follows what a change can break (BG1, BG2, BG3)

Recorded 2026-12-09T02:00:05-05:00.
The owner asked that night,
of a run of merges that felt slow:
"How is it so slow?
Are you not applying the "scale effort" rules?"
The sizing rules of 2026-12-02 were being applied to findings (what earns a round at all),
and not to the runs,
reads and agents every change then went through.
The owner then asked for the rule in `AGENTS.md`,
"general,
preferably more general to token saving",
and "at most 3 rules",
"generally budget-saving".

What was measured,
over the rounds of the Git wrapper merged between 2026-12-08T22:00 and 2026-12-09T01:45 (offset -05:00):

- 21 rounds merged;
  half took more than 2.6 hours from their first start to their merge,
  and 10 took three or more runs.
- Those 10 had 27 runs beyond their first:
  17 were started because `main`,
  or the branch a round stood on,
  had moved;
  6 for a real defect or unfinished work;
  4 because a provider,
  the driver or a memory limit ended a run.
- One round of 3 files and 76 changed lines took 4 runs and 5.6 hours.
- The merge read itself took 29 minutes at the median,
  so the reruns cost more than the reads.

`BG1` says what to size by.
Size alone is a poor guide in both directions:
the round of 76 lines needed none of what it got,
while two real catches of the same night were in small changes
(a guard for every agent's shell that refused `command -v vi`,
and a tooling test that read nothing once a library had been lifted).
What a change can break is the measure:
whatever runs in every shell or on every commit earns a real call with ordinary inputs whatever its size,
and a change of paths or pages earns a script and a look at its logs.

`BG2` names the largest waste that was measured.
A base that moved is no evidence about the work standing on it.
The merge not being clean,
a file both changed,
or a name the base retired:
each of those is evidence,
and each can be read by one command.

`BG3` names who does the work.
That night one stale line of a table was confirmed by a reader;
the habit was a round and a read of it,
hours;
it was mended by hand and checked by the package's own tasks in about five minutes (`37de970fdf`).
The same holds for counting,
diffing and sorting (a script),
for a second look at one piece of work (the agent that already holds it,
by message),
and for a brief (the task,
what decides it,
and paths to the rest).

These rules do not lower the bar the sizing rules set for a state a real run met,
or one that loses work:
that still gets its fix and its control.
They say that everything around the fix is paid for,
and is bought only when it can find something.

#### Package completeness: why a hash in a living doc is a magic number (MGH)

On 2026-12-09 the coordinating session's handover page named the commit of its own writing.
Each rewrite of the page made that hash stale,
and the session spent turns updating it,
until the incoming coordinator's read found it stale once more.
The owner's words:
"You should expand the no magic number rule in AGENTS.md to also classify hex/base64 "numbers" as magic numbers,
so you won't get stuck updating commit hashes."
A hash,
an id or a digest is a number written in another base:
a living doc that holds one breaks when the thing it names moves,
as a typed count does.
The doc names what finds it instead:
a ref,
a commit subject,
or the command that prints it,
such as `git log --format='%h %cI %s' -- <path>`.
A record of a past moment,
such as a status line saying which commit a command ran on,
quotes the hash,
since nothing it names can move.

#### Dependency management: why a change moves what relied on the old state (FWD)

On 2026-12-19 chromapm stopped making links for tools it takes from the distribution,
by the owner's choice,
and installed user units that still named such a link failed.
The coordinating session then briefed an agent to make chromapm keep any link a unit still names.
The owner quoted that brief,
"makes chromapm keep a link that an installed systemd unit still names",
and wrote "that sounds backwards."
Keeping the link keeps the dependence the change removed;
the units were changed to name the program instead.
The owner then asked for a rule:
"Add an agent md rule to look forward always.
Not the correct phrasing.
You rephrase and keep it as generic as possible."
So the rule says what to do with anything a change leaves behind:
move it onto the change.
A restored,
kept or imitated old state is the backwards move it replaces.

#### Proactivity calibration: why a removal that nothing uses waits for nothing else (RWN)

On 2026-12-28 the branch that deletes the environment launcher had moved every user of it,
and still stood beside `main` until a whole run of the push checks would end.
The one red job of that run came from a new Rust version and was red on `main` too.
The owner,
who had asked for the removal days before,
read that it was not on `main` yet and wrote:
"Add a standing rule to AGENTS.md:
Removals that are due to happen and nothing is using don't wait for anything else."
Minutes later the owner added:
"On "using" - only count those that rely on it and would crash and burn money/time already burnt if removed."
The rule is those two sentences.

What follows from them is **written by Claude**:
the one thing to look at before a removal is work under way that would be lost with it,
such as a rented machine in the middle of a run.
What only names the removed thing,
or would fail at its next start with nothing lost,
does not hold the removal up:
it is moved in the same change or right after it.

#### Proactivity calibration: why excuses are removed on the way (XQS)

An excuse here is a written reason for not doing something the repository otherwise asks:
an entry in a list of exemptions,
a suppressed finding,
a test marked as ignored,
a note that something is still to be done.
Each one is easy to add,
keeps every check green,
and is read by nobody afterwards,
so it outlives its reason.

On 2026-12-31 a session was about to teach the checks to skip two decoders because their source had been imported,
although both music players ship that code and the repository changes it.
The owner wrote:
"Humans and AIs all love making excuses.
Remove excuses as you see fit."
A look at the lists the same day found reasons that no longer held or never had:

- the desktop player was left out of Clippy for macOS because of a C library it had stopped using;
- the shared decoder's speed test was "still to be written" while a whole package of them existed;
- a keyboard test "needs a graphics card",
  while the release job ran it on a machine without one.

The owner then asked for the rule:
"AI or humans love adding excuses and we should always remove them as we go as we see fit."
Minutes after it stood here the owner took one word back:
"that's actually a bit wrong.
Sorry,
I shouldn't have said "always".
Sometimes they are really really justified and not really excuses,
like to reduce waste."

So the reason decides,
and whoever meets it judges it.
Justified are,
for example,
a measurement of a million names that would run on every push and catch nothing new,
a test that spends money,
a program that is Linux only by design.
An excuse is a reason that no longer holds,
never held,
or only says that nobody has done it yet.
Taking out an entry alone moves the gap,
so removing an excuse means doing what it put off
(these examples and this sentence are **written by Claude**).

#### Measure-vs-ask: why a probe is read for the job before it ranks an option (QPJ)

On 2026-12-20 a session ranked a design first because a probe of it ran.
The probe's own replies showed the reviewer answering as the worker:
"The only sentence I wrote was",
and "I couldn't repeat the probe result word for word as the original task asked".
The session had those replies before it ranked,
and read them as a wording problem the reviewer's prompt could fix.
Running the mechanism proved only that the probe could run,
not that the option did the job it was ranked for.
So before ranking an option on a probe,
its output is read for the job (role,
accuracy,
what the user sees),
and the deciding lines are quoted so the ranking rests on them.

#### Simplification: why an entangled constant or helper is split into its own package (XPK)

On 2026-12-20 a session offered two bad choices for one constant:
write the reviewer prompt a second time,
or take a whole core with its `@earendil-works/pi-ai` peer dependency to reach the constant.
The owner answered:

> You're supposed to split up even existing packages when you see a const could be useful but is entangled.

Copying the piece leaves two sources that drift,
and doing without it loses a piece that already exists.
Splitting it into a package of its own gives every consumer the piece
without the dependencies that made it untouchable,
and moves every consumer onto that one source.

The rule first said "when a package needs a constant or helper".
The owner had said "when you see a const could be useful":
seeing it is enough,
and nobody has to need it yet.
So the pieces of the music player stayed entangled,
until the owner had to say it again on 2026-12-24:
"And don't forget to untangle out libraries that can stand on their own as you go."
And on learning that it was written down for the player only:
"Weird,
the untangling one should have already been an AGENTS.md rule."

#### Before claiming inability: why a tool not found over ssh is not missing (WMT)

On 2026-12-23 a session asked the owner's Windows laptop over ssh for `cargo`,
`cl` and `cmake`,
got no answer from `Get-Command`,
told the owner that the laptop had no Rust,
and briefed an agent to install it all.
Rust,
`cargo-nextest`,
Visual Studio with its C++ tools and the Windows SDK were installed,
and the folders `.cargo` and `.rustup` stood in the same output.
The owner:
"be very careful about claiming something isn't there on win or mac yet -
their tool locations and paths aren't as predictable as linux."

#### Pre-response checklist: why a precedent's answer is carried only where its reason holds (EPR)

On 2026-12-20 a session carried a precedent to a case its reason did not cover.
The Pi and DSH advisors keep their settings in the Pi settings folder,
and the session proposed that same folder for a Claude Code tool.
The owner answered:

> Settings obviously shouldn't live in pi?

The session proposed a new rule.
The owner answered:

> Prefer tightening existing rules.

A precedent's answer was right for the reason its maker had.
It is carried to a new case only where that reason holds.
Where it does not,
the answer is open again and is asked.

#### Who declares completion: why docs name who decided, and an agent tags its own decisions (SGO)

On 2026-12-24 a session wrote its own choices into the settled decisions of the music player,
a file whose top said that every entry was decided by the user.
Each entry did say further down that the choice was the session's.
The owner answered:

> Decisions written by you must be tagged with "written by Claude" or something.

The session made a new rule of it.
The owner answered:

> No new BYC rule,
> tighten existing rule instead.
> If you couldn't find one to tighten,
> then we have bigger problems.

The rule was there:
docs already had to name who did and who checked each task,
and who decided belongs in the same line.

Whoever reads a list of decisions looks at a heading and the first line.
An owner's decision is not reopened without being asked,
and an agent's can be,
so the reader has to see at once which one it is.
Older entries of agents were tagged on the same day.
No record says which model wrote those,
so their tag says only that an agent did.

#### When to release: which releases need no question (WNR)

Alphas had a rule of their own,
`ALR`,
from 2026-12-26 to 2026-12-28.

On 2026-12-26 a release of the music player had failed twice on tests that are red now and then,
and the owner wrote to the session that ran it:
"I'm granting you standing authorization to release alphas."
The session read that as the player and the packages taken out of it.
The owner then asked for a rule:

> Make this an AGENTS.md rule alpha \* gh releases of anything is pre-authorized.

So it held for every package and every session,
whatever the alpha brought.
The music player then had six alphas within two days.
On 2026-12-28 the owner wanted no release of the work that followed them,
"too insignificant even for an alpha",
and then narrowed the rule:

> Change the alpha rule(s) to say auto publish only triggers for critical bug fix/perf work.

Every other alpha is asked about first,
which is how **Claude** read the words.

Minutes later the owner asked what Claude thought of `WNR`,
which since 2026-12-13 had said "Release only at a milestone,
for a critical fix,
or when the component has no planned changes",
so that planned changes share one release and its compute.
Claude answered that nobody had said what a milestone is,
that "no planned changes" lets a release out only because nothing else is coming,
and that no rule in `AGENTS.md` said a plain release is asked about,
though the owner had answered so on 2026-11-23
([the answer](../decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md)).
It proposed one rule in place of both:
"Auto publish only an alpha (`-alpha.N`) GitHub release,
only for critical bug fix/perf work.
Any other release of anything waits for the owner's yes:
ask once its planned changes are in,
saying what its users gain."
The owner:

> Do it.

That was longer than a rule may be,
so **Claude** took a few words out the same day and left the meaning as it was.

Asking once the planned changes are in keeps the batching.
What goes out unasked is a GitHub release only:
a store,
a package registry and a version without `-alpha.N` are as before.
What such a release leaves out is a rule of its own,
older than this one,
in `package/crate-release/cli/README.md`,
"What an alpha release leaves out".

#### Package completeness: why the number of tests at once may go up and not down (RNQ)

The rule came on 2026-10-13 ([the decision](../decision/codex-shell-worker-limits.md),
"Package and test ownership")
and said "Keep nextest's default build and test concurrency unless the user asks for another".
It has kept agents from slowing tests down to get around a limit
([one case](../troubleshooting/firefox-thread-creation-fails-under-container-pids-limit.md)).

On 2026-12-28 **Claude** had measured the Git wrapper's tests with two for each processor:
about 250 s in place of 343,
with the same results.
It asked the owner for a yes,
because the rule named none but the owner.
The owner:

> why would this need my yes?

> Refine the rule.

The new wording is **Claude**'s.
A measurement settles this choice,
so no owner has to.
Fewer at once stays a question:
it makes every run slower,
and it mostly hides a test that cannot stand beside another.

## A README shows its program

On 2026-12-26 the owner asked about the system monitor:
"why don't I see gh releases (workflow) and screenshots in this package's readme?"
The program had a release and a workflow,
and pictures lay in its design folder,
but no rule asked for them where a visitor looks first.
The owner accepted the rule `SHW` for that in the question tool on 2026-12-27,
where it spoke of programs with a window only,
and widened it the same hour:
"On "pictures" - .cast,
raster pic,
vector pic,
and so on,
all count,
depending on the type of the program."
So a program for the terminal shows a recording of itself.
Light and dark both,
because GitHub shows a page in the visitor's own colours.
