# The forced act's arm, its stop's words, and the switches its report phase reads

Unapproved and non-final.
Written by one round on 2026-12-07,
and the owner declares completion.
It ships on the branch named in this round's pull request,
`fix/git-policy-cli-the-forced-acts-guest-arm-and-the-acts-stop-agree-on-the-stops-words`.

This page records two disagreements between the forced act's guest arm and the code it runs:
what each rested on,
and what settled each.
It stands beside `doc/the-forced-acts-guest-arms-start-a-pushed-binary-2026-12-07.md`,
which holds the outside-build route and the same arm's red seen from that route's side,
and the section "The forced act's guest arms" in `e2e/README.md` points a reader here.

## The arm judged the stop by words the stop does not write

The arm's test asserted this comparison of the report its stop phase prints:

```text
report.contains("stopped=the service unit") && report.contains("systemctl --user start")
```

Those words came in with the sentence and the assertion together,
in `c345754d4b` (2026-12-02T12:45:48-05:00),
and the sentence that commit added writes them another way:

```text
two forces were given, so this removal of the slot <slot> stopped the service unit <unit> of this
account's own user manager, which kept the clone at <points> in mount namespace <namespace>, and that
copy went with the unit's namespace; start the unit again with `systemctl --user start -- <unit>`.
```

So the comparison could never hold on any guest,
and the arm stopped at its eleventh phase,
at `the_forced_act_guest_arms_tests.rs:783` on that day's numbering.
No file of the crate wrote the assertion's words:
`rg --fixed-strings 'stopped=' package/git-policy/cli` found them in the assertion alone.

Three records spell the sentence's own words,
and none spelled the assertion's:

- `src/native/worktree_clone_forced_removal/the_sentences_of_the_stops.rs`,
  whose `the_sentence_of_a_stopped_unit` builds the sentence;
- `src/native/worktree_clone_forced_removal/the_stops_the_act_makes_tests.rs`,
  the host control of that sentence,
  which asserts `stopped the service unit`;
- `SPEC.md`'s passage on a locked holder that is a service unit of the account's own manager,
  the same sentence in `README.md`,
  and `doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`,
  which says "the report names the unit it stopped so the person can start it again".

The sentence stands as it was.
Its words stand once now,
in `THE_WORDS_OF_A_STOPPED_UNIT` in `the_sentences_of_the_stops.rs`:
the sentence builds itself from that name and the arm reads the same name,
so a change to the sentence reaches the arm rather than leaving it judging words the stop no longer writes.
The host control keeps its own literal,
which is the one place the value itself is judged.

## The binary the arm started was built without the switch its phase reads

With the words mended,
the arm stopped one assertion later,
at `report.contains("journal-unit-field=found")`,
and its phase line answered these three fields:

```text
journal-read=yes journal-entry=none journal-unit-field=none
```

The stop filed its entry and the phase read the guest's journal as it should;
nothing had been sent.
The arm's own script names the journal's socket in `CLI_GIT_TEST_ONLY_JOURNAL_SOCKET`
(`e2e/forced-act-guest-arm-scripts.ts`),
and a build made without the `test-only-switches` feature reads no such variable
(`src/native/foundation/test_only_switches.rs`),
so in a test build `service/client_journal.rs`'s `target` answered no target,
and the entry was dropped.
The binary these arms start is built by `e2e/forced-act-guest-libtest-binary.ts`,
whose `cargo zigbuild` line named no feature,
where the crate's own test tasks pass it
(`native:test:host` and `native:test:binary:host` in `mise.toml`).

That line passes `--features test-only-switches` now:
a guest arm runs the crate's tests,
so it is built the way the crate's tests are built.
What the switch lets the arm do is what its script says it is for:
name the guest's own journal socket,
on a machine the round rented and never a person's.

## Measured, in guests of the round's own

Both runs started the library test binary the container built on this workstation,
pushed it into the guest,
and ran the arm on a machine rented on OVHcloud on 2026-12-07.
They differ in the tree they built and in nothing else about the route.

Before the mends,
on the branch's base `2c11f66032`,
which is `main`'s own code,
the arm stopped at the words:

```text
panicked at src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_tests.rs:782:5:
the act's own stop named the unit it stopped and the line that starts it again: FORCEDACT
phase=locked-unit-report-names-the-stop ... report=two forces were given, so this removal of the
slot /home/forced-act-fixture/checkout/one stopped the service unit forced-act-report.service ...
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 12595 filtered out; finished in 41.52s
```

and its phase line held `journal-read=yes journal-entry=none journal-unit-field=none`.

After both mends,
on the tree of `5fa1b9136b`,
the arm ran every phase and ended with these two lines:

```text
FORCEDACT phase=arm-finished phases=13 result=every-phase-held
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 12594 filtered out; finished in 79.43s
```

with phase 9a answering `journal-read=yes journal-entry=found journal-unit-field=found`.

The phases after the eleventh ran for the first time in that run:
the stop's fallback,
a task of another account,
and a transient unit of the guest's system manager each printed its line,
and each ended with the pool's destroy answered `gone` and the caller's other job alive.

The same mended tree's `release` step ran too,
from the same pushed binary,
and answered this line
`test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 12594 filtered out; finished in 0.58s`
over its six `release-*` phases,
so the added feature line changes nothing the release arm reads.

## What this leaves

- The arm states `phases=13`,
  and `e2e/forced-act-driver-marker-lines.unit.test.ts` holds that count to the phase names the sources write,
  so a phase added above moves it.
- The guest of this round boots `6.8.0-136-generic`,
  whose kernel answers `ENOSYS` to `listns`,
  so the taskless namespace's phase printed
  `phase=taskless-namespace-unlistable ... refusal=holder-unendable` rather than the listing branch.
  That is the recipe's own image and no change of this round's.
- Nothing here was measured on `main` after the mends:
  the two runs above are the round's own branch,
  and the red is the tree `main` holds at `2c11f66032`.
