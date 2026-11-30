# One of two OVHcloud machines of a name cannot be reached: the ways out, and what each costs

## Status

Proposal,
unapproved and non-final,
written 2026-11-30T10:05:26-05:00
(`date --iso-8601=seconds`),
by the round that made an OVHcloud `mvm create` and `mvm clone` refuse a name,
which a listed machine already holds,
and which is issue 6662 in commits `9ccafc96ba` and `5da5a29d86`.
Nothing in this page is built.
The owner decides which surface,
if any,
is wanted,
and the round built the refusal alone,
which is what the triage of that issue asked for
(`doc/handover/briefs-written-by-rounds-2026-11-30/mvm-issues-4635-to-6729-triaged-and-briefed/triage.md`,
under the heading that triages issue 6662).
The owner answered the page's questions on 2026-11-30,
and a round built the answers in commit `c2a11e98a5`;
see the section at the end of this page,
which is what stands where the lines above say nothing is built.

Every claim below about a command is read from the code of this branch,
by its path and its function,
and every claim about OVHcloud's API comes from this backend's own calls,
because no OVHcloud request was made in this round.

## The state a person is in

OVHcloud does not make an instance name unique,
so a build older than this one made a second machine under a name,
which the project already listed,
and the project now holds two instances that mvm cannot tell apart,
both billing by the second.

`mvmInstancesNamed` refuses a name more than one machine holds,
in `package/mvm/cli/src/backend/ovh/instances.ts`,
and every command that finds a machine by name reads it:
`exec`,
`push`,
`pull`,
`shell` and `destroy`.
So neither machine can be run a command in,
copied to or from,
or destroyed by its name.
`list` still shows the two rows,
with the same name twice,
and with no identifier.
`destroy --all` reaches both,
through `ovhDestroyAll` in `package/mvm/cli/src/backend/ovh/destroy-and-list.ts`,
and every other mvm-owned machine of the project with them.

A person in front of those two machines wants one of two things,
and the ways below serve them differently.
The first is to end one of the two,
so that the name is a name again,
and the machine they meant to keep answers `exec`,
`push`,
`pull`,
`shell` and `destroy`.
The second is to end both,
so that the name is free and a create may take it.

## The ways out

Each way is designed until its disqualifying problem shows.
The surfaces are compared,
and not the urgency,
because this round made no provider call,
and so cannot say whether any machine of the project stands in that state.

### A. `destroy` takes a machine's identifier

How it works:
`destroy` gains an `--id <identifier>` option beside `--all` and `<name>`
(`destroyCmd` in `package/mvm/cli/src/index-parsers-cmds.ts`).
The backend's `destroy` then takes either of the two,
and the OVHcloud one resolves an identifier by reading the project's listing once
and finding the entry whose `id` is that,
never by name,
so a name two machines hold is no obstacle.
`deleteInstance` sends the delete,
and `waitUntilDeleted` returns only once the listing has let the machine go,
which is the wait whose `DeletedInstance` is already a pair of `id` and `name`.
The host's folder goes only when it belongs to no machine still listed,
which means no other listed machine carries that name,
because the folder belongs to the name and not to the machine.
The option must also read the listing before it deletes anything,
since an identifier of a machine another project owns has to be refused rather
than deleted.

What a person types,
which needs the identifier from the listing first,
so that this way comes with B or with C as its companion:

```sh
mvm --backend ovh list
mvm --backend ovh destroy --id <identifier>
```

What it changes for good:
an option on a command every backend shares,
so the libvirt backend,
whose machines have no provider identifier,
must refuse the option and say why,
and the destroy path gains a second way to name its target.

What it gives up:
one more option to keep true on three backends,
a person copying a long string instead of typing a name,
and an identifier that the branch scan's `machine-identifier` class reports,
so a round that keeps the terminal output as evidence must not commit it.

Its disqualifying problem:
a new option is a surface the project has not decided,
and the triage of issue 6662 recorded that a round may design it,
and not build it.

