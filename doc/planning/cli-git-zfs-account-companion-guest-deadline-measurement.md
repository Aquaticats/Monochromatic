# The account companion's answer time in a guest that builds beside it

Measured 2026-12-03 in a guest this round rented,
for the deadline `COMPANION_DEADLINE` ships,
and for issue 6661's first ask:
the companion's answer times in a guest while the crate builds beside it,
stated as a ratio to the same probe on an idle guest,
with its range.

Unapproved and non-final:
the owner declares completion (`AGENTS.md`,
rule `SGO`).
What this page states was measured and checked by the round of 2026-12-03,
and what it does not cover is its own second-to-last section.

## What was asked, and what the earlier measurement left open

Issue 6661 reports the tenth of eleven step 22 runs in one guest,
after a 67 minute build with the host's load average above 80,
and it failed because the account companion answered past its 100 ms deadline,
so the add took the ordinary Git route instead of the clone route.
The eleventh run,
unchanged,
passed.

`COMPANION_DEADLINE` is 100 ms and `COMPANION_DEADLINE_MARGIN` is 97 ms,
and the constant's own doc cited five interleaved rounds,
measured on this workstation on 2026-11-24
(`doc/planning/cli-git-zfs-account-companion-cost.md`).
That page's section "What this measurement does not cover" said its guest arm reported
that arm's own evidence,
"not a second timing",
so the margin rested on one machine's samples
(`AGENTS.md`,
rule `LQM`).

This round took the second timing:
the same probe,
in a guest,
once while this crate's own build of the arm's target compiled beside it there,
and once with that build idle,
interleaved round by round,
and reported as a ratio
(`AGENTS.md`,
rules `TVC` and `QNB`).

## The arm

The measurement is an ignored test,
`package/git-policy/cli/src/native/account_companion/companion_guest_cost_measurement_tests.rs`,
registered beside the host measurement in `companion_parent.rs`.

One sample is one whole companion run,
`run_under` with `Switch::None` and the shipped deadline,
which is the call the add makes before its first write
(`companion_parent.rs`,
`before_the_add`).
It is timed with `std::time::Instant` around that call alone,
one sample every 500 ms,
forty samples an arm a round,
and five rounds.

The build beside the probe is this crate's own build of the arm's target:

- `cargo build --locked --offline --tests --features test-only-switches`,
  in the pushed tree,
  at the guest's own default job count,
  which is the count the rented machine's driver already builds with;
- started after this crate's root source,
  `src/native/lib.rs`,
  was given a new modification time,
  because the guest's build folder outlives its calls,
  and a build with nothing changed would load nothing.

No loop of the arm adds load of its own,
so the only load beside the probe is the compiler's
(`AGENTS.md`,
rule `NLG`).

## The guest

The round rented one machine of the backend and size the project's decision fixed
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Demanding work goes to rented machines,
the firewall is opened beforehand,
and paused rounds resume by search"),
and every call below ran in it.
The machine's name is the round's own and is destroyed,
and no address,
identifier or label of it stands in this file.

What the arm itself read from that guest:

- eight vCPUs,
  which is `std::thread::available_parallelism` in the guest;
- 15,613 MiB of memory,
  which is `MemTotal` in the guest's own `/proc/meminfo`;
- a one-minute load average of 0.28 to 1.29 read before a build,
  and 0.92 to 1.61 read while one ran beside the probe,
  from the guest's `/proc/loadavg`;
- the recipe's own image,
  which `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md` gives,
  section "What cannot run there",
  as Ubuntu 24.04 with kernel `6.8.0-136-generic`,
  read from that page and not measured by this round.

A build of this crate is one library unit and then the test targets that link it,
so eight jobs spend most of the build inside one `rustc`.
The load it made in this guest was between one and two,
never eight.

## The spread on unchanged input, before any ratio

(`AGENTS.md`,
rule `QNB`.)

Three runs of the arm's spread test,
each forty samples with nothing else of the round running:

```text
COMPANION GUEST COST machine=vCPUs=8 mem_total_mib=15613 loadavg_1m=1.32
COMPANION GUEST COST spread n=40 median_ms=5.026 range=3.280..6.321 loadavg_1m=1.03
```

```text
COMPANION GUEST COST machine=vCPUs=8 mem_total_mib=15613 loadavg_1m=0.89
COMPANION GUEST COST spread n=40 median_ms=5.099 range=2.902..5.978 loadavg_1m=0.64
```

```text
COMPANION GUEST COST machine=vCPUs=8 mem_total_mib=15613 loadavg_1m=1.32
COMPANION GUEST COST spread n=40 median_ms=5.144 range=3.270..6.373 loadavg_1m=0.94
```

So the probe's own run-to-run spread in this guest is 2.902 to 6.373 ms,
around a middle of about 5.1 ms:
a band of 3.471 ms,
which is 2.2 times from its shortest sample to its longest,
and each run's own band is 3.041,
3.076 and 3.103 ms.
That spread is the bar every ratio below is read against,
and forty samples an arm is the resolution it was measured at.

