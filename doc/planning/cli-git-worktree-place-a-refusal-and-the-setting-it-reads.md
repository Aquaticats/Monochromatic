# A worktree place the wrapper reads: a refusal and the setting behind it

**Non-final draft,
written by an agent,
unapproved.**
Nothing here is a decision.
This page states what the project has recorded,
what the code does today,
the candidates for the four open questions of issue 6313,
and the questions only the owner can answer.
Only an explicit acceptance by the owner unlocks `doc/decision/` or any code
(`AGENTS.md` rule `DRR`).

Written 2026-11-30T09:38:22-05:00 for issue 6313,
in the worktree `.claude/worktrees/pi-git-policy-cli-the-four-open-questions-of-a-worktrees-place-have-a-proposal-page`.
The issue is open,
and nothing here closes it.

Revised 2026-11-30T14:53:12-05:00,
in the worktree
`.claude/worktrees/pi-git-policy-cli-the-worktree-place-page-is-revised-against-its-first-gate-read-with-the-refusal-examined-as-a-policy`,
after a second read of the first draft
(`/home/user/temp/agent/gate-read-of-the-worktree-place-proposal-2026-11-30/keep/review.md`,
a second pass by a reader of the same vendor,
never an independent review).
The revision examines the refusal as a policy the wrapper already has a shape for
(the heading "The refusal as a policy or a section of its own"),
adopts what the records decide ("What this revision adopts from the records"),
keeps one question about the shape of the setting and one about `doctor`'s report,
and answers every finding of that read in its last section.
The measurements both rounds rest on are in the folder beside this page,
`cli-git-worktree-place-a-refusal-and-the-setting-it-reads-evidence/`,
because the scratch folders they were made in expire.

## What the issue asks

The issue's title is "git-policy-cli:
refuse git worktree add outside .claude/worktrees in this repository".
Its body asks for one change and leaves four questions open.
The four,
copied from the issue as GitHub answered it on 2026-11-30:

- The wrapper serves any repository,
  so the place has to come from a per-repository setting rather than be built in;
  where that setting lives and what happens in a repository without it.
- Which add forms it covers:
  plain `git worktree add <path>`,
  the Btrfs snapshot route,
  the ZFS clone route,
  and worktrees made by tools that call Git directly.
- What the refusal says (rule `DGT` in `AGENTS.md`):
  the destination it refused,
  the place it expects,
  and how to proceed.
- Existing worktrees outside the place:
  reported by `doctor`,
  never moved or refused after the fact.

The issue also says what it is waiting for,
and where it thinks the wait stands:
"Waits for the ZFS worktree route (`doc/planning/cli-git-zfs-worktree.md`)."
It records the owner's choice of 2026-11-18 as "The project chose,
on 2026-11-18,
to add the rule and to have the wrapper refuse other places ("Add WTU and have the wrapper refuse elsewhere"),
the refusal to follow once the ZFS route lands."

Rule `DGT` is the standard the refusal's words are held to:
"name the affected input and calls plainly;
explain uncertainty and every valid remediation path;
no unexplained implementation terms;
length is unconstrained."

## What is decided today

### The rule this repository made

Rule `WTU` of `AGENTS.md` binds people and agents in this repository,
and its line has moved since this page was written,
so the code is the handle:

> Every worktree of this repository,
> Git's own or a Btrfs or ZFS clone,
> lives under `.claude/worktrees/` in the main checkout;
> designs and briefs name that place.

The owner added it in commit `d507a55f0e64f276dc222e769c4a1a4162b96cce`
(`git log -1 --format=%cI d507a55f0e` answers `2026-11-18T19:43:34-05:00`),
whose subject is "docs(AGENTS.md):
WTU puts every worktree of this repository under .claude/worktrees in the main checkout,
on the owner's answer of 2026-11-18".

It binds today,
and it binds only those who read it:
it is a rule about how people and agents work in this repository,
not a rule any program enforces.
`AGENTS.md` is the repository's own file,
and the wrapper is a tool that serves any repository,
so the rule cannot be where the wrapper learns a place.

### The owner's answer of 2026-11-18

The clone design records the answer beside the rule,
at `doc/decision/cli-git-zfs-worktree-design.md:195` and `:196`:

> The owner then added `AGENTS.md` rule `WTU` (d507a55f0e) and the wrapper refusal for later (issue 6313),

The same record states what the rule's history was,
at `doc/decision/cli-git-zfs-worktree-design.md:285`:

> no rule before `WTU`,
> none removed;
> the 2026-11-04 handover (031cfafaa6) shows a rule was proposed and answered "Wrapper fix only" (recorded in the planning page,
> "Where worktrees live").

So two halves were decided on 2026-11-18:
the rule,
which binds,
and the wrapper's refusal,
which was put off.
The refusal does not exist:
no file under `package/git-policy/cli/src/native/` reads a setting that names a place for worktrees,
`rg -n "WTU" package/git-policy/cli/SPEC.md package/git-policy/cli/README.md` finds nothing,
and the `.claude/worktrees` occurrences in the package's source are the clone route's own records,
the trash's parent name (`.claude/cli-git-trash`,
`worktree/the_names_and_the_manifest_of_the_trash.rs:31`),
and documentation samples
(`rg -l "claude/worktrees" package/git-policy/cli/src` lists 170 files,
and 104 of them are control files whose names end in `_tests.rs`).

### The wait the issue names

The issue waits for the ZFS worktree route and points at `doc/planning/cli-git-zfs-worktree.md`.
That page holds the place's history and the place statement,
but it holds no sentence saying the wrapper's refusal waits for the route:
`rg -n "refus" doc/planning/cli-git-zfs-worktree.md` lists fifteen lines,
and every one of them is about ZFS,
sudo,
mounts or snapshots.
The wait sentence is in the design record instead,
at `doc/decision/cli-git-zfs-worktree-design.md:196`,
quoted in "The owner's answer of 2026-11-18".

What is on `main` is the route's add path:
`run_a_zfs_add` (`worktree_clone_add_route/add_route_run.rs:107`) is called from the wrapper's one add path
(`worktree_copying/worktree_copy_forward.rs:329`),
and `package/git-policy/cli/README.md` describes one case:
  an add at `.claude/worktrees/<name>` on a checkout that is the mount of `monochromatic-git-checkout`.

