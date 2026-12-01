# What a guest driver does with a listing that failed

Unapproved and non-final:
the owner declares completion.
The round for issue 6848,
written while the work ran.
Every section names what it rests on.

Repo state this work rests on:
`main` at `65f68006a3`,
merged into the branch as a fast-forward at `2026-12-01T13:49:56-05:00`,
before the first edit,
and again `PENDING` before the last checks.

## 1. What each driver did with a failed listing on `main`, from the source

Rest on:
`package/git-policy/cli/bin/mvm-guest-step-command.ts`,
`package/git-policy/cli/bin/mvm-guest-listing.ts`,
`package/git-policy/cli/bin/native-gate-run.ts`,
and the three drivers as `main` held them.

- `bin/mvm-guest-step-command.ts`'s `captureHostCommand` answers `answerOfHostCommand(...).stdout` and nothing else.
  So a listing whose command failed and one that printed nothing both answer empty text.
  Its own doc says so:
  "empty when it could not run".
- `bin/mvm-guest-listing.ts`'s `holdsGuestName` walks the text's lines.
  It answers whether one of them begins with the name.
  Empty text names no line,
  so it answers `false`.
- `e2e/doctor-zfs-route-guest.ts`'s `create` asked the listing with `captureHostCommand`.
  It handed the text to `holdsGuestName`,
  and threw a plain `Error` only when a line named the guest.
  Every other answer ran the ZFS recipe's `create` step.
- `e2e/shutdown-unmount-guest.ts`'s `create` asked it the same way.
  It threw a `GuestDriverError` in that same case.
- `e2e/sanoid-coverage-guest.ts`'s `create` asked it with `runGateCommand`'s `stdout`.
  That is the same text without the status.
  It threw a `GuestDriverError` in that same case.

So on `main` all three read a listing the provider refused as "no guest of that name".
Each then asked the recipe for a guest that may already have stood.
The error class each throws for a name the listing holds is part of its shipped behaviour:
a plain `Error` in the doctor driver,
and a `GuestDriverError` in the other two.
This round keeps each of them.

## 2. The controls, red on `main` and then green

Rest on:
`package/git-policy/cli/e2e/guest-drivers-ask-whether-their-guest-is-listed.unit.test.ts`,
run with `mise run //package/git-policy/cli:test:unit -- <file>`,
and on the package's stand-in `mvm` in `bin/stand-in-mvm-for-tests.ts`.
That fixture also writes the stand-in `node` that answers the recipe's step.

Each driver has three cases:

- a listing the provider refused:
  status 1,
  with the provider's line on standard error;
- a listing that names this call's guest;
- a listing that was read and names another guest.

Red first,
committed as `fb92961949` with the drivers as `main` wrote them.
The run holds three `[FAIL]` lines.
There is one per driver,
and every one of them is the same assertion:

```text
[error] [doctor-zfs-route-guest.ts] [refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing] [FAIL] (655ms) AssertionError: expected +0 to equal 1  @guest-drivers-ask-whether-their-guest-is-listed.unit.test.ts:254 expect(run.status,).toBe(1,)
[error] [sanoid-coverage-guest.ts] [refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing] [FAIL] (662ms) AssertionError: expected +0 to equal 1
[error] [shutdown-unmount-guest.ts] [refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing] [FAIL] (742ms) AssertionError: expected +0 to equal 1
[error] [FAIL] (746ms) AggregateError: 3 children failed in suite "(root)"
```

Kept whole in `keep/red-run-1-the-three-drivers-against-their-main-code.log`,
in this run's scratch folder,
which expires.
Each driver ended at status zero.
Each had asked the recipe's `create`.
That is the defect:
a failed listing was read as no guest of that name.
The six cases of the two unchanged answers passed in that same run.

Green after the change,
kept whole in `keep/green-run-1-the-three-drivers-with-the-change.log`:

```text
[info] [doctor-zfs-route-guest.ts] [PASS] refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing, refuses a name the listing already holds, and creates nothing, asks the recipe for the guest when the listing was read and names another guest (738ms)
[info] [shutdown-unmount-guest.ts] [PASS] refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing, refuses a name the listing already holds, and creates nothing, asks the recipe for the guest when the listing was read and names another guest (736ms)
[info] [sanoid-coverage-guest.ts] [PASS] refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing, refuses a name the listing already holds, and creates nothing, asks the recipe for the guest when the listing was read and names another guest (738ms)
```

The file holds nine cases:
three drivers,
each with its three answers.
The red run's three failing cases and six passing ones are read from those lines.
The green run passes all nine.

### How a case reached each driver's `create` without a machine

`create` is the first step of all three drivers.
It reaches two commands:
the backend's listing,
and,
when the listing was read and names none of that name,
the ZFS recipe's own `create`.
A case starts the driver's own file as a child,
as a person starts it.
The child's words are `create`,
`--name` and `--log-dir`,
and the stand-in `mvm`'s folder comes first on that child's `PATH`.

- The stand-in `mvm` answers the listing from the fixture's answers file.
  So no provider is reached,
  no network is reached,
  and no machine is reached.