The middle is context and no finding,
because a timing is reported as a ratio to a control arm run in the same round,
never as an absolute time
(`AGENTS.md`,
rule `TVC`).

## The two arms, round by round

Two runs of the two-arm measurement in the same guest,
each with five rounds of forty samples an arm.
The lines are copied from the two logs the round kept.

First run:

```text
COMPANION GUEST COST round=1 beside_ms=5.209 range=3.594..6.499 idle_ms=5.098 range=4.534..6.304 ratio=1.0218 beside_samples=40 idle_samples=40 build_s=64.0 load_before=0.28 load_after=0.92
COMPANION GUEST COST round=2 beside_ms=5.195 range=4.496..11.191 idle_ms=5.282 range=4.414..6.662 ratio=0.9836 beside_samples=40 idle_samples=40 build_s=33.0 load_before=1.29 load_after=1.57
COMPANION GUEST COST round=3 beside_ms=5.121 range=4.627..12.192 idle_ms=5.151 range=4.576..6.514 ratio=0.9942 beside_samples=40 idle_samples=40 build_s=32.4 load_before=1.15 load_after=1.44
COMPANION GUEST COST round=4 beside_ms=5.460 range=4.620..8.735 idle_ms=5.023 range=4.577..6.668 ratio=1.0870 beside_samples=40 idle_samples=40 build_s=32.9 load_before=0.98 load_after=1.19
COMPANION GUEST COST round=5 beside_ms=4.928 range=4.435..6.201 idle_ms=4.953 range=4.551..6.433 ratio=0.9949 beside_samples=40 idle_samples=40 build_s=32.1 load_before=1.22 load_after=1.29
COMPANION GUEST COST ratio-range=0.9836..1.0870 over=5 rounds
```

Second run:

```text
COMPANION GUEST COST round=1 beside_ms=5.468 range=3.145..7.200 idle_ms=5.685 range=4.382..7.063 ratio=0.9618 beside_samples=40 idle_samples=40 build_s=37.4 load_before=0.58 load_after=1.28
COMPANION GUEST COST round=2 beside_ms=5.530 range=4.755..11.429 idle_ms=5.259 range=4.702..5.963 ratio=1.0516 beside_samples=40 idle_samples=40 build_s=32.4 load_before=0.87 load_after=1.19
COMPANION GUEST COST round=3 beside_ms=5.066 range=4.578..14.179 idle_ms=5.071 range=4.643..5.924 ratio=0.9990 beside_samples=40 idle_samples=40 build_s=31.7 load_before=0.82 load_after=1.61
COMPANION GUEST COST round=4 beside_ms=5.084 range=4.525..11.043 idle_ms=5.009 range=4.285..6.105 ratio=1.0151 beside_samples=40 idle_samples=40 build_s=31.5 load_before=1.16 load_after=1.40
COMPANION GUEST COST round=5 beside_ms=5.151 range=4.500..8.856 idle_ms=5.037 range=4.559..6.242 ratio=1.0225 beside_samples=40 idle_samples=40 build_s=31.3 load_before=0.96 load_after=1.24
COMPANION GUEST COST ratio-range=0.9618..1.0516 over=5 rounds
```

## What the ratio says

Over the ten rounds of the two runs,
the beside arm cost 0.9618 to 1.0870 of the same probe on an idle guest,
and the ten ratios,
sorted,
are 0.9618,
0.9836,
0.9942,
0.9949,
0.9990,
1.0151,
1.0218,
1.0225,
1.0516 and 1.0870,
whose middle is 1.007.
The build beside the probe added nothing the guest's own spread does not already contain,
and the two arms' ranges overlap in every one of the ten rounds,
so this page calls the difference no finding
(`AGENTS.md`,
rule `QNB`).

The one reading the build did move is the beside arm's longest samples:
11.191 and 12.192 ms in the first run's second and third rounds,
and 14.179,
11.429 and 11.043 ms in the second run's third,
second and fourth,
against 5.92 to 7.06 ms of those rounds' idle arm.
That is the link step,
and it is where a guest that shares a loaded host would move next.

## The deadline this sizes

The value does not move:
100 ms stays,
and its margin of 97 ms stays.

- The ratio says the build this round put beside the probe added nothing measurable,
  to the probe's own spread,
  so nothing here sizes a larger bound.
- The slowest single sample any arm of either run met was 14.179 ms,
  which is seven times inside the shipped bound,
  and no sample of either arm passed 20 ms.
- The 97 ms margin is 28 times the guest's own band of 3.471 ms,
  which is wider than every difference the two arms showed.

What the old value would have refused is therefore nothing this round measured,
because the round found no sample the 100 ms bound came near.
The margin rule the constant's doc states is unchanged,
and the constant's doc cites this page beside the host figure.

## The controls

