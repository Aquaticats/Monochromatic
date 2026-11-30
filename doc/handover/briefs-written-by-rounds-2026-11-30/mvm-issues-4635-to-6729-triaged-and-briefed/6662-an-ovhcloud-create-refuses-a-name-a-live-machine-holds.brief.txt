```text
NAME: mvm-cli-an-ovhcloud-create-refuses-a-name-a-listed-machine-already-holds
KIND: fix
ISSUES: 6662
TITLE: On OVHcloud a create or clone refuses a name a listed machine holds, in one sentence naming its status and the command that destroys it, and the ambiguous state has a way out that needs no `destroy --all`.
 CPU: 400
MEMORY: 12G
QUOTE: package/mvm/cli/src/backend/ovh/instances.ts :: OVHcloud does not make an instance name unique, so a create under a name the project still lists as deleting would leave two machines whose names mvm cannot tell apart, and every later lookup by that name would refuse as ambiguous.
QUOTE: package/mvm/cli/src/backend/ovh/instances.ts :: ambiguous: ${String(matches.length,)} mvm-managed OVHcloud instances named ${name}
QUOTE: package/mvm/cli/README.md :: `create` and `clone` refuse a name the project is still deleting, because OVHcloud does not make instance names unique, and a second machine of that name would make every later lookup on it ambiguous.
QUOTE: package/mvm/cli/src/fixture.cloud-api-stand-in.ts :: A `DELETE` removes the named entry, so a destroy that waits for the listing to let its machine go reads the listing it asked for.
QUOTE: AGENTS.md :: Before options, research and record relied-on concepts, even familiar terms; distinguish facts, assumptions, and limits.
QUOTE: AGENTS.md :: Distinct options: pros + cons for each, then "Ranking: B > A > C, because ..." giving the reason for every adjacent pair.
REPORT: whether the issue held and what showed it, the refusal's sentence whole and the case that holds it red then green, the candidates for a way out with the ranking and each adjacent pair's reason, what the owner must decide and why, the README sentences changed, the tasks run, and what you did not verify
```

BODY:

## What this is

`package/mvm/cli` builds `mvm`,
the tool this repository uses to make,
run commands in,
copy files to and destroy virtual machines.
Its OVHcloud Public Cloud backend makes machines that are billed by the second,
under names prefixed `mvm-`.

OVHcloud does not make instance names unique.
So a `create` under a name a machine already holds makes a second machine of that name,
and every later command that finds a machine by name refuses:

```text
ambiguous: 2 mvm-managed OVHcloud instances named <name>
```

That refusal comes from `mvmInstancesNamed` in `package/mvm/cli/src/backend/ovh/instances.ts` and it is what `exec`,
`push`,
`pull`,
`shell` and `destroy` all meet,
so neither machine can be reached by name.
Only `destroy --all` reaches them,
and that deletes every other machine of the project too.