### B. The listing shows each machine's identifier

How it works:
`VmInfo` in `package/mvm/cli/src/list.ts` gains an optional `identifier`,
`ovhList` fills it from the instance's `id`,
and the `list` printing in `package/mvm/cli/src/cli.ts` adds a column for it.

What a person types:

```sh
mvm --backend ovh list
```

and then reads two rows whose names match and whose identifiers differ,
which is the first moment the state shows itself as two machines,
and not as one name twice.

What it changes for good:
the listing's shape on every backend,
and in anything that reads it,
which is the round-scoped filter in `machines-of-round.ts`,
and the scan that reads listings kept as evidence,
`branch-scan-kept-listings.ts`.

What it gives up:
nothing reaches the machine,
the identifier is only usable in OVHcloud's own console,
which this project documents nowhere and cannot promise,
and every kept listing becomes a branch-scan finding.

Its disqualifying problem on its own:
it leaves the person holding an identifier that no command of this build takes.

### C. `destroy` refuses an ambiguous name with the identifiers it found

How it works:
the refusal `mvmInstancesNamed` throws gains each machine's identifier,
with the status the listing gave it,
so every command that finds by name says which two machines are there,
in the shape this page proposes and no build writes yet:

```text
ambiguous: 2 mvm-managed OVHcloud instances named dev (<identifier> as ACTIVE, <identifier> as SHUTOFF)
```

What a person types:

```sh
mvm --backend ovh destroy dev
```

and then reads the two identifiers and uses them wherever something takes one,
which is OVHcloud's own console,
or A once A exists.

What it changes for good:
the sentence that every lookup by name writes,
which is the sentence `exec`,
`push`,
`pull`,
`shell` and `destroy` all throw,
and which no test holds whole today.

What it gives up:
nothing is ended,
because it is a diagnosis,
and its identifiers are the class the branch scan refuses in a kept file.

Its disqualifying problem on its own:
a person who reads it still has no command that ends either machine.

### D. `destroy` of a name ends every machine of that name

How it works:
`ovhDestroy` reaches its target through `mvmInstancesNamed`,
which throws when the name is held twice,
and this way would instead take every machine the listing holds under that name,
delete them all,
wait for all of them,
which `waitUntilDeleted` already does for a list,
and remove the host's folder for the name.

What a person types,
exactly as before:

```sh
mvm --backend ovh destroy dev
```

and both machines end,
with the folder.

What it changes for good:
what one word means when a name is two machines,
because the command stops meaning "the machine this name finds",
and comes to mean "every machine this name finds",
with no surface added and no option taught.

What it gives up:
a machine a person meant to keep is deleted on a word that named a name,
and any work on it that was never copied off is gone,
and the state this way leaves has no machine under that name at all,
so the person who wanted to keep one keeps nothing.

Its disqualifying problem:
it is a destructive behaviour change that the project has not decided,
and a person cannot tell that this word now ends two machines,
where yesterday it ended one or refused.
Rule `ASK` of `AGENTS.md` puts a destructive authorisation with the owner.

### E. `destroy` takes one positional word, name or identifier

How it works:
the existing word stays one word,
and it is read as an identifier when it has the shape of one,
so that `destroy <identifier>` reaches the machine,
and `destroy dev` keeps its meaning.

What a person types:

```sh
mvm --backend ovh destroy <identifier>
```

with no new option to learn.

What it changes for good:
one argument comes to mean two kinds of thing,
and the shape of the text decides which kind.

What it gives up:
nothing stops a person naming a machine with the shape of an identifier,
since `validateOvhName` allows letters,
digits and hyphens,
so a thirty-two-digit hexadecimal name with hyphens passes it,
and the command would then reach a machine the person did not name,
or refuse a word that is only a name.
The ambiguity moves out of the provider's listing and into mvm's own argument.

Its disqualifying problem:
a name and an identifier share one namespace,
and the disambiguation is guesswork,
over text this tool itself lets a person type.