- `package/git-policy/cli/bin/the-companion-deadline-cites-a-guest-timing.unit.test.ts`
  requires this page to state the guest ratio line and its idle denominator,
  and `companion_deadline.rs`'s doc to cite the guest timing.
  It was red before this page and that doc sentence existed,
  and green after them.
  It is a TypeScript check because a rented machine receives the crate's sources
  with `README.md` and `SPEC.md` and no `doc/` folder
  (`bin/native-rented-machine-worktree-snapshot.ts`),
  so a Rust control of this page would find nothing there.
- The arm's own control,
  `the_idle_arm_times_the_shipped_probe_and_it_answers_a_pass`,
  holds the denominator:
  the probe the idle arm calls is the shipped one,
  it answers a pass,
  and it takes a measurable time.
  It is green in both states of this round's tree,
  and the guest ran it:
  its line there is `COMPANION GUEST COST idle-denominator_ms=3.212`.

## What this measurement does not cover

- A guest that shares a loaded host:
  that is the state issue 6661 met,
  with the workstation's load average above 80 while the guest ran,
  and this round cannot make it,
  because a rented machine is the round's alone,
  its own build loads it to between one and two,
  and no loop of the round adds load of its own
  (`AGENTS.md`,
  rule `NLG`).
  So the companion's answer time under another machine's interference stays unmeasured here,
  and the issue's own state is not reproduced.
- A whole add through the ZFS route:
  the probe is the preflight alone,
  so the route's own steps beside it are not in these figures.
- A guest of the step 22 driver's own build shape:
  that driver builds with `CARGO_BUILD_JOBS=1` in a guest of four,
  where this round's guest built at its own default count in a guest of eight,
  and one job loads a guest less,
  not more.
- Another kernel,
  image or provider size:
  every figure here is one image booted on one provider's size.

## The checks the round ran in that guest

Every one of them ran in the same machine the measurement ran in,
inside its own capped scope,
with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`:

```sh
mise run //package/git-policy/cli:native:rented:check -- <machine>
mise run //package/git-policy/cli:native:rented:clippy -- <machine>
mise run //package/git-policy/cli:native:rented:test -- <machine> account_companion:: --no-capture
mise run //package/git-policy/cli:native:rented:destroy -- <machine>
```

What each answered:

- `check`,
  exit 0,
  after the branch's last source change and again after the last merge of `main`;
- `clippy`,
  exit 0 on its second attempt.
  Its first attempt exited 101,
  because `clippy::shadow_unrelated` denied the binding the beside arm keeps its build's exit in,
  which the round renamed,
  and no behaviour changed;
- `test` with the filter `account_companion::`,
  exit 0,
  38 tests run and 38 passed,
  which holds the companion's own controls,
  the deadline's refusal among them,
  and the arm's denominator control;
- `destroy`,
  exit 0,
  whose last line says the machine is destroyed and nothing of it is left.

What the round did not run there is the crate's whole library,
because this change reaches one module,
and the module's controls are the ones it can move.

## The merges of `main` these figures rest on

The branch was made from `main` at `04c18d982a`,
and four merges of `main` landed under it while the round ran:

- `7a41d479fd`,
  which brought crate sources,
  the `rate-limit-fallback` plugin's files and an `ssg` design page,
  and touched none of this page's or the arm's files;
- `bde7e41693`,
  which brought the driver round of issue 6425's second run,
  20 files all under `package/pi-shared/subagent-driver/` and `package/ssg/aquati.cat/`;
- `89425c2e56`,
  which brought the `claude-cpu-cap` watcher round,
  under `package/claude-cpu-cap/`,
  with two runbook pages;
- `03ec7d49db`,
  which brought the music-player Android round,
  the `lfs-r2-worker` change,
  and five files of this crate from another round's stop-report work,
  none of them in the companion's folder.

Because the last merge did bring crate files,
the round rented a second machine of its own and ran the three checks there on the merged tip:
`check` exit 0,
`clippy` exit 0,
and `test` with the filter `account_companion::` exit 0 with 38 tests run and 38 passed,
and then destroyed it.

## The commands, and where the lines were read from


Typed from the repository's top level,
each in its own capped scope,
with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex`:

```sh
mise run //package/git-policy/cli:native:rented:check -- <machine>
mise run //package/git-policy/cli:native:rented:test -- <machine> --run-ignored only --no-capture companion_guest_cost_measurement_spread
mise run //package/git-policy/cli:native:rented:test -- <machine> --run-ignored only --no-capture companion_guest_cost_measurement
mise run //package/git-policy/cli:native:rented:test -- <machine> the_idle_arm_times_the_shipped_probe_and_it_answers_a_pass --no-capture
mise run //package/git-policy/cli:native:rented:destroy -- <machine>
```

Every line quoted on this page is printed by the arm's own code,
and no figure here is a round figure of a clock,
because each is a sample line the arm printed or a count it printed beside one.
