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

`AGENTS.md` rule `WTU`,
at `AGENTS.md:794`,
binds people and agents in this repository:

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

The route has landed:
`run_a_zfs_add` (`worktree_clone_add_route/add_route_run.rs:107`) is called from the wrapper's one add path
(`worktree_copying/worktree_copy_forward.rs:329`),
and `package/git-policy/cli/README.md:838` to `:840` describes one case:
  an add at `.claude/worktrees/<name>` on a checkout that is the mount of `monochromatic-git-checkout`.
So the thing the issue waited for is here,
and the refusal is the part still owed.

### Every record that names the place after it

Two searches measure the field,
and both count this page,
so each is stated with and without it:
`rg -l "WTU" doc/decision doc/planning` names 11 files,
this page among them,
so 10 records cite the rule;
`rg -l "claude/worktrees" doc/decision doc/planning` names 139 files,
this page among them,
and `rg -c "claude/worktrees" doc/decision doc/planning` counts 696 occurrences.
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
  `WTU` stands at `AGENTS.md:794` today.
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

- Where a per-repository place would live.
- What happens in a repository that names none.
- Which add forms a refusal covers.
- What the refusal says.
- What `doctor` reports about a worktree that already stands outside the place.

Nothing in `package/git-policy/cli/SPEC.md` or its `README.md` names a place:
the one data file of repository settings the wrapper reads is the settings file,
`package/git-policy/cli/README.md:6173`:
"The wrapper reads `monochromatic-git-policy-cli.config.jsonc` at the repository top level."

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
The full output is in the round's scratch folder,
`keep/measurements-of-the-add-forms-and-doctor-2026-11-30.md`.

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
  before Git runs.
- It cannot refuse a destination the copy's reading does not answer,
  and it cannot name it either.
- It cannot refuse an add behind a `!` shell alias,
  nor one a tool makes with `/usr/bin/git` or a Git library.
- It cannot refuse an add that `--no-worktree-copy` bypasses,
  if the refusal is written where the copy runs:
  `entry_forward_action_planning.rs:325` builds the copy only `if !copy_bypassed`,
  and `package/git-policy/cli/README.md:4081` says "`--no-worktree-copy` skips the ignored-state copy into a new linked worktree and the whole worktree ladder:
  Git alone makes an ordinary directory."

## Where the place could live

### What every candidate must answer

The issue's first question asks two things of a candidate:
where the setting lives,
and what happens in a repository that names nothing.
The second has three answers,
and a candidate does not choose it by itself:

- refuse none:
  a repository that names no place keeps every destination,
  as today.
- refuse every add:
  a repository that names no place has every add refused until someone names one.
- refuse only this repository's own place:
  the wrapper builds `.claude/worktrees` in and refuses only there,
  which is a built-in place,
  not a setting.

The value itself,
in every candidate this page designs,
is a path relative to the main checkout's top level,
because the rule's place is `.claude/worktrees/` in the main checkout,
and an absolute value or one with `..` would put worktrees outside the repository the rule is about.
Two more facts constrain all of them:

- The main checkout is not always where the command runs.
  An add can be run from a linked worktree,
  whose root is not the main checkout,
  so the refusal must ask Git which worktree is the main one,
  and the wrapper already has that query:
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
and a key the schema does not accept is already a configuration failure:
`package/git-policy/cli/README.md:6206` to `:6207` says "An unknown key,
a wrong type or an unknown policy id is a configuration failure that exits `2` before any policy runs.",
and measured,
a fixture whose settings file held `"worktrees": { "place": ".claude/worktrees" }`
  had its `git worktree add` refused with status 2 and
`Unknown configuration key: worktrees. Accepted keys: policies, hooks, indexLock, landing, discardedCopies.`
The add path already loads this file:
the same measurement shows the settings file is read before an add runs,
and the file's loader is `config/config_file.rs:373` through `config/invocation_config.rs:61`.

What it changes for good:
the place becomes part of the repository,
versioned with it,
so a fresh clone,
another machine and a worktree made by any tool all read the same answer.
A wrong value gets the schema's own refusal,
naming the key,
before anything runs.

A repository that names nothing:
with "refuse none",
nothing changes there;
with "refuse every add",
every add in that repository fails until the key is written,
and the refusal has to say which file and which key to write;
with "refuse only this repository's own place",
the key cannot express that,
because it is the built-in place that refuses.

A worktree another tool makes:
a tool that runs the wrapper reads the key and is refused like a person.
A tool that runs `/usr/bin/git` or a Git library never reads it,
and `doctor` is the only place that can report it.

