# The nine states of a rented round's destroy and create

Status:
unapproved and non-final.
Only the owner declares completion.
This page is one round's record of the states the merge owner of `eb87ec7d78` named and left,
and every choice it records is open to the owner's veto.

The round is
`fix/git-policy-cli-the-rented-machine-tools-destroy-and-create-say-and-do-what-a-round-relies-on-in-nine-named-states`,
in the worktree of that name,
made from `main` at `d66308219b`.
Its tip when the runs below were made was `9d27e94cc7`,
over a merge of `main` at `d600025b5f`.
Every log named below is in that run's scratch folder under `keep/`,
which `~/temp` deletes a day after its last change:
what lasts is this page,
the controls in the files it names and the commit messages.

## What the tool said and did, in the nine states

`bin/native-rented-machine.ts` is the round's one command per action.
A call reads the round's prefix from the machine's own name,
asks the backend which machines of that prefix stand,
and makes or ends machines from that answer.
The merge of `eb87ec7d78` made a destroy end every machine of the prefix,
and made a create refuse a second one.
The nine states below are what that merge named and left,
each read at `main` as it stood at `d66308219b`.

### 1. No control fed foreign rows to the tool's own cut of a listing

`bin/mvm-guest-listing.ts:87` drops every row whose first word does not begin the round's prefix,
and a real backend's `mvm list --prefix` filters a second time,
so the tool's own cut was held by no control:
the two unit test files fed listings of this round's machines only.
It stands,
and it is mended by one control.
The package's stand-in `mvm` answers a `list` with the rows a case hands it,
and ignores the `--prefix` word it was given,
so the cut alone decides what is taken.
The case
`ends exactly the machines of the round's prefix when the listing also holds rows of other rounds and other shapes`
feeds two of this round's machines,
beside a prefix that shares one letter,
the two letters and then a letter where the hyphen belongs,
the two letters later in a name,
the same letters in another case,
and a row of another shape.
It holds that exactly the two are ended,
and that no destroy names another row.
With `firstWord.startsWith(prefix)` replaced by `firstWord === ''`,
which was uncommitted and put back,
that case alone failed:
`expected [ 'zh-r1', 'za-r1', 'oh-r1', …(8) ] to deeply equal [ 'zh-r1', 'zh-r2' ]`.
A probe of whole calls against a stand-in `mvm` that ignores `--prefix` agrees:
foreign rows only end nothing,
own and foreign rows end only the own,
and two own machines are both ended.

### 2. The line a destroy printed when a machine still stood named the wrong machine

`lineOfMachinesStillStanding` gave the sentence the machine the call was given,
at `bin/native-rented-machine-machines-of-a-round.ts:260` of `d66308219b`,
and the sentence names that machine in the command that ends it.
A probe of two names whose second survives printed this command,
`end it with: mvm --backend ovh destroy ab-r1`,
and `ab-r1` was the name the call was given,
and the name that ended.
It stands,
and it is mended:
the sentence takes the names the listing read after the destroys holds,
at `bin/native-rented-machine-machines-of-a-round.ts:266`,
names the prefix and how many stand,
and gives each machine its own `mvm destroy` command.
Three controls hold it:
one whose second name's destroy step fails,
whose sentence reads `end it with: mvm --backend ovh destroy zh-r2`,
one where both steps fail and the sentence names both commands,
and the probe after the mend,
whose line reads `end it with: mvm --backend ovh destroy ab-r2`.

### 3. A listing that failed inside a destroy printed the create's wording

A destroy threw the sentence the create throws,
`could not read whether '<machine>' stands, so this call created nothing`,
at `bin/native-rented-machine-listing.ts:135` of `d66308219b`,
and a destroy creates nothing,
so a person read a state the call was never in.
It stands,
and it is mended:
`refusalOfADestroysListingThatCouldNotBeRead`,
at `bin/native-rented-machine-listing.ts:157`,
says that the machines of the round's prefix could not be read,
that nothing is known about which of them stand,
quotes the listing command and the lines it wrote,
and asks for the same call again.
Running the same call again is safe,
because a destroy of a name the listing no longer holds ends nothing.
Two controls hold it,
one for the first listing and one for the listing read after the destroys,
and both end nonzero,
and neither prints that nothing of the prefix is left.
The probe after the mend reads the destroy's sentence for the first listing.