- The recipe's `create` is started as `node <the recipe's file> create ...`.
  The same fixture writes a stand-in `node` that records the words it was given and ends zero.
  So a case reads whether a driver asked for a guest,
  and no recipe of this package runs.

This is the way the round on issue 6829 drove `bin/`:
the same fixture,
and the same folder of stand-in programs first on `PATH`.

## 3. What each driver asks through now, and its error as printed

Rest on:
the three drivers as this branch holds them,
`bin/native-rented-machine-listing.ts`,
`bin/native-rented-machine.ts`,
and `keep/the-three-errors-as-printed.txt`.
That file is a run of each driver against the same stand-in.

All three drivers now call `machineListing({ chosen, backend })`.
They read its three answers,
which is the one question `bin/` asks:

- `listed`:
  the driver throws the sentence it threw before,
  `a guest named <name> is already listed; name another with --name`,
  in its own error class;
- `not-listed`:
  the driver runs the recipe's `create`,
  as it did before;
- `unreadable`:
  the driver throws the refusal in its own error class,
  and creates nothing.

The refusal is one sentence for all four callers.
It is `refusalOfAListingThatCouldNotBeRead` in `bin/native-rented-machine-listing.ts`.
`makeTheMachineWhenNoneIsListed` in `bin/native-rented-machine.ts` builds its own refusal with the same function.
So the words `bin/` prints did not change,
and `bin/native-rented-machine.unit.test.ts` passes with that sentence still held.

Here is each error as printed,
with a guest named `zh-r1`,
and the provider's answer the record of issue 6829 captured:

```text
$ node e2e/doctor-zfs-route-guest.ts create --name zh-r1 --log-dir <logs>
Error: could not read whether 'zh-r1' stands, so this call created nothing: mvm --backend ovh list failed and said:
mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
Run the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name.
```

```text
$ node e2e/shutdown-unmount-guest.ts create --name zh-r1 --log-dir <logs>
GuestDriverError: could not read whether 'zh-r1' stands, so this call created nothing: mvm --backend ovh list failed and said:
mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
Run the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name.
```

```text
$ node e2e/sanoid-coverage-guest.ts create --name zh-r1 --log-dir <logs>
GuestDriverError: could not read whether 'zh-r1' stands, so this call created nothing: mvm --backend ovh list failed and said:
mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
Run the same call again when that listing answers: it makes the machine only when the listing was read and names none of that name.
```

Each ended with status 1,
and asked the recipe for nothing.
The same run read no recipe call for any of the three.

## 4. The controls for the listed and the not-listed cases

Rest on:
the same file and the same runs as section 2.

Both answers do what they did,
and each is held:

- the listed case ended at status 1,
  with the sentence a person read before the change,
  which is `a guest named zh-r1 is already listed; name another with --name`,
  and with no recipe call;
- the not-listed case ended at status zero,
  with nothing on either stream,
  and with one recipe call whose words hold `create` and `zh-r1`.

Both passed in the red run and in the green run.
That is what an unchanged answer looks like.

## 5. The search for any other caller that hands a command's standard output to the name check

Rest on:
`keep/search-for-a-caller-that-reads-a-listings-stdout.txt`,
which is three searches of this package.
They ran from the worktree's top,
with the change in place.

Pattern 1 is the name check itself:

```sh
rg -n "holdsGuestName" package/git-policy/cli --glob '!*.unit.test.ts'
```

It finds one call,
inside `machineListing` at `bin/native-rented-machine-listing.ts:183`.
It finds nothing else:
no driver and no other module asks the name check any more.

Pattern 2 is the answer-only shape that reads a command that failed as one that printed nothing:

```sh
rg -n "captureHostCommand\(" package/git-policy/cli --glob '!*.unit.test.ts'
```

Three callers are left,
and each was read whole:

- `bin/native-rented-machine.ts:337` reads the machine's own memory samples;
- `bin/native-rented-gate-run.ts:235` reads one file inside the machine;
- `bin/native-rented-machine-log-follow.ts:196` reads the pages of a log the machine writes.

None of them asks whether a machine is listed,
so none of them can read a failed listing as no machine.

Pattern 3 is the callers of the one question,
so that no caller was missed:

```sh
rg -n "machineListing\(" package/git-policy/cli --glob '!*.unit.test.ts'
```

It finds four callers:
`makeTheMachineWhenNoneIsListed`,
and the three drivers this round mended.

## 6. The record's corrected lines

Rest on:
`package/git-policy/cli/doc/rented-machine-step-refusals-and-a-listing-that-failed.md` as this branch holds it.

That page is the record of the round on issue 6829,
and it keeps its history.
Two of its lines said the three drivers were left as they were.
Both now say what is true after this change.

Its section is `Every caller that asks whether a machine is listed, and what it does with "not listed"`.
Its bullet ended with "**They keep the defect**",
and with the sentence that mending them was open work.
That bullet now says the drivers asked their own way until issue 6848,
and that they kept the defect.
It says each asks `machineListing` since,
and it names the control that holds their three answers.

Its section "The listing's three answers and what each caller does"
ended by calling the three drivers "the same question asked another way",
left open.
It now says they ask the same question,
and that a listing that could not be read makes all four callers create nothing.

Two lines of its section 1 describe `captureHostCommand`'s `e2e` callers as they were.
They are kept as history:
they describe `main` at that round,
which is what a record of a round says.

PENDING.
The rest of the report is written as the work lands.