What it gives up:
the key has to be added to a closed schema,
so an older wrapper meeting a repository that writes it refuses every command there,
with the message this page measured.
That cost is real for a wrapper installed on another machine and pointed at a newer clone of this repository.
It also gives up the promise that a repository without the file behaves exactly as before,
if the owner chooses "refuse every add".

Example:
in this repository,
writing `"place": ".claude/worktrees"` makes `git worktree add /var/lib/topic` refuse,
and `git worktree add .claude/worktrees/topic` proceed exactly as it does today.

### A Git configuration key

How it works:
a key in the repository's own Git configuration,
read with one `git config --get` before the add runs,
for example `worktrees.place`.
Every worktree of the repository shares `.git/config`,
and the wrapper already reads single keys by name (`lfs/lfs_upload_settings.rs:211`,
`merge/merge_second_pass_worktree.rs:381`),
and already reads the whole listing on the add path for `checkout.workers` (`worktree/checkout_workers.rs:47`,
`:221`).

What it changes for good:
one key,
no new file format,
and a value a person can read and set with the tools they already use.
Every worktree of this checkout sees it,
so the answer cannot differ between two worktrees of one repository.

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
which contradicts the package's own statement at `config/config_file.rs:4`:
"Configuration is one data file at one fixed place;".

Example:
`git config worktrees.place .claude/worktrees` in this repository,
then `git worktree add /var/lib/topic` refuses on this machine,
and on no other clone of the repository until it is set there too.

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

### A per-worktree Git configuration key

How it works:
the same Git configuration key,
but in the per-worktree configuration that `extensions.worktreeConfig` enables,
read with `git config --worktree`.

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

Example:
`git config --worktree worktrees.place .claude/worktrees` in one worktree
refuses there and not in the checkout beside it.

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

### A rule in `AGENTS.md` alone

How it works:
no wrapper change.
The rule that already exists (`AGENTS.md:794`) is the whole mechanism,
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

## Which adds a refusal can cover

The issue's second question.
Three candidates,
and one limit none of them removes.

### Every add the wrapper reads, before the copy is chosen

How it works:
one check in `forward_action` (`invocation/entry_forward_action_planning.rs`),
after `creates` and before the copy is decided,
refusing when the copy's destination is outside the place.
It covers the plain add,
every form the ladder serves,
every form the copy's reading answers,
an add from a linked worktree or a bare repository,
and the ZFS clone route,
because the route is asked after it.

What it changes for good:
one refusal for every form,
in one place,
with the same words,
and `--no-worktree-copy` no longer skips it,
because the copy is not what runs the check.
The named bypass would then have to be a new switch,
as the other guards have one
(`--no-enforce-<policy id>`,
`package/git-policy/cli/README.md:4071`).

What it gives up:
`--no-worktree-copy` loses a meaning it has today (a way to have Git make the worktree alone),
and a person who wants an add outside the place must use `/usr/bin/git` or the new bypass.

### Every add the wrapper reads, where the copy runs

How it works:
the same check,
seated in `run_served` (`worktree_copying/worktree_copy_forward.rs:314`),
where `facts.destination` is already in hand.

What it changes for good:
no existing switch changes meaning,
and `--no-worktree-copy` is the escape hatch the wrapper already documents
(`package/git-policy/cli/README.md:4081`).

What it gives up:
the documented opt-out silently skips the repository's rule,
so an agent that habitually passes `--no-worktree-copy` is never refused,
and the rule's enforcement depends on a flag meant for something else.

### Only the forms the ladder plans

How it works:
the check runs only when `add_plan.is_some()`,
which is the narrowest set and the one the clone route already requires
(`worktree_copying/worktree_copy_forward.rs:327`).

What it changes for good:
the smallest change,
and no new reading of any command line.

What it gives up:
a form the ladder does not read (`-f`,
`-B`,
`--orphan`,
a destination whose parent does not exist) is not refused,
so the place binds only the forms the fast routes serve,
and a person learns the rule by accident.

### The adds no reading reaches

An add behind a `!` shell alias,
an add a tool makes with `/usr/bin/git` or a Git library,
and an add whose destination the copy's reading does not answer cannot be refused by any of the three.
The only thing the wrapper can do about them is report them afterwards,
which is "What `doctor` reports".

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

Every example in this section is a proposal,
written for the ranked-first candidate:
a place in the settings file,
"refuse none" for a repository that names nothing,
and the check seated before the copy is chosen.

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