What is not on `main` is the route itself.
`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
heading "Status and sources",
state at 2026-11-27T21:42:57-05:00,
says of its steps:

> the checks of steps 20 and 21 are merged and no command reaches them;
> steps 22 and 23 are records of runs.
> `SPEC.md`'s "What this release does not yet do" names each gap,
> and nothing of the route is installed.
> The checkout still lives on the home dataset,
> and no pool,
> dataset or unit on this host was changed while this plan was written.

so this page does not say the wait is over.
Whether it is over is the owner's to say,
and the issue's own words make it a condition of the refusal
("the refusal to follow once the ZFS route lands"),
and not a fact an agent may declare,
as `AGENTS.md` rule `SGO` says:
only the owner declares work complete.
The stated gate is therefore:
**the refusal is built only when the owner says the route has landed.**
What the page may say is narrower,
and it is what the sentences above say:
the route's add path is on `main`,
the route is not installed,
and the refusal does not depend on the route being installed to be designed,
because a refusal of a destination outside the place stands ahead of whichever route fills the worktree.

### Every record that names the place after it

Two searches measure the field,
and both count this page and the evidence folder beside it,
so each is stated with the command that answered it,
run in this worktree on 2026-11-30:
`rg -l "WTU" doc/decision doc/planning` names 11 files,
this page among them,
so 10 records cite the rule;
`rg -l "claude/worktrees" doc/decision doc/planning` names 146 files,
and `rg -c "claude/worktrees" doc/decision doc/planning` counts 717 occurrences.
The ten records that cite the rule,
and what each binds:

- `doc/decision/cli-git-zfs-worktree-design.md:195`,
  quoted in "The owner's answer of 2026-11-18".
  Binds:
  it is the record of the owner's answer,
  and the design built on it.
- `doc/planning/cli-git-zfs-worktree-design-proposal.md:283`:
  "Every worktree of this repository is directly under `~/Monochromatic/.claude/worktrees/` (`AGENTS.md` rule `WTU`);".
  Binds as the design's own statement of the place.
  Note that it says "directly under",
  which is the clone route's slot rule,
  not the rule's "under".
- `doc/planning/cli-git-zfs-worktree.md:961`:
  "Every worktree of this repository,
  clones included,
  lives under `~/Monochromatic/.claude/worktrees/`."
  Binds as the history of the place,
  not as a rule:
  the rule is `WTU`.
  The same page,
  at `:982`,
  records "`WTU` (d507a55f0e) is the first repository-wide rule,
  and nothing was added and later removed."
- `doc/planning/cli-git-zfs-clones-mounted-under-the-checkout.md:7`:
  "The place is decided by the project:
  the checkout stays at `~/Monochromatic`,
  and every worktree,
  clones included,
  lives under `.claude/worktrees/` inside it (`AGENTS.md` rule `WTU`)."
  Binds:
  it is the page that reports what the place costs on ZFS,
  and it reports rather than argues.
- `doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md:839`:
  "Worktrees live under `.claude/worktrees/` of the main checkout (`AGENTS.md` rule `WTU` at `:758`),
  and every path comes from the injected home (rule `HOM` at `:1040`)."
  Binds as a design premise.
  Its `:758` no longer names the rule:
  `WTU` stands at `AGENTS.md:817` today,
  which is why this page names the rule by its code and not by a line.
- `doc/planning/cli-git-zfs-private-propagation-after-replacement-mount-design.md:530`:
  "Worktrees live under `.claude/worktrees/` in the main checkout (rule `WTU`),
  and every path here comes from the injected home (rule `HOM`),
  never from a hard-coded user name."
  Binds as a design premise.
- `doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md:404`:
  "Where worktrees live,
  `AGENTS.md` rule `WTU`:
  "Every worktree of this repository,
  Git's own or a Btrfs or ZFS clone,
  lives under `.claude/worktrees/` in the main checkout"."
  Binds as a premise,
  and quotes the rule correctly.
- `doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md:519`
  quotes the rule the same way,
  and binds as a premise.
  The same page,
  at `:2194`,
  states the slot rule the code enforces today:
  "the slot must be a direct child of that repository's pinned parent under `.claude/worktrees/` (rule `WTU`)."
- `doc/planning/cli-git-zfs-checkout-dataset-and-pnpm.md:46` cites "and `WTU` in `AGENTS.md`."
  for its dataset question.
  Binds as a citation.
- `doc/planning/cli-git-zfs-add-time-git-lock-design.md:3628` lists "`WTU`,"
  among the rules its design follows.
  Binds as a citation.

The other 128 files name the folder without citing the rule,
and they do it incidentally:
evidence listings and logs under `doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/`,
fixture scripts (`doc/planning/repository-on-the-860-drive.md:2876` to `:2883`),
example messages (`doc/decision/cli-git-worktree-removal-not-woken-warning-names-the-way-out.md:45`),
and audit pages that name the worktree they were written in
(`doc/planning/cli-git-worktree-add-route-findings-on-main.md:9`).
None of them states a place a program could read,
so none binds this work.
I read the ten files named in this section whole for the sentences quoted and sampled the rest by their matches;
the count is the command's,
and the characterisation of the 128 is a reading,
not a measurement.

### What nothing decides yet

The issue's four open points,
and where this revision puts each after reading the records:

- Where a per-repository place lives,
  and in what shape:
  **still open**,
  and asked below.
  Two shapes survive in the one settings file,
  an entry under `policies`,
  and a section of its own,
  compared below under the heading "The refusal as a policy or a section of its own".
- What a repository that names no place does:
  **adopted as "refuse none"**,
  on the issue's own premise,
  and on the records of an optional policy ("What this revision adopts from the records").
- Which add forms a refusal covers:
  **adopted** from rule `WTU`'s "Every worktree of this repository",
  open to the owner's veto,
  with the places no reading reaches stated as limits,
  in the section "Where each shape's check stands and the adds nothing reaches".
- What the refusal says:
  **derived** from rule `DGT` and from the shape that is picked,
  so the page shows the same content in the format each shape prints ("The refusal's words").
- What `doctor` reports about a worktree that already stands outside the place:
  **still open**,
  and asked below.

Nothing in `package/git-policy/cli/SPEC.md` or its `README.md` names a place:
the one data file of repository settings the wrapper reads is the settings file,
`package/git-policy/cli/README.md`,
heading "Configuration":
"The wrapper reads `monochromatic-git-policy-cli.config.jsonc` at the repository top level."

And Git itself has no placement setting and no hook to learn one:
`man git-worktree` on the installed Git 2.56.1 names two configuration keys,
`worktree.guessRemote` and `worktree.useRelativePaths`,
in its "CONFIGURATION" section,
and neither says where a worktree may be put.
So the place can only come from the wrapper's own settings,
which is the shape every candidate below reads.

## What each add form does today

### The one path an add takes

Every `git worktree add` the wrapper reads goes through one decision chain,
and each link decides one question:

- `forward_action` (`invocation/entry_forward_action_planning.rs:103`) plans the whole forwarded command.
- `creates_worktrees` (`:280`,
  decided in `invocation/forwarded_command.rs:632`) decides whether the command is an add at all.
- `plan_worktree_add` (`:281`) reads the ladder's plan,
  or nothing when the form is outside the ladder's table.
- `plan_copy_destination` (`:290`) reads the destination of every form Git's option parser accepts.
- `copy_applies_with` (`worktree_copying/worktree_copy_forward.rs:84`) decides whether the ignored-state copy runs,
  which is the only thing that makes the wrapper outlive Git.
- `run_served` (`worktree_copying/worktree_copy_forward.rs:314`) is where the copy's run starts,
  and where the ZFS route is asked first (`:329`).

The wrapper sees an add,
or it does not,
at the second link.
Everything after that is about where the worktree goes and what fills it.

### A plain `git worktree add <path>`

The wrapper sees it:
`creates_worktrees` (`invocation/forwarded_command.rs:632`) answers true when the command word is `worktree`,
the route is `Route::Direct` or `Route::Alias`,
and the first word after the options is `add`.

The destination is read twice,
and neither reading compares it with a place:

- `parse_add_plan` (`worktree/worktree_add_plan.rs:260`)
  reads the ladder's destination through `recorded_destination` (`:140`),
  which needs an existing parent,
  resolves it with `std::fs::canonicalize`,
  and declines a destination that is a symbolic link.
- `parse_copy_destination` (`worktree/worktree_add_plan_copy_destination.rs:331`)
  reads the destination for every form of Git's documented options,
  through `copy_add_operands` (`:233`) and `creating_destination` (`:288`),
  which resolves the nearest existing ancestor and appends the rest,
  so a destination under directories Git will create is still read.

What the add does then depends on the source's filesystem and size,
not on the place:
`snapshot_refusal` (`worktree/worktree_snapshot_source_cheap_refusals.rs:115`)
  asks whether the source is a btrfs subvolume
  and whether the destination's parent is on the same btrfs filesystem,
and `clone_refusal` (`:160`) asks whether both sides may clone and share one clone domain.
The clone route is asked only for a destination that is a direct child of `<checkout>/.claude/worktrees`
  (`worktree_clone_add_route/add_route_gate.rs:171`,
  `:273`).

Measured,
in a throwaway fixture on this machine's installed wrapper:
an add at `../worktrees-outside-the-place-existing-parent/topic2` and an add at `.claude/worktrees/topic3`
took the same rung decision,
differing only in the destination and its timing,
and both exited 0.
The rung line read "Git checks the worktree out (… snapshot:
Some("… is not a btrfs subvolume");
clone:
None)",
so the clone rung had no refusal for either place.
The full output is in the folder beside this page,
`cli-git-worktree-place-a-refusal-and-the-setting-it-reads-evidence/the-first-rounds-measurements-of-the-add-forms-and-doctor-2026-11-30.txt`.

What the wrapper could refuse here:
the destination,
whenever either reading answered.
What it could not refuse:
a destination neither reading answers,
which is a global option a later Git adds that the copy's table does not know
(the code's own comment says so,
`worktree/worktree_add_plan_copy_destination.rs:80`),
a destination that is a symbolic link,
a `..` in a part of the destination that does not exist yet,
or an operand count other than one or two.

### The forms the ladder serves

The ladder's table is in `worktree/worktree_add_plan.rs:62` to `:78`:
`--detach`,
`-d`,
`--quiet`,
`-q`,
`--lock`,
`--checkout` take no value,
`-b` and `--reason` take one,
and any other option,
a bundled short flag,
a global option outside a short harmless list,
or a destination whose parent does not exist makes the whole invocation a plain Git run.
`package/git-policy/cli/SPEC.md:1336` to `:1353` states the same list for the specification.

The ladder's own decision is `choose_rung` (`worktree/worktree_ladder_run_choose.rs:93`),
and its inputs are the source's filesystem,
the destination's parent filesystem,
the clone domain and a size reading.
The place is not one of them.

What the wrapper could refuse here:
the destination,
from `AddPlan::destination`.
What it could not refuse:
anything about a form outside the table,
which has no plan.

### A form the ladder does not read

`add_operands` (`worktree/worktree_add_plan.rs:209`) returns nothing for an option the table does not list,
so `parse_add_plan` (`:260`) answers nothing and the ladder is not begun.
`why_a_plain_add` (`:300`) names the two reasons a person reads in the notice,
and one of them is the missing parent,
at `:305`:
"because the folder it goes in,
{},
does not exist yet".

The wrapper still sees the command,
because `creates` does not depend on the plan:
`copy_applies_with` (`worktree_copying/worktree_copy_forward.rs:84`)
  is true for a main checkout that creates a worktree,
so `CopyFacts` is built with `add_plan: None` and the copy's own destination.
The copy's reading is the wider one,
so a form the ladder does not read usually still has a destination the wrapper knows.

Measured:
the fixture's first add named `../worktrees-outside-the-place/topic`,
whose parent did not exist.
The wrapper printed the "no reservation of … Git makes the directory and this command copies nothing" debug line
and the add exited 0,
with the destination created by Git.

What the wrapper could refuse here:
the destination,
from the copy's reading.
What it could not refuse:
the destination when that reading is nothing,
which is the case in "An add whose destination the wrapper cannot read".

### The Btrfs snapshot route

The snapshot is the ladder's first rung,
not a route beside it.
`choose_rung` (`worktree/worktree_ladder_run_choose.rs:93`) asks `snapshot_refusal` first
(`worktree/worktree_snapshot_source_cheap_refusals.rs:115`),
which needs the source to be a btrfs subvolume root and the destination's parent to be on the same btrfs filesystem,
and then `first_step` (`worktree/worktree_ladder_run.rs:381`)
  hands Git the person's words with `--no-checkout` inserted.

So a refusal that covers a plain add covers the snapshot rung as well:
the same command,
the same reading of the destination,
one decision ahead of the rung.

What the wrapper could refuse here:
the destination,
from `AddPlan::destination`,
before any snapshot is made.
What it could not refuse:
nothing extra.
There is no separate entry point to miss.

### The ZFS clone route

The route is asked from `run_served`,
at `worktree_copying/worktree_copy_forward.rs:326` to `:332`,
and it is asked only when `facts.creates` and `facts.add_plan.is_some()`:
an add the ladder cannot plan never reaches the route.

`run_a_zfs_add` (`worktree_clone_add_route/add_route_run.rs:107`)
  calls `the_routes_add` (`worktree_clone_add_route/add_route_gate.rs:260`),
whose first question is the destination's shape:
`destination_is_the_routes_slot` (`:171`) requires the destination's parent to be `<source>/.claude/worktrees`
  and its last name to exist,
and when it answers false,
`the_routes_add` returns `Ok(None)` at `:273` and `:274` and the ladder serves the add.

`RouteFacts::proves_it_can_serve` (`:145`) is the function whose error text the issue quotes,
at `:148`:
"the destination {} is not a direct child of {},
so the ZFS clone route cannot key its record by the slot".
It is called at `:246`,
inside `decide_the_routes_add` (`:196`),
and `decide_the_routes_add` re-asks the shape at `:215` and returns `Ok(None)` before reaching it.
So on today's `main` that sentence cannot be produced by a person's add:
a destination outside the folder is declined silently,
not refused,
and the add proceeds on the ladder.
The route's own record says the same,
`doc/planning/cli-git-zfs-step-10-open-choices.md:657` to `:663`:

> - silent,
>   the ladder runs:
>   the gate (not ZFS,
>   or another dataset leaf,
>   `add_route_gate.rs`:197 to :203),
>   a destination that is not a direct child of `<checkout>/.claude/worktrees` (`add_route_gate.rs`:132 to :134),

Measured:
the fixture's add at `.claude/worktrees/topic3` did not take the route,
because the fixture's checkout is not mounted from a dataset whose leaf is `monochromatic-git-checkout`
(`zfs_mounted_dataset/the_designs_datasets_in_the_mount_table.rs:316`),
and the ladder served it with the same rung line as the add outside the place.

What the wrapper could refuse here:
the destination,
before the route is asked,
so the route never sees a place it cannot key.
What it could not refuse:
the route's own case of a destination inside the folder but not directly under it,
unless a refusal of its own is written for it,
which is "A destination inside the place but not directly under it".

### A worktree a tool makes by calling Git itself

Three cases,
and only the first is the wrapper's:

- A tool that runs `git` from `PATH` runs the wrapper.
  On this machine `git --version` answers "monochromatic-git-policy-cli 0.6.1-alpha.57,
  shadowing git at /usr/bin/git",
  so the add is the plain add of "A plain `git worktree add <path>`",
  with the same readings and the same refusals.
- A tool that runs `/usr/bin/git`,
  or links a Git library (libgit2,
  gitoxide,
  JGit),
  never touches the wrapper.
  Nothing in the wrapper can see that add,
  and no setting can make it refuse one.
  `git worktree list` shows the worktree afterwards,
  and that is the only trace the repository gets.
- An add behind a `!` shell alias is forwarded without the wrapper's own reading:
  `is_builtin` (`invocation/forwarded_command.rs:204`) is true only for `Route::Direct` and `Route::Alias`,
  and its own comment says "Shell aliases and unresolved names are never index writers or commits."
  So `creates_worktrees` (`:632`) answers false,
  no destination is read and no copy is settled.
  The `git` the alias's shell starts is the wrapper again when `PATH` resolves it,
  and that inner call is a plain add the wrapper refuses like any other.
  A shell alias whose words name `/usr/bin/git`,
  a variable,
  or a script is outside every reading.

What the wrapper could refuse here:
the first case,
like any plain add.
What it could not refuse:
the second and third,
and this page does not pretend otherwise.

### What the wrapper can and cannot refuse

- It can refuse the destination of every add it reads,
  from the copy's reading of the command line,
  before Git runs,
  when the check stands ahead of the forward decision.
  Where that decision comes first,
  nothing after it runs:
  `invocation/entry_forward_action_planning.rs`,
  `if !writes_index && copy_bypassed && !slot_command_the_global_hides`,
  forwards before it reads `creates` and before it plans either destination.
  Measured on a plain add and on the same add with `--no-worktree-copy`:
  the second printed no ladder line,
  no reservation and no copy line,
  as the evidence folder beside this page records,
  in `the-second-rounds-runs-of-the-installed-wrapper-2026-11-30.md`,
  run 1.
- It cannot refuse a destination the copy's reading does not answer,
  and it cannot name it either.
- It cannot refuse an add behind a `!` shell alias the wrapper cannot follow,
  nor one a tool makes with `/usr/bin/git` or a Git library.
  The accepted record says the same as a non-goal of the whole platform:
  `doc/decision/cli-git-policies-platform.md`,
  heading "Non-goals",
  "Making PATH shadowing impossible to bypass",
  and heading "Why a PATH wrapper",
  "Local enforcement remains best-effort fast feedback;".
- A check seated where the copy runs cannot refuse an add that `--no-worktree-copy` bypasses:
  `entry_forward_action_planning.rs:325` builds the copy only `if !copy_bypassed`,
  and `package/git-policy/cli/README.md`,
  heading "Wrapper-only options",
  says "`--no-worktree-copy` skips the ignored-state copy into a new linked worktree and the whole worktree ladder:
  Git alone makes an ordinary directory."
  The same run measured that seat's limit:
  with the control the wrapper forwarded the add before it read the destination.
- The policy stage stands ahead of all of this,
  and the wrapper's own controls are stripped before it runs.
  Measured:
  a policy refused `git switch -c topic`,
  and the same refusal came for `git switch --no-worktree-copy -c topic`,
  both in the evidence file `the-second-rounds-runs-of-the-installed-wrapper-2026-11-30.md`,
  run 1c.

## Where the place could live

### What every candidate must answer

The issue's first question asks two things of a candidate:
where the setting lives,
and what happens in a repository that names nothing.
The second has three answers,
and the revision settles which one on the issue's own premise and on the records:

- refuse none:
  a repository that names no place keeps every destination,
  as today.
  **Adopted.**
- refuse every add:
  a repository that names no place has every add refused until someone names one.
  Not offered:
  it is a built-in rule about every repository,
  which the issue's premise excludes,
  and it departs from the records that make an unlisted optional policy off.
- refuse only this repository's own place:
  the wrapper builds `.claude/worktrees` in and refuses only there,
  which is a built-in place,
  not a setting.
  Not offered:
  it is the built-in place under another name.

Seven candidates follow.
One of them is still offered,
the section of the settings file,
and the next section puts it beside the entry under `policies`.
The other six are recorded here with the source that leaves each out,
because a reader who wants one should see what excluded it:
`doc/decision/cli-git-policies-platform.md`,
heading "Policy identifiers and configuration",
"it holds one configuration with no inheritance,
so a repository that needs a shared setting writes it into that file";
rule `WTU`'s "Every worktree of this repository";
and the issue's premise.

What every candidate keeps:
the value is a path relative to the main checkout's top level,
because the rule's place is `.claude/worktrees/` in the main checkout,
and an absolute value or one with `..` would put worktrees outside the repository the rule is about.
Two more facts constrain all of them:

- The place is read from the worktree the command runs in,
  which is measured:
  an add in this repository's own settings file is read there and nowhere else
  (the evidence folder beside this page,
  run 2),
  and an add from a bare repository reads no settings file at all (run 3).
  So the place a refusal reads is the file at the commit checked out where the add runs,
  and the main checkout is named only because the rule's place is relative to it.
  The wrapper has the query that names it:
  `repo_read/repo_read_main_worktree.rs:57` builds it and `:96` reads the answer,
  with the reason at `:5` to `:7`:
  "A refusal in a linked worktree must name the checkout the shared settings belong to,
  so the person can change them on purpose there."
- The place should sit in a folder the repository ignores.
  This repository ignores `/.claude/` (`.gitignore:192`),
  which is why the wrapper's trash may stand at `.claude/cli-git-trash` in every checkout it serves
  (`worktree/the_names_and_the_manifest_of_the_trash.rs:31`,
  whose own comment says "It sits below `.claude/`,
  which the repository ignores,
  so a trash that has not been emptied yet is no untracked file.").
  A repository that does not ignore `.claude/` gets an untracked folder for every worktree,
  and the wrapper cannot add an ignore rule on the repository's behalf.

### A key in the configuration file

How it works:
a new top-level section in `monochromatic-git-policy-cli.config.jsonc`,
read at the repository top level,
holding one key for the place:

```jsonc
// monochromatic-git-policy-cli.config.jsonc
{
  "worktrees": {
    // Every worktree of this repository lives under this folder, relative to the top level.
    "place": ".claude/worktrees"
  }
}
```

The file is data,
its keys are a closed set,
and a key the schema does not accept is already a configuration failure.
`package/git-policy/cli/README.md`,
heading "Configuration",
says "An unknown key,
a wrong type or an unknown policy id is a configuration failure that exits `2` before any policy runs."
Measured,
a fixture whose settings file held `"worktrees": { "place": ".claude/worktrees" }`
had its `git worktree add` refused with status 2 and
`Unknown configuration key: worktrees. Accepted keys: policies, hooks, indexLock, landing, discardedCopies.`
The add path already loads this file:
the same measurement shows the settings file is read before an add runs,
and the file's loader is `config/config_file.rs:373` through `config/invocation_config.rs:61`.
It is read from the worktree the command runs in,
which the runs in the evidence folder beside this page show:
an add started in a linked worktree reads that worktree's file and not the main checkout's.

What it changes for good:
the place becomes part of the repository,
versioned with it,
so a clone reads the answer the commit it checked out carries,
and a tool that runs the wrapper reads it there too.
A wrong value gets the schema's own refusal,
naming the key,
before anything runs.

A repository that names nothing:
nothing changes there,
because there is no place to hold an add to.
That is the answer this page adopts ("What this revision adopts from the records").

A worktree another tool makes:
a tool that runs the wrapper reads the key and is refused like a person.
A tool that runs `/usr/bin/git` or a Git library never reads it,
and `doctor` is the only place that can report it.

What it gives up:
the key has to be added to a closed schema,
so an older wrapper meeting a repository that writes it refuses every command that reads the settings there,
with the message this page measured.
A read-only command still works,
which the same runs measured,
so `status` and `log` in such a repository are unaffected.
That cost is real for a wrapper installed on another machine and pointed at a newer clone of this repository.

Example:
in this repository,
writing `"place": ".claude/worktrees"` makes `git worktree add /var/lib/topic` refuse,
and `git worktree add .claude/worktrees/topic` proceed exactly as it does today.
In a repository with no settings file,
the same first add succeeds.

### A Git configuration key

How it works:
a key in the repository's own Git configuration,
read with one `git config --get` before the add runs,
for example `worktrees.place`.
Every worktree of the repository shares `.git/config`,
and the wrapper already reads single keys by name,
as the `--type=bool --get` calls in `lfs/lfs_upload_settings.rs` do,
and `merge/merge_second_pass_worktree.rs:381`,
and already reads the whole listing on the add path for `checkout.workers`,
in `worktree/checkout_workers.rs`.
A plain `git config --get` reads the system and global files as well,
and a `-c worktrees.place=…` on the command line would move the place for one command,
so a read that means the repository's own answer would have to say `--local`.

What it changes for good:
one key,
no new file format,
and a value a person can read and set with the tools they already use.
Every worktree of this checkout sees it,
so the answer cannot differ between two worktrees of one repository.
That is also its cost,
as the next paragraph says:
the Git file is the one thing every worktree shares,
so a worktree that should read a different place cannot.

A repository that names nothing:
same three answers as the settings-file candidate.

A worktree another tool makes:
a tool that runs the wrapper reads it;
a tool that does not,
does not.

What it gives up:
the key is not part of the repository,
so a fresh clone has no place and the rule binds nobody there,
and another machine's clone must be told again.
It also gives the wrapper a second configuration channel beside its one data file,
and the accepted record forbids exactly that,
`doc/decision/cli-git-policies-platform.md`,
heading "Policy identifiers and configuration":
"it holds one configuration with no inheritance,
so a repository that needs a shared setting writes it into that file".
A key the wrapper names itself would also be its first,
where it reads Git's own keys by name today (`checkout.workers` above).
The package's own sentence about one data file at one fixed place is about something else,
`config/config_file.rs`,
and it is about retiring executable configuration,
so this candidate is not a contradiction of it.

Example:
`git config worktrees.place .claude/worktrees` in this repository,
then `git worktree add /var/lib/topic` refuses on this machine,
and on no other clone of the repository until it is set there too.

Why it is not offered:
the accepted record above decides that a shared setting is written into the one settings file,
and it is the only record in the repository that says where a shared setting goes.
The owner may veto that reading of it,
and then this candidate is back on the table,
with the cost of a second configuration channel.

### A file under the repository's `.git`

How it works:
a small file in the wrapper's own folder inside the common Git directory,
beside the records it already keeps there:
`<common-dir>/monochromatic-git-policy-cli/worktrees-place`,
read like `registration_home.rs:76` to `:78` builds the record home
(`common_dir.join(DATA_FOLDER.current)`).

What it changes for good:
one file per repository,
shared by every worktree,
and nothing in the working tree to commit or ignore.

A repository that names nothing:
same three answers.

A worktree another tool makes:
as with the Git configuration key.

What it gives up:
nothing creates the file,
so a person must know its name and write it by hand,
and the wrapper's data folder is its own record area (`worktree_clone_binding_record/registration_home.rs:6` to `:16`),
not a place people are invited to edit.
It also shares the Git configuration key's cost:
not versioned,
not in a clone.

Example:
the same `git worktree add /var/lib/topic` refusal in this repository,
and the same silence in a fresh clone.

Why it is not offered:
it is not the repository's one settings file,
and the accepted record sends a shared setting there.
It is also a file people would have to write by hand,
into a folder the wrapper keeps for its own records.

### A place built from the source root

How it works:
the wrapper builds the place from the main checkout's root,
`<root>/.claude/worktrees`,
with a compiled-in constant,
exactly as it already builds `.claude/cli-git-trash` for every checkout it serves
(`worktree/the_names_and_the_manifest_of_the_trash.rs:31`).
No setting is read.

What it changes for good:
every repository that uses the wrapper gets the place,
with no configuration and no file to keep in step,
and this repository's rule needs no second statement of itself.

A repository that names nothing:
it is refused,
because the place is built in.
That is the "refuse every add" answer applied to every repository,
and it is what the issue's first question rules out:
the place would no longer come from the repository.

A worktree another tool makes:
still not refused;
`doctor` reports it.

What it gives up:
it imposes this repository's place on every repository the wrapper serves,
including one that keeps its worktrees somewhere else on purpose,
and it makes `.claude` a name the wrapper requires of repositories that never chose it.
It also refuses every add in a repository that does not ignore `.claude/`,
where the worktrees would show as untracked.

Example:
`git worktree add /var/lib/topic` refuses in every repository,
and there is no setting to change its mind.

Why it is not offered:
the issue's first question says the place has to come from a per-repository setting rather than be built in.
That premise is the issue's own,
and no record ratifies it,
so an owner who vetoes it has this candidate back.

### A per-worktree Git configuration key

How it works:
the same Git configuration key,
but in the per-worktree configuration that `extensions.worktreeConfig` enables,
read with `git config --worktree`.
That prerequisite is not optional:
`man git-config` on the installed Git 2.56.1 says of `--worktree` that it is like `--local`,
except that `$GIT_DIR/config.worktree` is read from or written to when `extensions.worktreeConfig` is enabled,
and that it is the same as `--local` otherwise.
So without `git config extensions.worktreeConfig true`,
the command writes the file every worktree shares,
and the example below cannot happen.

What it changes for good:
each worktree can name its own place,
which is useful where two worktrees of one repository must stand in different filesystems.

A repository that names nothing:
same three answers,
asked of each worktree.

A worktree another tool makes:
as with the Git configuration key.

What it gives up:
the place is no longer a property of the repository,
so two worktrees of one repository can disagree,
and an add run from the main checkout can put a worktree where a linked worktree would refuse one.
That is the opposite of what the rule says.
It is also the record's second configuration channel,
which the accepted record forbids.

Example:
`git config --worktree worktrees.place .claude/worktrees` in one worktree,
after the extension is turned on,
refuses there and not in the checkout beside it.

Why it is not offered:
rule `WTU` is about every worktree of one repository,
and this candidate lets two worktrees of it disagree about where worktrees go.
It also departs from the accepted record's one configuration,
and it needs a prerequisite the page's first draft left out,
as the sentences above say.

### An environment variable or a command-line switch

How it works:
a variable the wrapper reads,
like the switches it already honours (`MONOCHROMATIC_VERBOSE`,
`MONOCHROMATIC_WARN`),
or a wrapper-only flag in the command line,
like `--no-worktree-copy`.

What it changes for good:
nothing has to be committed or configured,
and a person can try a place for one command.

A repository that names nothing:
the answer depends on the shell,
not on the repository.

A worktree another tool makes:
never reads it.

What it gives up:
the setting is per process,
so two people in one repository disagree,
a script that does not export it gets no refusal,
and nothing records which place a worktree was made under.
It is not a per-repository setting at all.

Example:
`MONOCHROMATIC_WORKTREE_PLACE=.claude/worktrees git worktree add /var/lib/topic` refuses in that shell and nowhere else.

Why it is not offered:
the issue's first question says the place comes from a per-repository setting,
and this is a per-process one.
Two people in one repository get different answers,
and a script that does not export it gets no refusal.

### A rule in `AGENTS.md` alone

How it works:
no wrapper change.
The rule that already exists is the whole mechanism (rule `WTU` in `AGENTS.md`),
and people and agents who read it keep their worktrees under the place.

What it changes for good:
nothing has to be built,
and the rule already binds everyone who reads the repository's instructions.

A repository that names nothing:
a rule in this repository's `AGENTS.md` says nothing to any other repository.

A worktree another tool makes:
not refused,
and not reported either.

What it gives up:
the issue asks the wrapper to refuse,
and this candidate refuses nothing.
`AGENTS.md` is also not the wrapper's to change or to read:
the wrapper serves any repository,
and a repository's instructions are not a configuration file it can parse.
So this candidate refuses work in this repository only through a change to `AGENTS.md`,
and that is not the wrapper's to make.

Example:
`git worktree add /var/lib/topic` succeeds,
and the person who ran it either read the rule or did not.

Why it is not offered:
the issue asks the wrapper to refuse,
and this candidate refuses nothing.
Rule `WTU` binds people and agents by being read,
and no program parses it as a setting.

## The refusal as a policy or a section of its own

The second read of this page found that the first draft never considered the shape the package already
ships its optional rules in.
This section considers it,
puts it beside the section of the settings file the draft proposes,
and says what each delivers.

### What the package already settles for a rule like this

The accepted record is `doc/decision/cli-git-policies-platform.md`.
The sentences of it that decide this page:

- heading "Policy identifiers and configuration":
  "Every registered policy uses its declared default when omitted from `policies`."
- the same heading:
  "it holds one configuration with no inheritance,
  so a repository that needs a shared setting writes it into that file".
- heading "Escape hatches":
  "A per-invocation policy escape hatch is `--no-enforce-<policy-id>` in flag position."
  and "Persistent disable uses config severity `off`."
- heading "Goals":
  "Fail closed when an enabled policy cannot complete."
- heading "Non-goals":
  "Making PATH shadowing impossible to bypass".
- heading "Why a PATH wrapper":
  "Local enforcement remains best-effort fast feedback;
  CI remains authoritative."

The package restates the optional half.
`package/git-policy/cli/SPEC.md`,
the paragraph beginning "The optional policies":
those "run only where `monochromatic-git-policy-cli.config.jsonc` lists them",
and "A no-config invocation therefore runs the built-ins only."
`package/git-policy/cli/README.md`,
heading "Policies":
"Listing one with a severity is the only way to turn it on,
 and a configuration that does not name a policy behaves exactly as it did before the policy shipped."
Two fields of a registry row carry that,
`default_severity` and `off_unless_listed`
(`policy/policy_registry.rs`),
and `mono/catalog-specifiers` is the precedent:
a repository-specific rule that ships off,
and is turned on by a listing.
So the wrapper already has a shape for a rule that refuses a command in one repository,
with a severity,
a documented escape,
and findings every other refusal already uses.

### Can a policy read an add's destination?

Yes,
and the pieces are in the wrapper today.

- The pass runs for every command that reads the settings,
  at `Trigger::PreForward`,
  and it runs before the forward decision:
  `run_wrapped_command` in `invocation/entry.rs` returns the pass,
  and `forward_action` is asked after it.
- The settings it uses were loaded from the worktree the command runs in,
  in `prepare_guarded_command` (`invocation/wrapped_command.rs`),
  which is the file the runs in the evidence folder measure.
- A check is handed the facts,
  the command's words,
  and the directory the command started in:
  `ShippedChecks` (`policy/policy_checks.rs`) holds `arguments`,
  `start_directory` and `facts`,
  and the comment on `start_directory` names its reader,
  "a `worktree add` or `remove` reads its destination from there".
- The destination readers exist in `worktree/`:
  `parse_copy_destination` reads every form of Git's documented options,
  and `parse_add_plan` reads the ladder's.
- What is missing is the composition:
  `plan_copy_destination` and `plan_worktree_add` (`invocation/entry_forward_action_planning.rs`) are private,
  and they take a `ResolvedCommand`,
  whose resolver is private in `invocation/` too.

So the cost of the policy shape is a small refactor:
expose the composition so a check can call it,
with the subcommand's position from `global_layout`,
and the directory from the same `-C` chain the add path reads,
beside a descriptor row,
an option schema,
a check function,
and its tests.

The measured half of this is that the pass decides under `--no-worktree-copy`:
the control is stripped before the pass,
and a shipped policy refused `git switch -c topic`,
and refused `git switch --no-worktree-copy -c topic` with one finding
(the evidence folder beside this page,
run 1c).
So a policy sees the destination in `checks.arguments` in a form the draft's first seat never reached.

What a policy cannot read is the same list the copy's reading cannot answer:
a global option a later Git adds that the table does not know,
a destination that is a symbolic link,
and a `..` in a part that does not exist yet.
The record's "Fail closed when an enabled policy cannot complete" decides what such a refusal does:
it refuses and says it could not read the destination,
which is the example under "An add whose destination the wrapper cannot read".

### Shape A: an entry under `policies`

How it works:
the refusal is a shipped policy,
listed with a severity and one option that names the place:

```jsonc
// monochromatic-git-policy-cli.config.jsonc
{
  "policies": {
    // Every worktree of this repository lives under this folder, relative to the top level.
    "worktree-place": ["error", { "place": ".claude/worktrees" }]
  }
}
```

The registry row that ships it has `off_unless_listed: true`,
`accepts_options: true`,
and `default_severity` of `error`.
It runs in the policy stage,
where a check reads the command's words and the directory it started in,
and refuses a destination outside the place with a finding.

What it changes for good:
the place and the rule are one entry in the repository's one settings file,
so a clone carries both,
and a repository that names no place behaves as it did before the rule shipped.
The wrapper's own machinery comes with it,
a severity that can be `off` or `warn` or `error`,
a per-invocation escape,
and the JSONL finding that every other wrapper refusal prints.

What it gives up:
the policy id enters a closed schema,
so an older wrapper meeting a repository that lists it refuses every command that reads the settings,
and the run in the evidence folder measured exactly that,
with `Unknown policy ID: worktree-place` and exit 2,
run 4.
A repository can also set the severity to `warn`,
and then a worktree outside the place is made with a finding beside it,
which is the wrapper's own way of letting a rule start soft.
And the place is a policy option rather than a setting of its own,
so nothing but the policy reads it.

Example:
in this repository,
listing `worktree-place` at `error` with a place makes `git worktree add /var/lib/topic` exit 1 with the finding under "The refusal's words",
and `git worktree add --no-enforce-worktree-place /var/lib/topic` makes it through.

### Shape B: a `worktrees` section of the same file

How it works:
the place is a top-level section of the same settings file,
`{"worktrees": {"place": ".claude/worktrees"}}`,
read by the refusal itself.
The refusal is the wrapper's own check,
seated where the destination is read ("Where each shape's check stands").
The draft's candidate "A key in the configuration file" is this shape,
with its schema cost and its example.

What it changes for good:
the place is a setting of the repository and not a rule about a command,
so a tool other than the refusal can read where worktrees go,
and no policy id stands between a person and the setting.
The file stays data,
and a wrong value is a configuration failure that names the key.

What it gives up:
the key enters the same closed schema,
so an older wrapper refuses every command that reads the settings in a repository that writes it,
which the runs measured with the same exit 2,
for `Unknown configuration key: worktrees` (run 2).
There is no severity to start soft with,
and no `--no-enforce-<policy-id>` escape,
so a person who needs one add outside the place needs a new wrapper switch or `/usr/bin/git`.
The seat needs a code change of its own,
which the next section states.

Example:
the same `git worktree add /var/lib/topic` refusal,
and a repository with no settings file keeps today's behaviour.

### Where the two shapes differ

#### How strict each can be

Shape A carries a severity,
so a repository can list the rule at `warn` and see the findings before it blocks anything,
and the wrapper's own notice says a `warn` was set on a rule that is unsafe to soften.
Shape B carries no severity,
so it is on or off,
and a repository that wants to see the finding without blocking has to be given a new switch for it.

#### How a person skips it once, and stops it for good

Shape A gives `--no-enforce-worktree-place`,
which the accepted record already names as the escape of every policy,
and `"off"` as the persistent stop.
Shape B gives neither,
so its reach for a new wrapper control is a design of its own,
and the draft's own ranking put that cost inside its third question.

#### What the refusal prints

Shape A prints one JSONL finding with `policyId`,
`severity`,
`code`,
`message`,
`fix` and a `hint`,
and exits 1,
which is the shape the installed wrapper already prints for `branch-worktree-only`
(the evidence folder beside this page,
run 1c).
Shape B prints the wrapper's own prose notice with status 1,
which is the shape the ZFS route's refusals use today,
and which nothing parses as a policy.

#### Which adds each covers

The next section answers that for both,
because it turns on where the check stands rather than on which shape it is.

## What this revision adopts from the records

Each point below is a settled decision that determines one answer,
so this revision adopts it and records it,
and none of them is offered back as a question
(`AGENTS.md` rule `QGR`).
Every one is open to your veto.

- The place is written in the repository's one settings file.
  Record:
  `doc/decision/cli-git-policies-platform.md`,
  heading "Policy identifiers and configuration",
  "it holds one configuration with no inheritance,
  so a repository that needs a shared setting writes it into that file".
  Adopted:
  a candidate that keeps the place in Git's own configuration,
  in a file under `.git`,
  or in a per-worktree file is not offered,
  and the survey keeps each one's cost so a veto can bring it back.
- A repository that names no place refuses none.
  Two grounds.
  The deciding premise is the issue's own:
  no record ratifies it,
  and the triage record for the issue says of that first question "a decision no record makes".
  Given that premise,
  a repository that names no place has no place to hold an add to,
  and the two other answers either build the place in or refuse every repository's work.
  If the place is a policy option,
  the records say the same thing:
  `SPEC.md`'s "The optional policies ... run only where `monochromatic-git-policy-cli.config.jsonc` lists them,
  A no-config invocation therefore runs the built-ins only",
  and the accepted record's "Every registered policy uses its declared default when omitted from `policies`".
  Adopted and open to your veto.
- The refusal covers every add the wrapper can read a destination for.
  Record:
  rule `WTU`,
  "Every worktree of this repository,
  Git's own or a Btrfs or ZFS clone".
  Adopted:
  the refusal aims at every form,
  not only the forms the ladder plans,
  and each form no reading reaches is stated as a limit rather than offered as a weaker option.
  The issue lists the coverage among its open questions,
  so this veto is a real one.
- A skip is a policy escape and a persistent stop is a severity.
  Record:
  heading "Escape hatches",
  the two sentences quoted above.
  Adopted for shape A,
  and shape B is described with what it gives up instead.
- The places no reading reaches are the platform's own non-goals.
  Record:
  heading "Non-goals",
  "Making PATH shadowing impossible to bypass";
  heading "Why a PATH wrapper",
  "Local enforcement remains best-effort fast feedback;
  CI remains authoritative."
  Adopted:
  the page does not ask whether `/usr/bin/git`,
  a Git library,
  or a `!` alias the wrapper cannot follow should be refused,
  and it says they cannot be.
- A refusal that cannot read its input fails closed.
  Record:
  heading "Goals",
  "Fail closed when an enabled policy cannot complete."
  Adopted for both shapes:
  a destination the reading does not answer is refused with the reason,
  never let through.
- The owner declares when the route has landed.
  Rule `SGO` of `AGENTS.md`:
  only the owner declares work complete.
  Adopted:
  the page states the gate on the refusal and does not declare it met.

## Where each shape's check stands and the adds nothing reaches

The issue's second question asks which add forms a refusal covers.
The revision adopts the answer from rule `WTU`,
as "What this revision adopts from the records" says,
so what is left is where the check stands,
and the sets that no standing reaches.
The draft's three seats are answered here one by one.

### The seat of shape A

The policy stage,
which `invocation/entry.rs` reaches before `forward_action`,
and which the wrapper's own controls cannot bypass.
It covers every add Git starts through the wrapper whose settings file names a place:
a plain add,
every form the ladder serves,
every form the copy's reading answers,
and an add run from a linked worktree.
It also covers an add carrying `--no-worktree-copy`,
which the draft's first seat did not,
and that is measured in the evidence folder beside this page.

What it gives up:
an add whose destination neither reading answers is refused with the reason,
as the fail-closed goal of the record requires,
and a repository that lists the policy at `warn` gets findings and a worktree.

### The seat of shape B

`forward_action` (`invocation/entry_forward_action_planning.rs`),
after `creates` and before the copy is decided,
with one code change the draft did not state:
the early return,
`if !writes_index && copy_bypassed && !slot_command_the_global_hides`,
stands above `creates`,
so a `--no-worktree-copy` add is forwarded before the destination is read.
Measured:
the same add with and without the control printed the ladder's lines,
the reservation and the copy's lines in the first case,
and nothing but Git's own lines in the second
(the evidence folder beside this page,
run 1).
So this seat refuses every form only if that return moves below the destination read,
and moving it is part of what this shape costs.

What it gives up:
that change to the add path,
which every forwarded command takes,
and no escape hatch but the one shape B would have to invent.

### The seat the draft called "where the copy runs"

It is not offered.
`run_served` is reached only when the copy runs,
and the wrapper forwards a `--no-worktree-copy` add before it.
The run in the evidence folder shows that add forwarded with no line from the copy.
`copy_applies_with` (`worktree_copying/worktree_copy_forward.rs`) also answers false for
`WorktreeIdentity::OutsideWorktree`,
so an add started inside a Git directory never reaches that seat either.
A seat that misses the very example the draft's first option rests on cannot be offered beside it.

### The forms only the ladder plans

Not offered as a seat of its own.
It refuses only the forms the fast routes serve,
and it leaves `-f`,
`-B`,
`--orphan`,
and a destination whose parent does not exist outside the rule,
which is the opposite of rule `WTU`'s "Every worktree of this repository".
A reader who vetoes that reading of the rule has this option back,
and its cost is that a person meets the rule's enforcement only on some forms.

### The adds nothing reaches

- An add behind a `!` shell alias the wrapper cannot follow.
- An add a tool makes with `/usr/bin/git` or with a Git library.
- An add from a bare repository,
  or from inside a Git directory,
  because the settings file is not read there,
  which the runs in the evidence folder measured for a bare repository (run 3).
- An add whose destination the copy's reading does not answer,
  which is refused with the reason rather than let through,
  and which is not a place refusal at all.

The first two are the platform's own non-goals,
so this page does not pretend a refusal can reach them.
`doctor` is the only place that can report them afterwards,
and that is "What `doctor` reports".

## The refusal's words

### What the words must carry

Rule `DGT` asks for the affected input,
plain calls,
the uncertainty,
and every valid way forward.
For this refusal that means:

- the command as the person wrote it,
  quoted,
  so the input is named;
- the destination it refused,
  in the form Git would record;
- the place it expects,
  with where that place is written,
  so a person can change it;
- what did not happen:
  nothing was created,
  no branch was made,
  Git did not run;
- every way forward:
  add under the place,
  change the place,
  and (if the owner keeps one) the bypass or `/usr/bin/git`;
- where the wrapper could not read the destination,
  say so and say why,
  rather than claim a place was broken.

Two conventions the wrapper already uses,
and the refusal should keep:
the prefix `monochromatic-git-policy-cli: ` (`foundation/wrapper_names_old_and_new.rs`,
`MESSAGE_PREFIX`),
and status 1 for a refusal,
which is the status the ZFS route already answers with
(`subvolume/subvolume_command.rs:73`,
`pub const REFUSED_EXIT_CODE: i32 = 1;`,
whose own doc says "a condition stood in the way and nothing was changed").

### The same words in each shape's format

Shape A prints the words as the `message` of one finding,
with the wrapper's own fields beside it,
and exits 1:

```text
{"schemaVersion":1,"sequence":0,"type":"finding","trigger":"pre-forward","policyId":"worktree-place","severity":"error","code":"worktree-place/outside-the-place","message":"monochromatic-git-policy-cli: refused `git worktree add /var/lib/topic -b topic`: this repository keeps its worktrees under \"/home/user/Monochromatic/.claude/worktrees\" (monochromatic-git-policy-cli.config.jsonc, option worktree-place), and \"/var/lib/topic\" is not under it. Nothing was created, no branch was made, and Git did not run. Ways forward: add the worktree under the place, as in `git worktree add .claude/worktrees/topic -b topic`; change the place for this repository in monochromatic-git-policy-cli.config.jsonc; pass --no-enforce-worktree-place for this one command; or run `/usr/bin/git worktree add /var/lib/topic -b topic`, which does not go through this wrapper.","fix":"none","hint":"Add the worktree under the place the message names, change the place, pass --no-enforce-worktree-place, or run /usr/bin/git for this one add."}
```

That is the envelope the installed wrapper already prints for a policy finding,
with this policy's own values,
which the evidence folder beside this page captures for `branch-worktree-only` (run 1c).

Shape B prints the same words as one line on standard error,
with status 1,
and no field carries the reasons for a program.
The rest of this section gives the words,
so a reader can see them once in either envelope.

Every example below is a proposal.
The words name the settings file and its key,
and under shape A the same words name the policy's option instead,
as the finding above does.
Each is written for the two shapes this page still offers,
with "refuse none" for a repository that names nothing,
which this page adopts.
Where the two shapes differ in a way the words show,
the example says so.

### An add the ladder serves

```text
monochromatic-git-policy-cli: refused `git worktree add /var/lib/topic -b topic`: this repository keeps its worktrees under "/home/user/Monochromatic/.claude/worktrees" (monochromatic-git-policy-cli.config.jsonc, key worktrees.place), and "/var/lib/topic" is not under it. Nothing was created, no branch was made, and Git did not run. Ways forward: add the worktree under the place, as in `git worktree add .claude/worktrees/topic -b topic`; change the place for this repository in monochromatic-git-policy-cli.config.jsonc; or, if this worktree really must stand outside the place, run `/usr/bin/git worktree add /var/lib/topic -b topic`, which does not go through this wrapper.
```

### A form the ladder does not read

The words are the same,
and the quoted command is the person's own:

```text
monochromatic-git-policy-cli: refused `git worktree add -f /var/lib/topic -b topic`: this repository keeps its worktrees under "/home/user/Monochromatic/.claude/worktrees" (monochromatic-git-policy-cli.config.jsonc, key worktrees.place), and "/var/lib/topic" is not under it. Nothing was created, no branch was made, and Git did not run. Ways forward: add the worktree under the place, as in `git worktree add .claude/worktrees/topic -b topic`; change the place for this repository in monochromatic-git-policy-cli.config.jsonc; or, if this worktree really must stand outside the place, run `/usr/bin/git worktree add -f /var/lib/topic -b topic`, which does not go through this wrapper.
```

That the words do not change with the form is the point:
the person's question is the same,
and a second wording for a form the fast routes do not serve would teach a distinction the rule does not make.

### A destination inside the place but not directly under it

This refusal does not exist today:
the clone route declines such an add silently and the ladder serves it (see "The ZFS clone route").
If the owner wants the route's own case refused rather than served,
the words must say why,
because the place was not the problem:

```text
monochromatic-git-policy-cli: refused `git worktree add .claude/worktrees/one/two -b two`: "/home/user/Monochromatic/.claude/worktrees/one/two" is inside this repository's place, "/home/user/Monochromatic/.claude/worktrees", but this checkout keeps a managed clone only directly under that folder, and "one/two" is two names down. Nothing was created, no branch was made, and Git did not run. Ways forward: name the worktree directly under the place, as in `git worktree add .claude/worktrees/two -b two`; or run `/usr/bin/git worktree add .claude/worktrees/one/two -b two`, which does not go through this wrapper and makes an ordinary directory.
```

The owner may equally decide that this stays as today,
which is a worktree the ladder makes at any depth inside the place.

### An add whose destination the wrapper cannot read

Here the uncertainty is the message.
The refusal must not pretend it read the destination.
A destination that is a symbolic link is one case the wrapper declines today,
because Git records the resolved path and the wrapper would be comparing a place it never read:

```text
monochromatic-git-policy-cli: refused `git worktree add /var/lib/topic -b topic`: this repository keeps its worktrees under "/home/user/Monochromatic/.claude/worktrees" (monochromatic-git-policy-cli.config.jsonc, key worktrees.place), and "/var/lib/topic" is a symbolic link, so the wrapper cannot tell which folder the worktree would be recorded in and could not check it against that place. Nothing was created and Git did not run. Ways forward: name the folder itself rather than a link to it, as in `git worktree add /var/lib/topic-real -b topic`; add the worktree under the place, as in `git worktree add .claude/worktrees/topic -b topic`; or run `/usr/bin/git worktree add /var/lib/topic -b topic`, which does not go through this wrapper and records the folder the link names.
```

The other cases are a `..` in a part of the destination that does not exist yet,
and a global option a later Git adds that the copy's table does not know,
and each needs the same honesty:
say what could not be read and why.

This is the only example whose refusal would be new behaviour for a form that works today.
A check limited to the forms the ladder plans would avoid it,
at the cost of leaving every other form unreported,
and this page does not offer that check.

### A worktree another tool made

No add-time refusal exists for a worktree made with `/usr/bin/git`,
a Git library,
or a `!` shell alias the wrapper did not read.
The words that reach a person are `doctor`'s,
and the issue says what they must not do:
nothing is moved and nothing is refused after the fact.
The line below is this page's proposal for a report `doctor` does not print today,
as the first round's measurements record in their section 1,
and "What `doctor` reports" asks whether it should:

```text
monochromatic-git-policy-cli: doctor: the worktree "/var/lib/topic" is registered by this repository and is not under its place, "/home/user/Monochromatic/.claude/worktrees" (monochromatic-git-policy-cli.config.jsonc, key worktrees.place). A command this wrapper did not see made it: a tool that runs Git itself, `/usr/bin/git`, or an alias the wrapper could not read. Nothing was moved and nothing was refused. Ways forward: move it with `git worktree move /var/lib/topic .claude/worktrees/topic`; or remove it with `git worktree remove /var/lib/topic`; a worktree added later outside the place is refused.
```

### What changes under the other shape

Each sentence here is a difference a reader can check in the section that compares the two shapes.

- Under shape A,
  every example gains the escape and the finding's envelope,
  and the way forward that names `/usr/bin/git` is joined by `--no-enforce-worktree-place`.
- Under shape B,
  the examples lose that escape,
  and the only way forward outside the place is `/usr/bin/git` or a switch shape B would have to invent.
- Under a repository that names no place and refuses every add,
  the first example gains a clause naming the file and key to write,
  and every add in a repository without the file fails,
  including the ones the runs in the evidence folder measured as succeeding today.
  This page does not offer that answer.
- Under the built-in place,
  the examples say the place is the wrapper's own and that there is no setting to change it,
  so the second way forward disappears.
  This page does not offer that answer either.

## What `doctor` reports

The issue's fourth question says what must not happen:
nothing is moved and nothing is refused after the fact.
It also asks for a report.
`doctor` prints none today,
which the first round's measurements record:
a fixture with no worktree printed no line about one,
and the absence is read from `health/doctor_filesystem.rs` and `health/doctor.rs`.
So this is a decision no record makes,
and it is asked below with two candidates and one arm that offers nothing.
A fourth,
a finding that changes the exit status,
is not offered,
and the section that used to offer it now says why.

### A line in the filesystem section

How it works:
`health/doctor_filesystem.rs` already renders the section that names the place
(`zfs_lines`),
and its own words say what it does:
"the section goes to standard error after the hook report and never changes the exit status."
One more line,
printed when a registered worktree lies outside the place,
would name each such worktree and the command that moves it.
The list of registered worktrees is already read by `worktree/worktree_audit.rs` (`worktree_paths`,
private today) with `git worktree list --porcelain -z`.

What it changes for good:
the report appears where people already look for filesystem facts about worktrees,
and the exit status stays 0,
so a repository with one old worktree is not a failing repository.

What it gives up:
the section is about the checkout's filesystem,
and a place report is about the repository's registrations,
so the section's title and its one-line contract stretch a little.

### A section of its own

How it works:
a second section,
printed after the filesystem section,
only when the place is named and at least one registered worktree lies outside it.

What it changes for good:
the report has its own words,
its own tests,
and its own place in the output,
and the filesystem section keeps its contract.

What it gives up:
one more section in a report that is already long,
and one more thing to keep in step with the place's setting,
which `doctor` would have to read from the same file the refusal reads.

### Why a finding that changes the exit status is not offered

`doctor` already exits non-zero when it finds traditional hooks (`HOOKS_FOUND_EXIT_CODE`,
`health/doctor.rs`),
so a worktree outside the place could be made a finding of the same kind,
and a script could tell that a repository has one.
It is not offered because the issue rules a refusal after the fact out,
and a non-zero exit is that refusal in everything but name:
every script that runs `doctor` would treat an old worktree as a failure.
The first draft ranked it last for this reason and still offered it;
this revision does not.

### Nothing

How it works:
the place is refused for new adds,
and existing worktrees are left to the person.

What it changes for good:
nothing at all.

What it gives up:
the issue asks for the report,
and a person who never reads the issue never learns which worktrees stand outside the place.

## The ranking

The order is by what each candidate delivers of the rule for a person or an agent adding a worktree here,
as `AGENTS.md` rule `RBE` asks.
The work each one takes is a cost,
stated beside it,
and never a reason to rank it lower.

### The place's shape

Ranking:
the entry under `policies` > the `worktrees` section.

Both put the place in the repository's one settings file,
versioned with it,
and read where the add runs,
and both cost an older wrapper the same exit 2 that the evidence folder measures.
The first delivers more of what the rule needs.
A repository lists it in one clause,
and with that listing it gets a severity that can start at `warn`,
the escape the accepted record already documents,
the JSONL finding and its hint that every other refusal prints,
and the policy stage's seat,
which reaches a `--no-worktree-copy` add that the second shape's seat does not reach until its early return moves.
The second delivers the one thing the first does not:
the place is a setting of the repository and not an option of a rule,
so another tool can read it,
and no policy id stands between a person and the place.

What the first costs,
and the ranking does not count:
the destination reader has to be reachable from a check,
which the section that compares the shapes spells out,
and a repository can soften a rule the project means to enforce to `warn`.

### The seats

The draft ranked three seats for the check.
There is no ranking left to give:
one seat belongs to each shape (the section "Where each shape's check stands and the adds nothing reaches"),
and the third,
where the copy runs,
is not offered,
because the run in the evidence folder showed a `--no-worktree-copy` add forwarded before that seat.
The forms only the ladder plans are a coverage answer rather than a seat,
and rule `WTU`'s "Every worktree of this repository" leaves it out,
as the same section says.

### The `doctor` candidates

Ranking:
a line in the filesystem section > a section of its own > nothing.

- A line in the section > a section of its own:
  both report every worktree outside the place,
  and neither changes the exit status,
  but the first puts the report where a person already reads what the checkout's filesystem does with worktrees,
  while the second adds a section for one fact.
- A section of its own > nothing:
  both leave the exit status alone,
  but the first tells a person which worktrees stand outside the place,
  which is what the issue asks for,
  while the second tells nobody.


## The questions for the owner

Two questions are left.
The other points the issue leaves open are adopted from the records and stated above,
or derived from a rule and stated where they are used.
Each question is answerable without reading this page,
and each option says how it works,
what it changes for good,
what it gives up,
and one example.
The examples use an add at `/var/lib/topic` through the wrapper,
and a registered worktree at that path that the wrapper did not see made.

### Which shape the place and the refusal take

Question:
the place is written in the repository's `monochromatic-git-policy-cli.config.jsonc` either way,
because that file is where the wrapper reads a repository's shared settings.
Which shape should the place and the refusal take there?
The policy entry is recommended,
because it brings the wrapper's own severity,
escape and finding format,
and because its check stands where the wrapper's own `--no-worktree-copy` cannot bypass it.
The `worktrees` section delivers the place as a setting that any tool reading the file can see,
and needs new code for everything else.

- Option 1 (ranked first):
  a shipped policy,
  listed in `policies` with a severity and one option that names the place.
  How:
  the settings file holds `"worktree-place": ["error", {"place": ".claude/worktrees"}]`,
  the policy ships off,
  so listing it is what turns it on,
  and its check reads each add's destination in the wrapper's policy stage,
  before the forward decision and before anything about the copy.
  Changes for good:
  the place and the rule are one entry in the one file a repository already writes,
  a repository that lists nothing behaves as it did before the rule shipped,
  the severity can start at `warn`,
  `--no-enforce-worktree-place` skips the refusal for one command,
  `"off"` stops it for good,
  and the refusal is the JSONL finding with a `hint` that every other wrapper refusal prints.
  Gives up:
  a policy id enters the closed schema,
  so an older wrapper in a repository that lists it exits 2 on every command that reads the settings
  (measured for both shapes);
  a repository can set the severity to `warn`,
  and then a worktree outside the place is made with a finding beside it;
  nothing but the policy reads the place;
  and the function that reads a destination has to be made reachable from a check.
  Example:
  in this repository,
  `git worktree add /var/lib/topic` exits 1 with one JSONL finding that names the destination and the place,
  `git worktree add --no-enforce-worktree-place /var/lib/topic` proceeds,
  and a repository whose settings file lists nothing is untouched.
- Option 2:
  a `worktrees` section of the same file,
  read by the wrapper's own check in the add path.
  How:
  the settings file holds `{"worktrees": {"place": ".claude/worktrees"}}`,
  the check runs in `forward_action` after the command is known to create a worktree,
  and the early return above that point moves below the destination read,
  which is the code change this shape costs.
  Changes for good:
  the place is a setting of the repository rather than an option of a rule,
  so a tool that reads the settings file can see where worktrees go,
  and no policy id stands between a person and the place;
  a wrong value is a configuration failure that names the key.
  Gives up:
  no severity,
  so the rule is on or off;
  no `--no-enforce-*` escape,
  so one add outside the place needs `/usr/bin/git` or a new switch of its own;
  a prose refusal that no program parses;
  the same closed-schema cost as Option 1;
  and a change to the add path that every forwarded command takes.
  Example:
  `git worktree add /var/lib/topic` exits 1 with one prose refusal that names the destination and the place,
  the only way through for one command is `/usr/bin/git worktree add /var/lib/topic`,
  and a repository with no settings file is untouched.

Ranking:
Option 1 > Option 2,
because Option 1 delivers a severity,
a documented escape,
the finding format every other refusal uses,
and a check whose stage a `--no-worktree-copy` add cannot bypass,
while Option 2 delivers only a place that another tool can read,
and needs new code for the rest.

### What `doctor` prints about a worktree already outside the place

Question:
when a registered worktree lies outside the repository's place,
what should `git monochromatic-git-policy-cli doctor` print about it?
Nothing may be moved or refused after the fact,
which the issue settles,
so the choice is where the report goes and what it says.
A line in the filesystem section is recommended,
because that section already names the place and never changes the exit status.

- Option 1 (ranked first):
  a line in the filesystem section.
  How:
  the section that already names the place prints one more line for each registered worktree outside it,
  with the command that moves it,
  and the exit status stays 0.
  Changes for good:
  the report appears where a person already reads what the checkout's filesystem does with worktrees,
  and no script that runs `doctor` starts failing over an old worktree.
  Gives up:
  the section's title and its one-line contract stretch a little,
  since a place report is about the repository's registrations rather than the checkout's filesystem.
  Example:
  a repository holding a worktree at `/var/lib/topic` prints one line that names it and the place,
  names `git worktree move /var/lib/topic .claude/worktrees/topic`,
  and exits 0.
- Option 2:
  a section of its own.
  How:
  a second section is printed after the filesystem section,
  only when the place is named and at least one registered worktree lies outside it.
  Changes for good:
  the report has its own words,
  its own tests,
  and its own place in the output,
  and the filesystem section keeps its contract.
  Gives up:
  one more section in a report that is already long,
  and one more thing to keep in step with the place's setting.
  Example:
  the same worktree asks for the same move in a section of its own,
  and the filesystem section prints what it prints today.
- Option 3:
  nothing.
  How:
  new adds are refused where they stand outside the place,
  and a worktree that already stands outside it is left to the person.
  Changes for good:
  nothing is added to `doctor`.
  Gives up:
  the issue asks for the report,
  and a person who never reads the issue never learns which worktrees stand outside the place.
  Example:
  the worktree at `/var/lib/topic` is named by no command this wrapper prints,
  and a worktree added later outside the place is still refused.

Ranking:
Option 1 > Option 2 > Option 3,
because Option 1 and Option 2 both report every worktree outside the place without changing the exit status,
and Option 1 puts that report where a person already reads what the checkout's filesystem does,
while Option 3 tells nobody and is kept only so the choice to report nothing is on the table.

## What this page did not settle

- Which of the two shapes the owner takes.
  The ranking is this page's,
  and it decides nothing.
- The names.
  The policy id `worktree-place`,
  its option `place`,
  and the section's `worktrees.place` are this page's proposals;
  the owner may want another name or another place in the file.
- Whether the place is compared as a string or as a real path.
  The page proposes the real path,
  resolved like the destination,
  because a symlinked `.claude/worktrees` was measured to change recorded paths
  (`doc/planning/cli-git-btrfs-worktree.md:216`).
- Whether a destination inside the place but not directly under it is refused or served by the ladder,
  which is "A destination inside the place but not directly under it".
- What `doctor` does with a worktree whose folder is gone but whose registration remains:
  the report would have to say which of the two it read.
- Whether an add started inside a Git directory is refused.
  It reads no settings file today,
  so under either shape the place it would be refused against is not learned there.
- Nothing was measured on the ZFS clone route,
  because a route add needs a checkout mounted from a dataset whose leaf is `monochromatic-git-checkout`,
  and that needs a mount this round did not make.
- No add behind a `!` shell alias was run.
  A `--no-worktree-copy` add,
  a policy's behaviour under that control,
  and an add from a linked worktree and from a bare repository were run,
  and the evidence folder beside this page holds those runs.
- Whether the policy stage's cost is visible.
  A check that resolves a destination runs for every forwarded command,
  and this round did not weigh that against the same command with no such policy.

## What this revision did with the second pass's findings

The second read of the first draft is at
`/home/user/temp/agent/gate-read-of-the-worktree-place-proposal-2026-11-30/keep/review.md`,
a second pass by a reader of the same vendor and not an independent review.
It raised three findings it said block asking,
ten to fix before asking,
and nine minor ones.
Each is answered here by its own label,
with what this revision found when it opened the source the finding cites,
and what the page now says.

### The three that blocked asking

#### B1: the accepted policy model was never applied

Holds.
The registry's `off_unless_listed` and `accepts_options` fields,
the package's "A no-config invocation therefore runs the built-ins only",
and the record's "Every registered policy uses its declared default when omitted from `policies`"
are as the finding says.
The page now examines that shape in "The refusal as a policy or a section of its own".
It answers there whether a policy can read an add's destination,
puts that shape beside the section shape,
and neither remaining question asks what those records decide.

#### B2: the second question was not independent

Holds.
Its third option was the first question's fourth,
and its wording asked what happens "outside `.claude/worktrees`" in a repository that names no place.
The question is gone.
"Refuse none" is adopted under "What this revision adopts from the records".
The issue's own premise is named there as the deciding one.

#### B3: the third question bundled two decisions

Holds.
It was the strongest of the three.
Coverage is now adopted from rule `WTU`'s "Every worktree of this repository",
with the owner's veto open.
The skip follows from the shape the first question asks about.
The question is gone,
and the section "Where each shape's check stands and the adds nothing reaches" says what each seat covers.

### The ten to fix before asking

#### F1: the seat the draft designed does not deliver its example

Holds,
and a run now shows it.
The early return,
`if !writes_index && copy_bypassed && !slot_command_the_global_hides`,
stands above `creates` in `invocation/entry_forward_action_planning.rs`.
So a `--no-worktree-copy` add is forwarded before the destination is read.
Measured:
the plain add printed the ladder's lines,
the reservation and the copy's lines,
and the same add with the control printed none of them
(the evidence folder beside this page,
run 1).
The page now says that seat needs the early return moved below the destination read.
It also says the policy shape needs no such change.

#### F2: the first option overstated its cost

Holds,
and the runs measured both directions.
A read-only command skips the settings,
which is `classify_config_loading` in `config/config_loading.rs`.
Measured:
`git status` in a worktree whose settings file is invalid exits 0
(the evidence folder beside this page,
run 2's last step and run 4's second step).
The page now says an older wrapper refuses every command that reads the settings.
It also says `status`,
`log` and `diff` are not among them.

#### F3: the draft did not say which settings file is read

Holds,
and the runs show it in three directions.
An add reads the file of the worktree it runs in.
A worktree does not read the main checkout's file.
A bare repository reads none at all
(the evidence folder beside this page,
run 2 and run 3).
The page now says which file is read.
It keeps a reason for one shape over the other only among the two shapes that remain.
It also says the Git key's shared file is a cost rather than a merit.

#### F4: the fifth option left out its prerequisite

Holds.
`man git-config` on the installed Git 2.56.1 says `--worktree` is `--local` unless
`extensions.worktreeConfig` is enabled.
The candidate now carries that sentence.
Rule `WTU`'s "Every worktree of this repository" excludes it anyway.

#### F5: the questions cited sections they did not contain

Holds.
It is moot for the questions that remain.
Each one now carries its ranking and the reason for each adjacent pair in its own text.
Neither names a section of this page.

#### F6: options lacked the parts the preface promised

Holds.
Every option of the two questions now has How,
Changes for good,
Gives up,
and Example.
The one arm with nothing to add says what it adds and what it gives up.

#### F7: facts their sources lack

Holds in both places.
The draft's sentence that "the next `doctor` names the worktree and the command that moves it"
described something `doctor` does not print.
It is now marked as this page's proposal.
The sentence "Three questions settle the four the issue leaves open" is gone.
What the page asks and what it adopts are now stated one by one at the top of "What nothing decides yet".

#### F8: options the page itself disqualifies were offered

Holds.
The built-in place and the per-worktree key are no longer options.
Each appears in the survey with the source that leaves it out.
The record that bears on the place's home is quoted there and in "What this revision adopts from the records".
The issue's premise is named as the issue's own,
with no record ratifying it.

#### F9: the page declared the ZFS route landed

Holds.
The plan's own state says "nothing of the route is installed".
Only the owner declares work complete,
which rule `SGO` of `AGENTS.md` says.
The page now states what is on `main` and states the gate.
It says whether the wait is over is the owner's to say.

#### F10: "the smallest change" was offered as a merit

Holds.
The option that carried it is not offered.
The ranking now states each shape's cost beside what it delivers,
which rule `RBE` asks for.

### The nine minor ones

#### M1: line and count drift

Holds.
Rule `WTU` stands at `AGENTS.md:817` today.
The count commands now answer 146 files and 717 occurrences,
for `rg -l "claude/worktrees" doc/decision doc/planning`,
with this page and its evidence folder standing.
The page now names rules,
headings and sentences instead of lines wherever a line had drifted.
Every count is stated with the command and the day that answered it.

#### M2: a wrong citation for single-key reads

Holds.
The `--get-regexp` listing is in `lfs/lfs_upload_settings.rs`,
and single keys are read by name there at `:427` and `:455`.
The page now names the single-key calls rather than the listing.

#### M3: "contradicts" for a Git configuration key

Holds.
`config/config_file.rs` is about retiring executable configuration.
The wrapper also already reads Git's own keys,
`checkout.workers` among them.
The page now says a key the wrapper names itself would be its first.
It uses the accepted record rather than that comment to exclude the candidate.

#### M4: a Git configuration key is not only `.git/config`

Holds.
A plain `--get` reads system and global values,
and a `-c` moves the place for one command.
The candidate now says so,
and it says a repository answer would have to be `--local`.

#### M5: the page cited a scratch folder with no path

Holds.
The measurements now live in the evidence folder beside the page,
and the page cites that folder.

#### M6: the seat where the copy runs does not see every add

Holds.
`copy_applies_with` answers false for `WorktreeIdentity::OutsideWorktree`
(`worktree_copying/worktree_copy_forward.rs`).
The seat is not offered,
and the reason names that answer.
The same run also showed a `--no-worktree-copy` add forwarded before that seat.

#### M7: an example leaned on another question's answer

Holds.
It is moot.
The question it leaned on is gone,
and every example of the two that remain stands alone.

#### M8: the page never said Git has no placement setting

Holds.
`man git-worktree` on the installed Git 2.56.1 names `worktree.guessRemote` and `worktree.useRelativePaths`,
and neither places a worktree.
The page now says so in the section that surveys the candidates.

#### M9: the habit of passing `--no-worktree-copy` had no source

Holds.
The practice is recorded in four files of this repository,
`package/translation-repair/doc/audit-ledger-process-shell-commands-and-tasks.md`,
`package/translation-repair/doc/mistake-prevention-shell-edits-commits-and-agents.md`,
`package/translation-repair/doc/audit-ledger-process-agents-and-briefs.md`,
and `doc/troubleshooting/mise-detached-worktree-trust.md`.
`doc/handover/cli-git-native-policy-engine.md`,
heading "`--no-worktree-copy` is a general control",
says it is "recognized wherever the other general controls are".
The page no longer offers the seat that made that habit decisive,
and it says the control is a general one.

### What this revision did not verify

- Nothing of the refusal exists,
  so no run shows a refusal.
  Every claim about what a refusal would do rests on the source this page names,
  and it is marked as such where it is made.
- The policy shape's cost was read from the source and not built.
  No check was written,
  and the claim that the destination reader and its resolver are private is a reading of them.
- The local file's own version and Git's version were read from the installed wrapper.
  Nothing of this repository and nothing of the wrapper's crate was compiled.
- No ZFS route add,
  no `!` alias add,
  and no add from inside a Git directory were run.
- The sentence that `doctor` prints no line about a worktree outside the place
  rests on the first round's measurement and on the source it names.
  This round did not register such a worktree and run `doctor`.
- Every quoted sentence of a record was checked against its file with `grep` before this page was committed.

## Decided on 2026-11-30T17:35:58-05:00

The project chose the ordinary policy,
with the shared points the question listed.
The record is
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The shape of the worktree rule (issue 6313)".
The page's second question is not asked:
`doctor` reports only,
in a section of its own,
with its exit status unchanged.
Nothing is built until the project says the ZFS clone route has landed.
The sections of this page that still read as questions are kept as the record of how the choice was reached.