### 4. A destroy stopped at the first name whose step failed

The loop over the listing's names awaited each recipe step with no catch,
at `bin/native-rented-machine-destroy-of-the-round.ts:86-94` of `d66308219b`,
so a throw ended the function,
and the names after it stood,
still billing by the second and named nowhere.
It stands:
a probe whose first destroy step failed ran one recipe step,
and ended on `GuestDriverError`,
leaving the second name untouched.
It is mended:
the step's failure is caught,
the machine is named with what its step said and with the command that ends it,
and the call goes on to the names after it.
The control whose first step fails records both recipe steps,
ends nonzero,
and names the machine that failed and its command.
The probe after the mend records both steps,
reads one failure line per machine,
ends nonzero,
and then names both machines as what the listing still holds.

A round after that merge changed one thing this section records,
on 2026-12-08:
the failure line gives no command of its own
(`bin/native-rented-machine-machines-of-a-round.ts`,
`lineOfAMachineThatFailedToEnd`),
because a step can fail on a machine the listing read after it no longer names,
and a command that ends that machine would then be advice to run a command for a machine that is gone.
The one line a round acts on is the call's last,
and it is the answer of the listing read after the steps:
the machines that still stand,
each with the command that ends it,
or nothing of the prefix,
with the failed step named as a machine that is gone and no reason to run the call again
(`bin/native-rented-machine-destroy-of-the-round.ts`,
`lineOfNothingLeftAfterAStepThatFailed`).

### 5. A destroy whose own name is not listed runs no `mvm destroy`

The call lists the prefix and ends the names that listing holds,
so a machine it was given and the listing does not name is never destroyed,
and every other machine of the prefix is.
It already stands:
a probe of a call named `ab-r1`,
against a listing of `ab-r2` and `ab-r3`,
ended both,
and named neither the call's own machine nor a destroy of it.
The case `ends every other machine of the prefix when the listing names none of the call's own name` holds it.

### 6. An uppercase prefix was accepted

`isALetter` took either case,
at `bin/native-rented-machine-machines-of-a-round.ts:46-57` of `d66308219b`,
so a call named `AB-r1` read the prefix `AB-`,
and asked a provider with a word no round of this repository names a machine with.
It stands:
a probe of `AB-r1` against a listing of `AB-r1` and `AB-r2` ended both under the prefix `AB-`.
It is mended:
`isALowerCaseLetter`,
at `bin/native-rented-machine-machines-of-a-round.ts:49`,
refuses any prefix but two lowercase Latin letters and a hyphen,
before anything reaches a provider.
The control `refuses an uppercase prefix, reaching no provider` holds it for a destroy and for a create,
and asserts that no listing and no recipe step was asked for.
The probe after the mend refuses `AB-r1` with `two lowercase Latin letters and a hyphen`,
and records no call at all.

### 7. The gate's own destroy ended one name

`bin/native-rented-gate.ts:174` called `runDestroy`,
at `bin/native-rented-gate-run.ts:246`,
which is one recipe step for the name the call was given.
It then printed `'<machine>' is destroyed and nothing of it is left`,
with no listing read.
It stands,
and it is mended rather than documented.
The gate's own create already asks the round's prefix question through `makeTheMachineWhenNoneIsListed`,
so a gate round whose prefix holds a second machine could end one and claim both gone.
`destroy <machine>` is now the everyday route's own destroy,
at `bin/native-rented-gate.ts:178`,
which ends every machine of the prefix and reads the listing again,
and the line that claimed a machine gone without a listing is gone.
`runDestroy` had no other caller and is removed.
The gate's destroy case now runs a listing of two machines of the prefix,
holds that both are ended through the recipe,
with the call's backend flag on each command line,
and holds that both listings were asked with the prefix the call gave.

### 8. Words that were no longer true

`README.md` said a call makes the machine when none of that name is listed,
at its lines 9173 and 9937 of `d66308219b`,
and `mise.toml` said the same at its lines 209 and 236,
and `native:rented:destroy` took "the machine" away.
It stands,
and it is mended:
the README's two bullets say what a create asks and what a destroy ends,
the three rented-machine task descriptions of `mise.toml` say the same,
which are `native:rented:check`,
`native:rented:destroy` and `native:rented:gate`,
and the guide's rented-machine section and its gate section say it in a round's own words.
The guide's destroy paragraph gains what the call does when a destroy step fails and when a listing fails,
and its gate section says the gate's destroy is the same one.