This is the only example whose refusal would be new behaviour for a form that works today,
and it is the candidate "Only the forms the ladder plans" that avoids it.

### A worktree another tool made

No add-time refusal exists for a worktree made with `/usr/bin/git`,
a Git library,
or a `!` shell alias the wrapper did not read.
The words that reach a person are `doctor`'s,
and the issue says what they must not do:

```text
monochromatic-git-policy-cli: doctor: the worktree "/var/lib/topic" is registered by this repository and is not under its place, "/home/user/Monochromatic/.claude/worktrees" (monochromatic-git-policy-cli.config.jsonc, key worktrees.place). A command this wrapper did not see made it: a tool that runs Git itself, `/usr/bin/git`, or an alias the wrapper could not read. Nothing was moved and nothing was refused. Ways forward: move it with `git worktree move /var/lib/topic .claude/worktrees/topic`; or remove it with `git worktree remove /var/lib/topic`; a worktree added later outside the place is refused.
```

### What changes under another answer

- With "refuse every add" for a repository that names nothing,
  the first example gains a clause naming the file and key to write,
  and every add in a repository without the file fails,
  including the ones this page measured as succeeding today.
- With a Git configuration key instead of the settings file,
  every example names `git config worktrees.place .claude/worktrees` rather than the file and the key.
- With the built-in place,
  the examples say the place is the wrapper's own and that there is no setting to change it,
  so the second way forward disappears.
- With the check seated where the copy runs,
  the examples name `--no-worktree-copy` as the bypass,
  and the third way forward becomes that flag rather than `/usr/bin/git`.

## What `doctor` reports

The issue's fourth question says what must not happen:
nothing is moved and nothing is refused after the fact.
The report itself has three candidates.

### A line in the filesystem section

