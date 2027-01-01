# The forced act's guest arms start the library test binary the round built, and `main`'s own arm run beside it

Unapproved and non-final.
Recorded by an agent.
The owner declares the work complete.
This page holds what one round measured and read on 2026-12-07,
and what it left open,
so the facts outlive the round's scratch folder.

## What changed, and why

Issue 6733's first half:
every arm of the forced act's guest driver started `cargo nextest run` inside its guest,
and that command compiles whatever the round pushed before it runs anything,
so an arm could never be the binary the round built outside the guest.
The measured route is
`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/measured-2026-11-29-driver-forced-act/README.md`,
and its own list of what the route would have to keep names
"a helper of the package's that starts the container at the driver's crate path and packs the executable `cargo`
reported,
which does not exist on `main` or on any branch".

`package/git-policy/cli/e2e/forced-act-guest-libtest-binary.ts` is that helper.
It starts `localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29` at `/opt/forced-act`,
builds the library's test target with
`cargo zigbuild --release --locked --lib --tests --target x86_64-unknown-linux-gnu.2.39 --message-format=json`,
reads the executable the artifact line reports,
copies it out of the snapshot the container mounted,
packs it as `forced-act-libtest.tar.gz`,
and pushes it into the guest's `/mnt/shared`.
`package/git-policy/cli/e2e/forced-act-guest-libtest-image.Containerfile` is that image's build history written out,
so a host without the tag can make one;
a run never builds it and refuses,
naming the file,
when the tag is absent.

The driver's `build` step is the container and the pack,
and it touches no guest,
so `all` starts it before the machine exists.
`run` pushes the pack and runs the arm,
and the two scripts of
`package/git-policy/cli/e2e/forced-act-guest-arm-scripts.ts` unpack the pack into `/root/forced-act-libtest`
and start `/root/forced-act-libtest/git-policy-cli-libtest` with libtest's own filter for their test set,
`--include-ignored --nocapture`,
in place of nextest's `--run-ignored all --no-capture --status-level all`.
The four variables the arm reads are exported exactly as before,
and the `SKIPPED` refusal and every marker grep stay.

## The run this page is the record of

One machine of the round's `fo-` prefix,
`c3-16-flex` (8 vCPUs,
16,000 MiB,
`0.307985 CAD per hour` as its create line printed),
Ubuntu 24.04,
kernel `6.8.0-136-generic`,
OpenZFS `2.4.4`,
one guest for every step below.

- create:
  118 s (16:43:23 to 16:45:21),
- prepare (OpenZFS and the Rust toolchain):
  297 s (16:45:39 to 16:50:36),
- the container's build on this host:
  514 s of the host's clock,
  of which `cargo`'s own line reads ``    Finished `release` profile [optimized] target(s) in 7m 59s``,
  36,429,395 bytes packed,
  and the machine was billed for none of it,
- `run` (the push and the arm):
  106 s (17:00:32 to 17:02:18),
- the `release` step's six phases:
  47 s (17:03:26 to 17:04:13).

The arm's own `test result:` line reads
`test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 12583 filtered out; finished in 41.64s`,
and the failure is the one below,
not the route.

Nothing compiled the crate in the guest:
the guest's own `cargo` was never started for this arm,
the archive was unpacked in 8 seconds or less,
and the ten phase lines the driver greps appeared in the arm's log in order.

## The arm's own lines

```text
FORCEDACT phase=path-holder-asked control=refused end=exited-after-the-ask unmount=accepted destroy=gone caller-job=alive ms=10096
FORCEDACT phase=path-holder-killed control=refused end=killed unmount=accepted destroy=gone caller-job=alive ms=20089
FORCEDACT phase=namespace-way8-systemd-shape parent=shared way-eight=true mount=454 holders-copy=gone hosts-copy=stays holder=alive unmount=accepted destroy=gone caller-job=alive ms=91
FORCEDACT phase=namespace-way8-peer-sent-to-way7 way-eight=false outside=the-host route=slave-move-and-unmount parent-after=slave holders-copy=gone hosts-copy=stays directory=removed unmount=accepted destroy=gone caller-job=alive ms=273
FORCEDACT phase=namespace-way7-repaired parent-before=private way-eight=false route=slave-move-and-unmount parent-after=private holders-copy=gone hosts-copy=stays directory=removed mount=454 unmount=accepted destroy=gone caller-job=alive ms=99
FORCEDACT phase=namespace-way7-shared parent-before=slave way-eight=false route=slave-move-and-unmount parent-after=slave holders-copy=gone hosts-copy=stays directory=removed mount=454 unmount=accepted destroy=gone caller-job=alive ms=102
FORCEDACT phase=locked-holder-refused owner=another way8=holder-locked way7=holder-locked holders-copy=stays end=exited-after-the-ask hosts-copy=stays unmount-after=accepted destroy-after=gone caller-job=alive ms=10302
FORCEDACT phase=taskless-namespace-unlistable listns=ENOSYS refusal=holder-unendable ending=enter-and-take-the-copy-out caller-job=alive ms=58
FORCEDACT phase=locked-holder-stopped-through-its-unit manager=running owner=another unit=forced-act-holder.service ... stopped=forced-act-holder.service stopped-namespace=<a namespace number of a guest that no longer exists> namespace-after=gone tasks-after=gone hosts-copy=stays unmount-after=accepted destroy-after=gone checkout-after=unmounted caller-job=alive ms=160
FORCEDACT phase=locked-unit-report-names-the-stop manager=running unit=forced-act-report.service ... report=two forces were given, so this removal of the slot <the fixture's slot> stopped the service unit forced-act-report.service of this account's own user manager, ... start the unit again with `systemctl --user start -- forced-act-report.service`. ... journal-read=yes journal-entry=none journal-unit-field=none namespace-after=gone tasks-after=gone ...
```

