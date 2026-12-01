# An Android install measured for convergence, a second install's price, and the order of the package record

Status:
**unapproved and non-final**;
the owner declares completion.
Written on 2026-12-01 by a round that measured three things about the Android route
which had been reasoned and never run.
What is done and what is still open are named at the end.

## What was reasoned and never run

Merge `cc957b238e` makes the Android copy read as present only when every package the lock names
holds its own `package.xml`,
and the install of that route writes its completion marker last
(`install_rust_android.rs:274`).
Three things about that rested on reasoning alone:

1. that a fresh install converges,
   which needs `list` to say `ok` and a second `install` to change nothing;
2. what a second install over a present copy costs,
   which is the price of running the route again on a machine that already holds one;
3. that the SDK's own installer writes a package's `package.xml` after that package's last file,
   which is the reasoning the new rule rests on.

The third one is the one that could be red.
If the SDK wrote no such record,
every real copy would read as absent,
`list` would say drift,
and every `install` would run the route again.

The gate read of 2026-12-01 put all three on a rented machine with network,
in a disposable account,
so that no real toolchain root is touched.
It is item 3 of that read,
under "What a build round is told,
and what is measured first".
The session took its words with the owner's veto open,
in the decision record's section "The shadow tools' design choices of 2026-12-01".

## Where it was measured

A rented machine,
billed by the hour,
made and destroyed by this round through `mvm` on the OVHcloud backend.
Its size is `b3-8-flex`:
2 vCPUs,
7,746 MiB of memory as the guest reports it,
and 50 GB of disk.
The image is the backend's own picture of Ubuntu.
No address,
machine name or account name is written here.

The account the measurement ran in was a directory of its own on that machine,
`/srv/xw/account`,
named by both `HOME` and `XDG_DATA_HOME`.
So the toolchain root,
the SDK,
the downloads and the record of the locks all sat under it,
and the image's own account held no toolchain.
That is what "a disposable account" comes to here:
a fresh directory,
never a real root.

What was installed is the lock's Android row alone,
`android-sdk` at version `23.0`,
with the four packages that row names
(`toolchain.lock.json:1605-1650`):
`platforms/android-37.0`,
`build-tools/37.0.0`,
`ndk/29.0.13846066` and `platform-tools`.
Nothing else of the lock was installed.

`mpm-shadow` itself was built on that machine from the base this branch was made from.
The crates the binary needs were copied over as an archive of the committed tree,
and `cargo build --release --locked` ran in `package/mpm-shadow/cli`.
The version it printed,
and the commit it was built from,
are recorded under "What each arm did".

## How each thing was measured

- **Convergence**:
  after the install of the row ended,
  `mpm-shadow list` and then `mpm-shadow install android-sdk` ran again,
  each with its output and its exit status kept.
  `list` exits 1 when it reads drift,
  which its own help text says,
  so a zero there is the "no drift" answer.
- **The price of a second install**:
  the observer never reads the completion marker,
  so removing only that marker leaves the copy counted as installed,
  and an `install` then does nothing.
  The re-run was therefore forced the way the gate read gives.
  The copy's `cmdline-tools/<version>` directory was removed,
  which is the directory the installer itself removes before it unpacks a fresh one
  (`install_rust_android.rs:227-233`),
  and `install android-sdk` then ran the route again.
  Bytes were counted from the machine's own interface counter,
  `/sys/class/net/<interface>/statistics/rx_bytes`,
  read immediately before and immediately after each arm.
  Time was read from `date --iso-8601=seconds` on that machine,
  across the same span.
- **The control**:
  the same `install android-sdk` over the finished copy with nothing removed,
  which must change nothing and cost no download.
  It ran beside the arms,
  in the same round,
  on the same machine.
- **The order**:
  for the copy the install left,
  each package's `package.xml` was compared with the newest other file in that package's directory,
  by `stat`'s own change times.
  One package,
  `platform-tools`,
  was additionally installed into a scratch SDK under `strace -f -tt -e trace=%file`.
  So the moment the record is created,
  and the moment the last other file is written,
  are both read from the system calls themselves rather than from the times left behind.

## What each arm did

Not yet written.

## What this shows, and what it does not

Not yet written.

## What is open

The measurements,
their readings and every judgement drawn from them are unapproved and non-final.
The round's own account of what it did,
what it checked and what it left open is written here as each step is done.