One half of this was mended by the round that made the destroy wait (2026-11-28,
merged in `9afd7194ab`'s line of work):
`assertNameIsNotDeleting` refuses a name the project still lists as `DELETING`,
because a machine being deleted and a new one of the same name would also be ambiguous.
Its own doc comment says why the plainer case was left:

> OVHcloud does not make an instance name unique,
> so a create under a name the project still lists as deleting would leave two machines whose names mvm cannot tell apart,
> and every later lookup by that name would refuse as ambiguous.

A machine that is running is not refused.
Nothing in `create` or `clone` asks the listing about a live machine of that name,
and `package/mvm/cli/README.md` says only that the two commands refuse a name the project is still deleting.

What the issue asks for,
in its own words:

> Asked for:
> `create` and `clone` refuse a name a listed machine already holds,
> in one sentence that names the machine's status and the command that destroys it;
> a unit test against the HTTP stand-in,
> shown red first;
> and a way out of the ambiguous state that does not need `destroy --all` (for example a destroy that takes a machine's identifier),
> designed and said in the README.
> Not measured:
> whether the Hetzner backend has the same hole;
> its servers are found by label.

The last sentence is a fact you should keep true rather than act on:
the Hetzner backend finds a server by its ownership label and its exact name,
and the issue records that it was not measured.
Say in your report whether you measured it;
do not change the Hetzner backend in this round.

## Your task

One thing:
a name that is one machine,
and a way out for a name that is two.

1. **The refusal.**
   `create` and `clone` ask the project's listing about the name before they make anything,
   and refuse a name any listed machine holds,
   whatever its status:
   running,
   `ACTIVE`,
   `DELETING`,
   any status the schema names.
   The sentence is one sentence,
   and it carries three things:
   the machine's name as a person typed it,
   the status the listing gave,
   and the command that ends it.
   Read `assertNameIsNotDeleting`'s own sentence beside it and keep the two consistent:
   a person who meets either one should recognise the other.
   A machine the listing calls `DELETED` is not a machine:
   the README's section on the listing already says its name is free again,
   and that stays.
2. **Where the check goes.**
   Both callers must reach it:
   `provisioning.ts` for a create and `lifecycle.ts` for a clone.
   If the two need different sentences (a clone's destination is a name the project may already hold),
   say why in your report rather than duplicating the check.
3. **The way out of the ambiguous state.**
   Machines made before this refusal may already share a name,
   and the only remedy today is `destroy --all`.
   Design each candidate until its disqualifying problem shows.
   For each,
   say how it works,
   what a person types,
   what it changes for good,
   and what it gives up.
   Rank them by what each gives a person standing in front of two machines with one name,
   with the reason for every adjacent pair (rule `OPT` of `AGENTS.md`).
   Build the best one only if it needs no decision the project has not made.
   If the choice of surface (a new option,
   a new positional word,
   a new command) is a decision,
   put the ranking and the question in your report and build nothing for it.
   Rule `BRQ` of `AGENTS.md` holds:
   your own ideas are suggestions,
   labelled so.
   - a destroy that takes an instance identifier as well as a name;
   - a listing that shows the identifier beside each name,
     so a person can copy it into that destroy;
   - a destroy that refuses an ambiguous name with the identifiers it found,
     so the person has to choose;
   - whatever else the backend's shapes make possible.
4. **The README.**
   The sentences a person reads must say what the code does:
   the create and clone refusal,
   and the way out if you built one.
   Name each sentence you changed and the code line it now matches.

## What the work has to meet

- **Controls against the HTTP stand-in,
  red first.**
  The package has one for both cloud APIs,
  `package/mvm/cli/src/fixture.cloud-api-stand-in.ts`,
  which holds the project's machines in a `world.json` a case writes and answers the DELETE by removing the entry,
  writing one `METHOD path` line per request to a `calls` file.
  `package/mvm/cli/src/backend/ovh/instances.unit.test.ts` and `package/mvm/cli/src/backend/ovh/lifecycle.unit.test.ts` are the files that use it for this backend.
  Rule `GFP` of `AGENTS.md` holds:
  show each control red against the code as it stands,
  then green.
  Say for each control what it shows:
  a create under a running machine's name is refused and no create request is sent;
  a clone into a running machine's name is refused and no clone request is sent;
  a create under a `DELETED` machine's name goes ahead;
  a create under a free name goes ahead.
- **The refusal's sentence,
  whole**,
  in your report,
  and the status it named in the case that produced it.
- **Nothing is created before the check**:
  the `calls` file of the stand-in shows no create request for a refused name,
  which is the difference between a refusal and a machine that was made and then reported.
- **What a person sees afterwards**:
  a create under a held name prints one `mvm: ...` sentence,
  and a create under a free name prints what it prints today.

Run once after your last change,
from your worktree's root,
in a scope of its own as your rules require:

```sh
# run in the worktree root
mise run //package/mvm/cli:lint
mise run //package/mvm/cli:test:unit -- \
  src/backend/ovh/instances.unit.test.ts \
  src/backend/ovh/lifecycle.unit.test.ts \
  src/destroy-leaves-no-folder.unit.test.ts
```

The first runs the type check and the oxlint run after the build both read;
the second builds the package and then runs the files that cover this backend.
Do not run `mise run //package/mvm/cli:test:ovh`:
it provisions a billed instance,
and this round makes no provider call.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written;
read it before your first edit.
`package/mvm/cli/README.md` is the package's own account of the tool:
its "OVHcloud Public Cloud backend" section holds the listing's rules and what each command does with a machine in each status,
and that is where the sentences you change live.

## What your report must say

- whether the issue held on `main` and what showed it,
  with the file and line;
- the refusal's sentence,
  whole,
  the status it named,
  and the case that holds it,
  red and then green;
- what the stand-in's `calls` file showed,
  so no machine was made for a refused name;
- the candidates for the way out,
  each with how it works,
  what a person types,
  what it changes for good and what it gives up,
  the ranking with each adjacent pair's reason,
  and what you built or what you left to the owner and why;
- every README sentence you changed,
  with the code line it now matches;
- whether you measured the Hetzner backend's own hole,
  and what you found,
  without changing it;
- the tasks you ran and what they answered,
  and what you did not verify,
  and why.