No line of that log begins `SKIPPED`,
which is what the driver's own refusal greps for.

The `release` arm's six phases all printed and all six markers were found,
in the same guest,
from the same pushed binary:

```text
FORCEDACT phase=release-cwd-term while-held=refused-errno-16 our-unmount-while-held=errno-16 slot-mount-while-held=present our-unmount-after=accepted slot-mount-after=absent answer=gone tries=1 to-accepted-ms=20.350 wait-ms=1000 pool-answers-the-clone=no ms=92
FORCEDACT phase=release-own-namespace-kill while-held=refused-errno-16 our-unmount-while-held=accepted slot-mount-while-held=absent our-unmount-after=errno-22 slot-mount-after=absent answer=gone tries=1 to-accepted-ms=14.041 wait-ms=1000 pool-answers-the-clone=no ms=95
```

Its own line reads `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 12583 filtered out; finished in 0.63s`,
so `releaseArmScript`'s route is green end to end.

## `main`'s own arm, run in the same guest

The package's guide asks a rewritten guest driver to be run beside `main`'s version,
and to be compared on the lines that say what an arm did.
`main`'s `forced-act-guest-arm-scripts.ts` and `forced-act-guest.ts` are what ran,
started through the same helpers:

- the crate was pushed and built in the guest by `main`'s own build script,
  whose own line reads ``    Finished `release` profile [optimized] target(s) in 20m 23s``,
  which is 1,283 s of the host's clock;
- `main`'s arm then started `cargo nextest run` and ran the same phases,
  and its log holds the same ten lines,
  in the same order,
  with the same fields,
  and the same failure at the eleventh.

That is 20 minutes 23 seconds of the guest's own compile that this round's route does not spend,
measured on one guest in one hour.

## The failure both routes print, and whose it is

Both arms stop at the same assertion,
`package/git-policy/cli/src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_tests.rs:783`.

```text
        report.contains("stopped=the service unit") && report.contains("systemctl --user start"),
```

The sentence the act's own stop writes reads `... stopped the service unit forced-act-report.service ...` in `the_sentences_of_the_stops.rs:67`,
and no file of the crate writes the word `stopped=the service unit` at all,
because `rg --fixed-strings 'stopped=' package/git-policy/cli/src` finds it only in that assertion,
so this assertion cannot hold on any guest.
It came in with `c345754d4b` (2026-12-02T12:45:48-05:00),
which added both the sentence and the assertion,
and the passing `stops-report` run recorded in
`package/git-policy/cli/doc/the-three-source-guards-of-the-locked-unit-stop-are-green-2026-12-03.md`
is a different test that asserts its own fields.
`journal-entry=none` and `journal-unit-field=none` stand beside the report sentence and are not what fails first.

That is a red on `main`'s line,
not on this round's,
because this round changes no Rust,
and `main`'s own route fails identically in the same guest.
Mending it is a Rust change to the crate's own test or its sentence,
and this round's brief puts the crate's Rust out of scope.

## What the next round covers

Twenty-one driver files still run `cargo nextest run` in their guests,
measured by
`git grep --files-with-matches 'cargo nextest run --' -- 'package/git-policy/cli/e2e/*.ts' 'package/git-policy/cli/e2e/**/*.ts' | wc --lines`
after this round:

- `e2e/adoption-guest-arms/adoption-arm.ts`,
  `holder-scan-arm-script-fixture.ts`,
  `sweep-arm.ts`,
  `unmount-arm.ts`;
- `e2e/cancel-and-settle-commands-guest.ts`;
- `e2e/deferred-origin-check-guest.ts`;
- `e2e/doctor-zfs-route-guest.ts`;
- `e2e/forced-act-guest-stops-report.ts`;
- `e2e/managed-git-lock-guest.ts`;
- `e2e/propagation-step-guest.ts`;
- `e2e/removal-force-guest-arm-scripts.ts`;
- `e2e/removal-lineage-proof-guest-arms-fixture.ts`;
- `e2e/sanoid-coverage-guest.ts`;
- `e2e/settling-command-guest.ts`;
- `e2e/shutdown-unmount-guest-scripts.ts`;
- `e2e/slot-state-and-move-refusal-guest.ts`;
- `e2e/step-19-guest-arms/shutdown.ts`;
- `e2e/step-21-arms/arms.ts`;
- `e2e/step-22-arms/holder-scan-arm.ts`,
  `measurement-arm.ts`.

Four of them run the crate's library test target
(`--lib`):
`deferred-origin-check-guest.ts`,
`forced-act-guest-stops-report.ts`,
`propagation-step-guest.ts`
and `settling-command-guest.ts`.
Seventeen run the executable's own test target
(`--test native_binary`),
whose binary is the crate's `target/release/monochromatic-git-policy-cli`,
and one of the seventeen is the unit control `removal-lineage-proof-guest-arms-fixture.unit.test.ts`,
which reads those scripts' own words rather than running them.
Each has its own filterset and its own markers,
and each needs the same three changes this round made:
a helper that builds and packs that target,
an arm line that starts it,
and the control beside it.

## What this page does not claim

- It does not claim a passing arm:
  the arm's own `arm-finished` line has not appeared on any rented guest,
  because the assertion above stops the arm at its eleventh phase on `main` and on this branch alike.
- It does not price the route again:
  the 924-second window of the page of 2026-11-29 stands,
  and this page gives the figures of one more run so a reader can see them beside that one.
- It does not retire the driver's other steps:
  `user-manager` and `stops-report` still have their own guest scripts,
  and `stops-report` still compiles in the guest.