How it works:
`health/doctor_filesystem.rs` already renders the section that names the place
(`:316` to `:330`,
`zfs_lines`),
and its own words at `:18` to `:20` say what it does:
"the section goes to standard error after the hook report and never changes the exit status."
One more line,
printed when a registered worktree lies outside the place,
would name each such worktree and the command that moves it.
The list of registered worktrees is already read by `worktree/worktree_audit.rs:354` (`worktree_paths`,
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
its own tests and its own place in the output,
and the filesystem section keeps its contract.

What it gives up:
one more section in a report that is already long,
and one more thing to keep in step with the place's setting.

### A finding that changes the exit status

How it works:
`doctor` already exits non-zero when it finds traditional hooks (`HOOKS_FOUND_EXIT_CODE`,
`health/doctor.rs`),
so a worktree outside the place could be a finding of the same kind.

What it changes for good:
a script can tell that a repository has a worktree outside its place.

What it gives up:
it refuses a repository after the fact,
which the issue rules out,
and it turns every repository with one old worktree into a failing one for every script that runs `doctor`.

### Nothing

How it works:
the place is refused for new adds and existing worktrees are left to the person.

What it changes for good:
nothing at all.

What it gives up:
the issue asks for the report,
and a person who never reads the issue never learns which worktrees stand outside the place.

## The ranking

The order is by what each candidate delivers of the rule for a person or an agent adding a worktree here,
not by the work each one takes.

### The place candidates

Ranking:
A > B > C > D > E > G > F,
where A is the settings-file key,
B the Git configuration key,
C the file under `.git`,
D the built-in place,
E the per-worktree Git configuration key,
G the environment variable or switch,
and F the `AGENTS.md` rule alone.

- A > B:
  both are per repository and both are read on the add path,
  but A is versioned with the repository,
  so a fresh clone,
  another machine and a worktree made by another tool all read the same place,
  while B lives in `.git/config`,
  which a clone does not carry and a second machine must be told again.
- B > C:
  both are unversioned,
  but B is a setting a person can read,
  set and inspect with the tools they already use,
  while C is a file in the wrapper's own record folder that nothing documents and nothing creates.
- C > D:
  both refuse an add outside the place,
  but C refuses only in a repository that named the place,
  while D refuses in every repository the wrapper serves,
  which is the one thing the issue's first question forbids.
- D > E:
  both refuse without a committed setting,
  but D refuses once for the whole repository,
  while E needs the key in each worktree's configuration and lets two worktrees of one repository disagree.
- E > G:
  both are weaker than a repository setting,
  but E is at least attached to the repository's worktrees and survives a new shell,
  while G is per process and two people in one repository get different answers.
- G > F:
  G can refuse an add when the variable is set,
  while F refuses nothing at the moment of the add
  and asks people to obey a rule they must first read.

### The add-form candidates

Ranking:
every add the wrapper reads,
before the copy is chosen > the same check where the copy runs > only the forms the ladder plans.

- Before the copy > where the copy runs:
  both check the same destination,
  but the first cannot be skipped by `--no-worktree-copy`,
  so an agent that passes that flag out of habit is still refused,
  while the second makes a flag meant for the ignored-state copy the repository's way around its own rule.
- Where the copy runs > only the ladder's forms:
  both are small changes,
  but the second leaves every form the ladder does not read outside the rule,
  and those are exactly the forms a person meets when the fast routes decline.

### The `doctor` candidates

Ranking:
a line in the filesystem section > a section of its own > nothing > a finding that changes the exit status.

- A line in the section > a section of its own:
  both report every worktree outside the place and neither changes the exit status,
  but the first puts the report where a person already reads what the checkout's filesystem does with worktrees,
  while the second adds a section for one fact.
- A section of its own > nothing:
  both leave the exit status alone,
  but the first tells a person which worktrees stand outside the place,
  which is what the issue asks for,
  while the second tells nobody.
- Nothing > a finding that changes the exit status:
  both leave the worktrees where they are,
  but a non-zero exit makes every script that runs `doctor` treat an old worktree as a failure,
  which is a refusal after the fact in everything but name.

## The questions for the owner

Three questions settle the four the issue leaves open.
Each is answerable without reading this page,
and each option says how it works,
what it changes for good,
what it gives up,
and one example.
The examples use an add at `/var/lib/topic` through the wrapper,
and a worktree an editor's plugin makes by running `/usr/bin/git worktree add`.

### Where the place comes from

Question:
where should the wrapper learn the folder a repository keeps its worktrees under?

- Option 1 (ranked first):
  a key in the repository's `monochromatic-git-policy-cli.config.jsonc`.
  How:
  a `worktrees.place` value such as `.claude/worktrees`,
  read at the repository top level,
  versioned with the repository.
  Changes for good:
  a clone and another machine read the same place,
  and a wrong value is a configuration failure that names the key before anything runs.
  Gives up:
  an older wrapper pointed at a repository that writes the key refuses every command there.
  Example:
  if this repository writes `"place": ".claude/worktrees"`,
  `git worktree add /var/lib/topic` is refused,
  while a repository with no such file keeps today's behaviour.
- Option 2:
  a Git configuration key in the repository's own `.git/config`.
  How:
  `git config worktrees.place .claude/worktrees`,
  read before the add runs.
  Changes for good:
  no new file format,
  and every worktree of the checkout shares it.
  Gives up:
  a fresh clone has no place,
  so the rule binds nobody there until someone sets it again.
  Example:
  `git worktree add /var/lib/topic` refuses on this machine,
  and a fresh clone of the same repository lets it through.
- Option 3:
  a file in the wrapper's folder inside `.git`.
  How:
  `<common-dir>/monochromatic-git-policy-cli/worktrees-place`,
  read like the wrapper's own records.
  Changes for good:
  nothing in the working tree to commit or ignore.
  Gives up:
  nothing creates the file,
  so a person must know its name and write it by hand.
  Example:
  the same refusal on this machine,
  and the same silence in a fresh clone.
- Option 4:
  the wrapper builds `.claude/worktrees` in,
  with no setting.
  How:
  a compiled-in place under the main checkout's root,
  like `.claude/cli-git-trash` today.
  Changes for good:
  every repository gets the place,
  with nothing to configure.
  Gives up:
  it refuses work in repositories that never chose this place,
  which the issue says the place must not do.
  Example:
  `git worktree add /var/lib/topic` refuses in every repository,
  and no setting can change it.
- Option 5:
  a per-worktree Git configuration key.
  How:
  `git config --worktree worktrees.place .claude/worktrees` in each worktree.
  Changes for good:
  two worktrees of one repository can stand in different filesystems on purpose.
  Gives up:
  the place stops being a property of the repository,
  so the checkout and a linked worktree can disagree.
  Example:
  one worktree refuses an add at `/var/lib/topic` and the checkout beside it allows one.

Ranking:
Option 1 > Option 2 > Option 3 > Option 4 > Option 5,
for the reasons in "The place candidates".

### What a repository that names nothing does

Question:
when a repository has no place written anywhere,
what should the wrapper do with an add outside `.claude/worktrees`?

- Option 1 (ranked first):
  refuse none.
  A repository that names no place keeps every destination,
  as today,
  so the wrapper changes nothing for repositories that never asked for a place.
  Gives up:
  a repository that never writes the place gets no refusal,
  which includes a fresh clone of this repository until the key is committed.
  Example:
  `git worktree add /var/lib/topic` in a repository with no settings file succeeds,
  and in this repository it is refused once the place is written.
- Option 2:
  refuse every add until a place is named.
  Changes for good:
  no repository can add a worktree anywhere without saying where its worktrees go.
  Gives up:
  every repository that uses the wrapper and has not written the key fails every add,
  including repositories that never wanted a place,
  and the failure arrives on the first add after an upgrade.
  Example:
  `git worktree add /var/lib/topic` fails in a repository with no settings file,
  with a message naming the file and key to write.
- Option 3:
  refuse only this repository's own place.
  How:
  the wrapper builds `.claude/worktrees` in and refuses only there,
  so a repository that names nothing still gets the built-in place.
  Gives up:
  it is the built-in place of Option 4 of the first question,
  with the same cost,
  and the setting exists only to move the place,
  not to choose whether there is one.
  Example:
  `git worktree add /var/lib/topic` is refused in a repository that never configured anything.

Ranking:
Option 1 > Option 2 > Option 3,
because Option 1 keeps the wrapper's promise that a repository without the file behaves as before,
Option 2 makes an upgrade refuse work nobody asked to change,
and Option 3 is a built-in place under another name.

### Which adds are refused, and what skips the refusal

Question:
which adds should the refusal cover,
and what should be able to skip it?

- Option 1 (ranked first):
  every add the wrapper reads,
  checked before the copy is chosen,
  skipped only by a new named switch such as `--no-enforce-worktree-place`.
  Changes for good:
  one refusal for every form,
  and no existing flag silently skips it.
  Gives up:
  `--no-worktree-copy` stops being a way to make a worktree anywhere with Git alone.
  Example:
  `git worktree add -f /var/lib/topic` is refused like the plain form,
  and `git worktree add --no-worktree-copy /var/lib/topic` is refused too,
  until `--no-enforce-worktree-place` is passed.
- Option 2:
  every add the wrapper reads,
  checked where the copy runs,
  with `--no-worktree-copy` as the skip.
  Changes for good:
  no switch changes meaning,
  and the documented opt-out is the way around the rule.
  Gives up:
  an agent that always passes `--no-worktree-copy` is never refused,
  so the rule depends on a flag meant for the ignored-state copy.
  Example:
  `git worktree add /var/lib/topic` is refused,
  and `git worktree add --no-worktree-copy /var/lib/topic` succeeds.
- Option 3:
  only the forms the ladder plans.
  Changes for good:
  the smallest change,
  and no new reading of any command line.
  Gives up:
  a form the ladder does not read,
  and a destination whose parent does not exist yet,
  are not refused.
  Example:
  `git worktree add -b topic /var/lib/topic` is refused,
  and `git worktree add -f /var/lib/topic` succeeds.

None of the three covers an add a tool makes with `/usr/bin/git` or a Git library,
nor one behind a `!` shell alias the wrapper did not read.
Those are reported by `doctor`,
never refused,
and the example is a worktree an editor's plugin makes by running `/usr/bin/git worktree add /var/lib/topic`:
the add succeeds,
and the next `doctor` names the worktree and the command that moves it.

Ranking:
Option 1 > Option 2 > Option 3,
for the reasons in "The add-form candidates".

## What this page did not settle

- Which candidate the owner takes.
  The ranking is this page's,
  and it decides nothing.
- The exact key name and its shape.
  `worktrees.place` is the page's proposal;
  the owner may want it under an existing section or named otherwise.
- Whether the place is compared as a string or as a real path.
  The page proposes the real path,
  resolved like the destination,
  because a symlinked `.claude/worktrees` was measured to change recorded paths
  (`doc/planning/cli-git-btrfs-worktree.md:216`).
- Whether a destination inside the place but not directly under it is refused or served by the ladder,
  which is "A destination inside the place but not directly under it".
- What `doctor` does with a worktree whose folder is gone but whose registration remains:
  the report would have to say which of the two it read.
- Whether the refusal's seat changes `--no-worktree-copy` for other commands,
  which is the third question's Option 1.
- Nothing was measured on the ZFS clone route,
  because a route add needs a checkout mounted from a dataset whose leaf is `monochromatic-git-checkout`,
  and that needs a mount this round did not make.
- No add behind a `!` shell alias,
  no add with `--no-worktree-copy`,
  and no add from a linked worktree was run:
  those claims rest on the code lines this page names.