### F. `rename` moves one machine off the name

How it works:
OVHcloud's instance update call would take a new name for one machine,
and the two machines would then be two names.
This backend makes no update call today,
since it has `getInstance`,
`listInstances`,
`deleteInstance` and the create,
and no code that reads what an instance update accepts,
so that endpoint's body and its answer are unread here.

What a person types:

```sh
mvm --backend ovh rename dev dev-a
```

which still does not say which of the two machines is renamed.

What it changes for good:
a new command,
and a provider call this package has never made.

What it gives up:
it needs the same identifier surface as A to pick the machine,
and it rests on an endpoint that no round of this project has read or measured.

Its disqualifying problem:
it is A plus a provider call nobody here has verified,
so it cannot be built before A,
and A already ends the one machine a person picked.

### G. A prefix filter on the sweep

How it works:
`destroy --all` gains a filter that narrows the sweep,
to names beginning a prefix,
which `machines-of-round.ts` already does for `list --prefix`.

What a person types:

```sh
mvm --backend ovh destroy --all --prefix dev
```

What it changes for good:
the sweep's blast radius,
which is the complaint issue 6662 records about `destroy --all`.

What it gives up:
it cannot separate two machines whose names are equal,
so it ends nothing more precisely than D,
and it adds a second surface to a command that already has one.

Its disqualifying problem:
a prefix of a name two machines hold selects both,
so it never reaches one of two machines.

## The ranking

Ranked by what each way gives a person who stands in front of two machines,
with one name between them,
which is A,
then D,
then C,
then B,
then E,
then F,
then G.

A over D:
A ends the one machine the person picked,
and leaves the other reachable by its name,
which is the outcome that makes `exec`,
`push`,
`pull`,
`shell` and `destroy` work on that name again,
while D ends both,
so a machine a person meant to keep is gone,
and the name they wanted to keep is free instead of theirs.

D over C:
D ends the state in a command a person already knows,
with nothing new to learn,
while C only says what the two machines are,
and leaves the person with identifiers that no command of this build takes.

C over B:
C puts the identifiers in the sentence a person meets,
at the moment the ambiguity stops them,
which is the refusal every command by name already throws,
while B makes them read a listing first,
and only a person who already suspects that the name is held twice reads it.

B over E:
B adds a column that says what a machine is,
and a column cannot be mistaken for a name,
while E puts a name and an identifier in one word,
and this tool's own name rules let a name look like an identifier,
so a typed word can mean a machine the person did not mean.

E over F:
E is one reading rule on a command that already exists,
while F needs the same identifier surface first,
and a provider call this package has never read,
so it costs E and more.

F over G:
F would keep both machines and give each its own name,
which is the only way here that loses nothing,
whatever it costs to build,
while G cannot separate two equal names at all,
so it does not serve this state.

## What the owner has to decide

The first question is which surface,
if any:
A with B,
or D alone,
or C with A,
or none of them,
which leaves `destroy --all` as the only reach.
A and C are proposed together,
because either one alone leaves a person holding an identifier,
or a sentence they cannot act on.

The second question is whether `list` may print a provider's object identifier,
at all,
given that the branch scan reports one in a file a round commits,
so that evidence quoting a listing would have to drop that column.

The third question is whether `destroy <name>` may ever end more than one machine,
which is D,
and if it may,
what the command says before it does,
because a machine a person meant to keep can hold work,
and that work is copied nowhere else.

Nothing in this page authorises any of it.

## What was decided, and what was built

Recorded 2026-11-30T16:06:51-05:00
(`date --iso-8601=seconds`),
by the round that built it,
in commit `c2a11e98a5` and the commit that carries this section.
Unapproved and non-final:
the owner declares this work complete.

The owner answered the three questions on 2026-11-30.
The answers are recorded whole in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
in the section on rented machines that share a name.
They were:
one word for the machine,
with the reading said in a `--by id|name` flag rather than folded into the word's shape;
"The refusal names them,
list always shows them",
narrowed the same day to an identifier on a row whose name another row holds;
and "Yes,
always" to whether `destroy <name>` may end more than one machine.