### 9. Two creates racing under two names of one prefix can both pass the listing

`makeTheMachineWhenNoneIsListed` reads the listing,
at `bin/native-rented-machine-create-of-the-round.ts:79` of `d66308219b`,
and then asks a provider for the machine,
at `bin/native-rented-machine-create-of-the-round.ts:115`,
and no lock,
marker or second read stands between the two commands.
So two calls under two names of one prefix can both read a listing that holds neither,
and both create.
It stands,
and nothing is built for it,
as the round was asked:
a claim over a provider that answers by listing would need a lock outside the listing,
which no backend of this package offers.
The guide now states,
where a round reads how to make its machine,
that a round makes one machine one call at a time,
and why the tool cannot refuse that race.

## The lines a round reads now

The two-letter word in these lines,
`zh-`,
and the machine names beside it are the samples of that day,
not names a later round may type:
a two-letter word can be a running round's prefix,
and a destroy ends every machine of the prefix it reads from the machine's own name.

A machine of the prefix still standing after the destroys:

```text
git-policy rented machine: the round's prefix 'zh-' still holds 2 machines after 0 ended, and each one bills by the second: end them with: mvm --backend ovh destroy zh-r1, mvm --backend ovh destroy zh-r2
```

A destroy step that failed:

```text
git-policy rented machine: ending 'zh-r1' failed and said: the guest recipe's destroy step exited 1; this call goes on to the names after it and ends nonzero, so end it with: mvm --backend ovh destroy zh-r1
```

A listing that failed inside a destroy,
the first or the second:

```text
could not read the machines of the round's prefix 'zh-', so nothing is known about which of them stand: mvm --backend ovh list --prefix zh- failed and said:
<the listing's own last lines>
Run the same call again when that listing answers: it ends every machine of the prefix the listing names and reads the listing again before it says nothing of the prefix is left standing.
```

A create that would stand beside another machine of the prefix:

```text
the round's prefix 'zh-' already holds 'zh-r2', and one round keeps one machine at a time, so this call made no machine: end it with: mvm --backend ovh destroy zh-r2, and run this call again
```

A prefix that is not two lowercase Latin letters and a hyphen:

```text
'AB-r1' does not begin with two lowercase Latin letters and a hyphen, which is the prefix a round names every machine it rents with, so this call cannot tell which machines are the round's and reached no provider: name the machine as 'zh-r1' does.
```

## What was run, and what it answered

- `mise run //package/git-policy/cli:test:unit` over the tool's and the gate's unit test files:
  18 suites PASS and 0 FAIL,
  exit 0,
  after each change and after the merge of `main` at `d600025b5f`.
  The tool's suite over the round's prefix holds eleven cases,
  of which five are new.
- `mise run //package/git-policy/cli:lint:types`:
  exit 0.
- The repository linter on every changed file:
  exit 0,
  and no finding on a line this round wrote.
  The guide holds 52 findings before and after the change and no error,
  the README 510 before and after and no error,
  and the TypeScript files and `mise.toml` no finding at all.
- `pandoc --from=gfm --to=html5` on each changed page,
  whose paragraphs were read in the rendering.
- Whole calls of the tool against a stand-in `mvm` that ignores `--prefix`,
  in nine scenarios,
  before and after the mend.
  No control reaches a provider,
  a machine or a network:
  the stand-in `mvm` answers every listing,
  and the stand-in `node` answers every recipe step.

## What is not verified

- No real machine was rented,
  so every line above rests on a stand-in `mvm` and a stand-in `node`,
  and on no provider's answer.
  The merge owner showed a real destroy of one name seven times.
  No real two-name destroy,
  failed listing or refused create has been run.
- The `mvm` of a real backend may print a row whose name holds a space.
  This round did not probe that shape,
  and the tool's cut reads each row's first word.
- The gate's own destroy change was held by a stand-in `mvm` only,
  and no real gate round has run its destroy since.
- Two creates racing under two names of one prefix are stated in the guide,
  and held by no control.
- A destroy whose failed step's machine the listing still names says that machine twice:
  once where its step failed,
  and once in the sentence about what still stands.
  That is deliberate,
  and no reader has reported on it.
