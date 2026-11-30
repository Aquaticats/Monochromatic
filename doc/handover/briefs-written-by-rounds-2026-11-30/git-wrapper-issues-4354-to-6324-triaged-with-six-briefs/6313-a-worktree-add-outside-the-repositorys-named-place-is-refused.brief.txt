NAME: git-policy-cli-the-four-open-questions-of-a-worktrees-place-have-a-proposal-page
KIND: docs
ISSUES: 6313
TITLE: A proposal page says how `git worktree add` learns where a worktree must go, with the questions the owner has to answer
CPU: 400
MEMORY: 8G
QUOTE: AGENTS.md :: Every worktree of this repository, Git's own or a Btrfs or ZFS clone, lives under `.claude/worktrees/` in the main checkout; designs and briefs name that place.
QUOTE: doc/decision/cli-git-zfs-worktree-design.md :: The owner then added `AGENTS.md` rule `WTU` (d507a55f0e) and the wrapper refusal for later (issue 6313)
QUOTE: package/git-policy/cli/src/native/worktree_clone_add_route/add_route_gate.rs :: so the ZFS clone route cannot key its record by the slot
QUOTE: package/git-policy/cli/README.md :: The wrapper reads `monochromatic-git-policy-cli.config.jsonc` at the repository top level.
QUOTE: package/git-policy/cli/README.md :: An unknown key, a wrong type or an unknown policy id is a configuration failure that exits `2` before any policy runs.
QUOTE: AGENTS.md :: Recommendations, even delegated: brief evidence, ranking, risks; proposals in `doc/planning/`; only explicit acceptance (not review or sub-question answers) unlocks `doc/decision/` or dependent work.
QUOTE: AGENTS.md :: name the affected input and calls plainly; explain uncertainty and every valid remediation path; no unexplained implementation terms; length is unconstrained.
REPORT: the decided sentences with path and lines; what each add form on `main` does today, read from the code; each candidate for where the place lives, with its mechanism, what it changes for good, what it gives up and a worked example; the ranking with each adjacent pair's reason; the refusal's words for each add form; the questions for the owner, word for word, each answerable without the page; what you did not verify, and why
BODY:
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`, and it serves `git worktree add`
itself rather than handing every form to Git: the cheap-worktree ladder reads the invocation
(`package/git-policy/cli/src/native/worktree/worktree_add_plan.rs`), and a worktree of a ZFS-managed clone goes through a
route of its own (`package/git-policy/cli/src/native/worktree_clone_add_route/`).

This repository's own rule for where a worktree may stand is `AGENTS.md` rule `WTU`:
"Every worktree of this repository, Git's own or a Btrfs or ZFS clone, lives under `.claude/worktrees/` in the main
checkout; designs and briefs name that place."
The owner added it on 2026-11-18 (`d507a55f0e`), together with the decision to have the wrapper refuse other places, and the
record says the refusal was put off until the clone route landed:
"The owner then added `AGENTS.md` rule `WTU` (d507a55f0e) and the wrapper refusal for later (issue 6313)"
(`doc/decision/cli-git-zfs-worktree-design.md:196`).

The route has landed, and it refuses one thing about the place already: `RouteFacts::proves_it_can_serve`
(`package/git-policy/cli/src/native/worktree_clone_add_route/add_route_gate.rs`) fails an add whose destination is not a
direct child of the source's `.claude/worktrees` folder, because
"the destination {} is not a direct child of {}, so the ZFS clone route cannot key its record by the slot".
That is a route refusing what it cannot serve, not a repository refusing a place: it applies only to the clone route, and
it names no setting.

The issue asks for the second thing: a `git worktree add` through the wrapper whose destination is outside
`.claude/worktrees` in this repository is refused, with words that name the destination it refused, the place it expects,
and how to proceed.

Its four open questions, in its own words, are the work:

- "The wrapper serves any repository, so the place has to come from a per-repository setting rather than be built in;
  where that setting lives and what happens in a repository without it."
- "Which add forms it covers: plain `git worktree add <path>`, the Btrfs snapshot route, the ZFS clone route, and
  worktrees made by tools that call Git directly."
- "What the refusal says (rule `DGT` in `AGENTS.md`): the destination it refused, the place it expects, and how to
  proceed."
- "Existing worktrees outside the place: reported by `doctor`, never moved or refused after the fact."

What `main` holds that bears on them:

- The wrapper's one configuration file is read from the repository top level, and it is data:
  "The wrapper reads `monochromatic-git-policy-cli.config.jsonc` at the repository top level." (`README.md:6113`), and
  "An unknown key, a wrong type or an unknown policy id is a configuration failure that exits `2` before any policy runs."
  (`README.md:6146`). So a key this feature adds is a configuration change with a refusal of its own for a wrong value.
- `rg -n "claude/worktrees" package/git-policy/cli/src` finds the folder in the clone route's own files, in the trash's
  parent name (`.claude/cli-git-trash`), and in 170 test and guest files; no file under `src/native/` reads a setting that
  names a place for worktrees, so nothing on `main` decides the first question.
- `doctor` already reports what it finds about worktrees and clones
  (`package/git-policy/cli/src/native/health/doctor_zfs_route/`, `health/doctor_filesystem.rs`), which is where the fourth
  question's reporting would live.

## Your task

One thing: a proposal page, `doc/planning/cli-git-worktree-place-a-refusal-and-the-setting-it-reads.md`, that says what the
project decided about where a worktree of this repository stands, what the wrapper does today with each add form, the
candidates for each of the issue's four questions, and the questions the owner has to answer.
You write a document. You change no code, no `doc/decision/` file and no `AGENTS.md`.

Rule `DRR` of `AGENTS.md` binds the page's place and its authority:
"Recommendations, even delegated: brief evidence, ranking, risks; proposals in `doc/planning/`; only explicit acceptance
(not review or sub-question answers) unlocks `doc/decision/` or dependent work."
So the page proposes and ranks; it decides nothing, and it does not rewrite the issue's four questions as if they were
answered.

Then, in this order:

1. **What is decided**, quoted with path and lines: rule `WTU`; the owner's answer of 2026-11-18 as the clone design
   records it; the sentence in `doc/planning/cli-git-zfs-worktree.md` that the issue says it waited for; and every later
   record that names the place (search `doc/decision/` and `doc/planning/` for `WTU` and for `.claude/worktrees`). Say of
   each whether it binds today.
2. **What each add form does today**, from the code: a plain `git worktree add <path>`, the ladder's forms, a form the
   ladder does not know, the Btrfs snapshot route, the ZFS clone route, and a worktree a tool makes by calling Git
   directly, which the wrapper never sees. For each, name the file and the line that decides whether the wrapper sees it,
   and say what the wrapper could and could not refuse there.
3. **The candidates for where the place lives**, each designed until its disqualifying problem shows or it stands: a key in
   `monochromatic-git-policy-cli.config.jsonc`; a Git configuration key in the repository's own config, which every
   worktree shares; a file under the repository's `.git`; a value the wrapper builds from the source root and the checkout
   path it already computes; and whatever else the code makes possible. For each say how it works, what it changes for
   good, what happens in a repository that names nothing (refuse every add, refuse none, or refuse only this repository's
   own place), what a worktree created by another tool then does, and what it gives up.
4. **The refusal's words**, one worked example per add form it covers, each satisfying `DGT`:
   "name the affected input and calls plainly; explain uncertainty and every valid remediation path; no unexplained
   implementation terms; length is unconstrained."
   A refusal that says only "that is not where worktrees go" fails this section.
5. **Rank the candidates** by what each delivers of the rule for a person or an agent adding a worktree here, with the
   reason for every adjacent pair, and never by the work each takes. A candidate that would refuse work in this repository
   only through a change to `AGENTS.md` says so, because `AGENTS.md` is not the wrapper's to change.
6. **The questions for the owner, last**, the fewest that settle it: each answerable by a person who has not read the page,
   each option with its mechanism, what it changes for good, what it gives up, and one concrete example (an add at
   `/var/lib/topic` through the wrapper on a repository that names nothing; a worktree made by an editor's plugin that
   calls Git itself). A question a recorded decision already answers is not asked, and the ranking above orders the options
   inside each question.

You run nothing that changes this machine or any repository: reading the code, `doctor`'s output on a fixture, and
`git worktree list` in a fixture of your own are the measure. No worktree of the main checkout is added, moved or removed
by you.

## What the build has to meet

This is a document, so what it has to meet is a reading:

- every decided sentence carries its path and line, and every quotation is copied from the file (not paraphrased);
- every claim about what a form does today names the file and line that decides it, and a claim you could not check says
  so;
- every candidate's disqualifying problem is stated where one exists, and a candidate that stands is not described as if
  it had none;
- each option says how it works, what it changes for good and what it gives up, with its example;
- the ranking's every adjacent pair carries its reason;
- the page is unapproved and non-final, and says what it did not settle.

The page is Markdown in `doc/planning/`. Write it under the repository's Markdown rules: `MD1` (semantic line breaks,
under 120 characters), `MD5` (no tables), `MD6` (headings, sentence case), `WR2` (no em dashes or en dashes), `WR5` (name
what you point at, never "above"), and `WRP` (backtick the identifiers and paths).

**How this package's code and tests are written**: `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
and `.agents/skills/dum-dum-non-ts/SKILL.md` are what to read for the code you describe, so that a file you cite is the file
that decides the behaviour and not one that calls it.

**Run nothing that builds the package.** The reading needs no build: name what you ran (a search, a `doctor` run on a
fixture, a `git worktree list` in a fixture of your own) and what you did not run in the report.

## What the report must say

Everything the `REPORT` line above lists, each claim marked with what it rests on (the producer's source, a real
invocation, or a record), and the report marked unapproved and non-final.