What that comes to,
as the page's ways go:

- A survives as the reach and not as the option:
  a destroy ends one machine by its identifier,
  but that identifier is the command's one word under `--by id`,
  so it stands where the page's `--id <identifier>` stood;
- E survives as the reading a word with no `--by` takes,
  without its guessing:
  a word that fits one reading is read that way,
  and a word that is both is refused with the two commands printed;
- B survives narrowed,
  and what it adds is not the first view of two rows:
  the listing already printed two rows of one name before this build,
  so what a person lacked was an identifier a command takes;
  `mvm list` prints that identifier at the end of a row whose name another row holds,
  and on no other row,
  so a listing of one machine a row keeps the shape it always had;
- C survives as written:
  the `ambiguous` sentence names each machine's identifier and the status the listing gave it,
  and it now also names the two commands that end one or all of them;
- D survives as `--by name`,
  and as the meaning of a name with no `--by`:
  a name ends every machine the project's listing holds under it;
- F and G are not built:
  no rename asks OVHcloud for an update call this repository has never read,
  and no prefix filter narrows a sweep,
  because a shared name has one prefix for both machines;
- the page's `--id` option is not built,
  and with it goes the page's "one more option to keep true on three backends":
  the reading is one word and a flag that says how to read it.

What was built,
file by file:

- `package/mvm/cli/src/backend/ovh/destroy-target.ts` reads the one word against one read of the project's listing,
  and owns the two refusals;
- `package/mvm/cli/src/backend/ovh/destroy-and-list.ts` deletes what it resolved,
  waits for the listing to let every machine go,
  and removes this host's folder for the name only when that listing holds no machine of the name;
- `package/mvm/cli/src/backend/ovh/delete-wait.ts` answers the listing that let the machines go,
  so the folder check costs no second read;
- `package/mvm/cli/src/index-parsers-destroy.ts` holds the destroy grammar with its `--by` reading;
- `package/mvm/cli/src/destroy-command.ts` holds what the command does with them;
- `package/mvm/cli/src/backend/ovh/instances.ts` carries the identifiers and statuses in the `ambiguous` sentence,
  and the two commands in the create's refusal of a held name;
- `package/mvm/cli/src/backend/ovh/destroy-and-list.ts` fills each listed row's identifier in `ovhList`;
- `package/mvm/cli/src/cli.ts` prints it on a row whose name another row of the listing holds;
- `package/mvm/cli/src/backend/hetzner/destroy-and-list.ts` refuses `--by id` in its own words;
- `package/mvm/cli/src/destroy.ts` refuses it for the libvirt backend in its own;
- `package/mcp/mvm/src/tools-lifecycle-mutate.ts` keeps `destroy_vm`'s `name` or `all` union,
  and passes the name as the one word,
  so an OVHcloud caller follows the same rule.

The tests that hold it:
`package/mvm/cli/src/backend/ovh/destroy-target.unit.test.ts` for every reading of the word,
`package/mvm/cli/src/destroy-reads-a-name-or-an-identifier.unit.test.ts` for the built command against the cloud stand-in,
and `package/mvm/cli/src/list-shows-a-shared-names-identifier.unit.test.ts` for the printed rows.

Two facts from the page's second read bear on the build.
The create still makes a pair,
because the create's name check and the create itself are two calls with nothing claiming the name between them,
so the state this page is about can still arise by that road,
which is also why the live arm of this build could not make one on purpose.
And the boundary an identifier is looked up in is the project the credentials name,
narrowed by mvm's `mvm-` prefix:
an identifier of another instance of the same project is refused,
never deleted.

What this section does not claim:
no pair was made on purpose,
because the create refuses a name a listed machine holds,
so a name two machines hold is held in the package's stand-in and nowhere else in this round's evidence.
