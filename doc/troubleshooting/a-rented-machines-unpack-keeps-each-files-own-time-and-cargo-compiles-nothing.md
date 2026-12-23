# A rented machine's unpack keeps each file's own time, and Cargo then reports success having compiled nothing

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/foundation/iso_time.rs` is now `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/text_time_and_records_written_like_javascript/utc_time_stamps_like_javascript.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `681e11f752`.

Note 2026-12-15T18:55:05-05:00:
`toolchain.lock.json` is now `chromapm.lock.json`,
renamed on 2026-12-14 in `f6f0e0ef8b` (`doc/decision/chromapm-adoption.md`).
This record keeps the names of its time.

Unapproved and non-final:
the owner declares completion.
Written on 2026-12-01 by the round for issue 6838,
over a `c3-16-flex` machine that round made and destroyed,
with `package/git-policy/cli` 0.6.1-alpha.59 and the toolchain `toolchain.lock.json` pins:
cargo 1.102.0-nightly (39eba940b 2026-11-27),
rustc 1.102.0-nightly (2be539647 2026-11-29).

## Symptom

A `native:rented:*` call reports the crate's build as finished without a line that the crate was compiled,
for a tree the round has changed since the machine last built.
The call ends zero and a reader takes the run as green.

Measured on 2026-12-01 on the round's own machine.
The call that made the machine compiled the crate and wrote its build folder
(`Finished dev profile ... target(s) in 2m 19s`).
Then one source,
`package/git-policy/cli/src/native/foundation/iso_time.rs`,
was given a comment line and the time `2026-12-01 11:40:00-05:00`,
which is before that build.
The same call then printed:

```text
    Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 0.17s
```

and no line naming the crate,
in 113 seconds of call wall time,
most of which is the machine check,
the preparation answers,
the snapshot and the push.
The tree on the machine held the new comment:
the build was skipped,
not misdirected.

The same source,
touched at the moment of the call instead,
printed:

```text
    Checking monochromatic-git-policy-cli v0.6.1-alpha.59 (~/git-policy-cli-rented/repository/package/git-policy/cli)
    Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 20.42s
```

Which of the two a call prints is decided by a file's modification time,
and a round's own worktree writes that time,
so a green run in a kept log cannot be told from a skipped one by the build's own output.
Before this branch the only lines that distinguished them were the `Checking` line's presence.

## Root cause

### What the flow does to a file's time

`package/git-policy/cli.container-tests/src/remote_machine_script.rs` (`tree_steps_lines_of`)
replaces the tree on the machine with the pushed archive:

```text
rm --recursive --force ~/git-policy-cli-rented/repository
mkdir --parents ~/git-policy-cli-rented/repository
tar --extract --gzip --file '/mnt/shared/subject.tar.gz' --directory ~/git-policy-cli-rented/repository
```

`tar --extract` gives each file the modification time the archive holds,
and the archive is made from the worktree itself with `tar --create`
(`package/git-policy/cli.container-tests/src/remote_prepare_snapshot_entries.rs`,
`snapshot_tar_words_of`, called by `push_the_worktree_snapshot` in
`package/git-policy/cli.container-tests/src/remote_prepare_worktree_snapshot.rs`),
so each file arrives with the time the round's own worktree last wrote it.
The build folder is outside the tree
(`CARGO_TARGET_DIR=~/git-policy-cli-rented/target`) and outlives the call,
which is what makes a second call cheap.

Those two facts together are the defect.
A source changed in the worktree while an earlier call's build was still running
carries a time that build already passed,
and nothing in the flow compares the source's *content* with what the machine built:
the time is the whole of the answer Cargo gives.

### What Cargo compares

Cargo keeps,
next to every compiled unit,
a dep-info file whose name ends `.d`,
and the time it was written is taken as the moment the unit's `rustc` started.
`src/compiler/fingerprint/mod.rs` at the pinned commit:

- the dep-info file is the reference the unit's own sources are compared with
  (`src/compiler/fingerprint/mod.rs#L944-L949`):

  ```text
  // For each env var we see if our current process's env var still
  // matches, and for each file we see if any of them are newer than
  // the `dep_info` file itself whose mtime represents the start of
  // rustc.
  ```

- the comparison itself,
  with the comment above it
  (`src/compiler/fingerprint/mod.rs#L2187-L2228`):

  ```text
  if path_mtime <= reference_mtime {
      continue;
  }

  return Some(StaleItem::ChangedFile {
      reference: reference.to_path_buf(),
      reference_mtime,
      stale: path.to_path_buf(),
      stale_mtime: path_mtime,
  });
  ```

  Equal times count as fresh,
  deliberately:
  the `<=` is Cargo's own conservative answer to filesystems whose timestamps are coarser than a second.

- the function's contract says the same in one line
  (`src/compiler/fingerprint/mod.rs#L2099-L2100`):

  ```text
  /// The `reference` file is considered as "stale" if any file from `paths` has a newer mtime.
  ```

- a source the tree no longer holds is rebuilt,
  not skipped (`src/compiler/fingerprint/mod.rs#L2190-L2196`,
  `StaleItem::MissingFile` where `paths::mtime_recursive` fails),
  so a file the round deleted is safe already.

So a source whose time is *older* than the dep-info file is fresh,
whatever its content is.
That is the whole of the trap:
the round's change arrives with an older time,
Cargo answers fresh,
and the call prints `Finished` for a tree it never compiled.

### Which settings and flags change that

The comparison is the `FingerprintMethod` of the unit,
and it is `Mtime` unless the unstable `checksum-freshness` feature is on.
`src/compiler/fingerprint/mod.rs#L1589-L1601`:

```text
let fingerprint = if build_runner.bcx.gctx.cli_unstable().checksum_freshness {
    build_runner
        .bcx
        .gctx
        .build_config()?
        .fingerprint
        .unwrap_or_default()
} else {
    FingerprintMethod::Mtime
};
```

The config key and the flag are Cargo's own
(`doc/book/src/reference/unstable.md#L619-L644`,
`doc/book/src/reference/unstable.md#L639-L648`):

- `-Z checksum-freshness`,
  which "will replace the use of file mtimes in cargo's fingerprints with a file checksum value",
  and whose checksum "algorithm can change without notice between cargo versions";
- `build.fingerprint`,
  whose values are `mtime` (the default) and `content`,
  and which is read only when that unstable feature is on,
  as the code in section `Which settings and flags change that` shows;
- the checksums live in the dep-info file itself,
  as `# checksum:` lines
  (`src/compiler/fingerprint/dep_info.rs#L425-L445`).

Two limits of that route matter here,
both from the same section of the book:
files a build script ingests "will continue to use mtimes,
even when `checksum-freshness` is enabled",
and the feature is unstable,
so a nightly-only flag on a command line a local task does not carry.

`--offline`,
`--locked`,
`--all-targets` and the profile do not take part in this comparison.
`CARGO_INCREMENTAL` does not either:
incremental compilation sits after the freshness answer,
and an answer of fresh never reaches it.

## Verification

The harness is the flow's own two calls and one file's time,
and it needs a machine the round made.

```sh
# package/git-policy/cli: on this machine, the first call makes, prepares and builds
export MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex
pants --no-pantsd run //package/git-policy/cli:native.rented.check -- <the round's machine>

# package/git-policy/cli: a source changed, with a time before the build the call above wrote
printf '\n// a line no build has compiled\n' >> package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/text_time_and_records_written_like_javascript/utc_time_stamps_like_javascript.rs
touch --date='2026-12-01T11:40:00-05:00' package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/text_time_and_records_written_like_javascript/utc_time_stamps_like_javascript.rs
pants --no-pantsd run //package/git-policy/cli:native.rented.check -- <the round's machine>
```

The catalogue that fails,
on a tree the round changed:

- a source changed and given a time before the machine's last build:
  `Finished ... in 0.17s`,
  no `Checking` line,
  exit 0.
  This is the symptom's own run.
- the same source tapped by `touch` at the moment of the call:
  the crate is compiled,
  20 seconds.
  Both runs are in the "Symptom" section.

The catalogue that works,
and stays working after the mend:

- a source the round deleted:
  Cargo rebuilds the unit,
  because the dep-info file names a path that is gone.
- a source whose content changed and whose time is after the build:
  the crate is compiled,
  as the local task would compile it.

### Cargo's own words, read on the machine

Cargo prints the whole comparison when it is asked to
(`CARGO_LOG=cargo::compiler::fingerprint=info`,
the line `src/compiler/fingerprint/mod.rs#L2039` writes).
The same file,
changed,
with the time of the moment on the round's machine at 2026-12-01T13:55:14-05:00:

```text
stale: changed ".../package/git-policy/cli/src/native/foundation/iso_time.rs"
dirty: FsStatusOutdated(StaleItem(ChangedFile { reference: ".../target/debug/build/monochromatic-git-policy-cli/32ba831cecbd4899/fingerprint/dep-lib-git_policy_cli", reference_mtime: FileTime { seconds: 1796150985, nanos: 234416569 }, stale: ".../package/git-policy/cli/src/native/foundation/iso_time.rs", stale_mtime: FileTime { seconds: 1796151314, nanos: 263802975 } }))
    Checking monochromatic-git-policy-cli v0.6.1-alpha.59 (...)
    Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 19.81s
```

`1796150985` is 2026-12-01T18:49:45Z and `1796151314` is 2026-12-01T18:55:14Z:
the source is five and a half minutes after the dep-info file,
so Cargo rebuilt it.
The same changed file,
given the time `2026-12-01T11:40:00-05:00` instead,
printed no stale line at all and ended `Finished ... in 0.18s`:
Cargo never looked at the content,
because the time said fresh.

### One thing this round did not explain

Between 2026-12-01T13:12 and 13:45 the round's machine re-checked the crate on calls whose tree was
byte-identical to the tree the call before it unpacked,
three times in a row,
at 20.62,
20.12 and 19.95 seconds of `cargo check` for `monochromatic-git-policy-cli` alone.
A call whose tree differed only in a source's *time*,
set before the build the machine already had,
compiled nothing at 0.17 s.
Two calls of the same code later in the round,
at 13:52 and 13:56,
found the same unchanged tree fresh at 0.17 s.
So an unchanged tree cost one crate's check for part of that hour and nothing outside it,
and this round did not establish what decided which.
What it does mean for a reader:
the crate's `Checking` line alone is not evidence that a tree changed,
and a round that wants to know what changed reads the call's own line about the sources it gave a time to.

## Verified workarounds

1. Touch the sources,
   then call again,
   which is what the round that found the trap did
   (`4a1a930181`'s own log:
   `Finished ... in 0.13s` at 09:24:24,
   then sources touched at 09:33:30
   and `Finished ... in 18.25s`).

   ```sh
   # package/git-policy/cli: the time the machine's last build has not passed
   touch package/git-policy/cli/src/native/foundation/iso_time.rs
   ```

   Costs:
   the round must remember it after every change,
   and it rewrites its own worktree's file times,
   which is a fact about the checkout that other tools read.
   It also compiles the crate *and every path crate* whose files were touched,
   which is the whole rebuild the mend below avoids.
2. The mend this branch ships,
   in the flow itself (`tree_steps_lines_of` and `tree_manifest_adoption_line_of`):
   after the unpack,
   a manifest of the tree's sha256 checksums is written beside it,
   the paths whose checksum differs from the manifest of the last unpack of **that action** are given this unpack's time,
   and that manifest becomes the next call of that action's comparison.
   A file whose content did not change keeps the archive's time,
   which the build already passed,
   so a call that changed nothing compiles nothing *because of its sources*.
   The call prints one line naming the files it gave a time to,
   or saying that none changed.
   Three things the first draft of this mend got wrong,
   each with a control in
   `package/git-policy/cli.container-tests/tests/remote_machine_reference_corpus.rs`:
   one manifest shared by the four actions let a `test` call's build answer stand for `check`'s,
   because Cargo keeps a fingerprint per unit and each action builds a set of its own;
   a manifest adopted before the build let a call interrupted inside its build leave the next call answering fresh for
   a tree that action never compiled;
   and a name `sha256sum` escapes (a backslash or a newline) shifts every column of its line,
   so a tree holding one is now refused by a line naming the count and the characters,
   rather than compared wrongly.
   Costs:
   one pass of `find` and `sha256sum` over the tree,
   measured at 139 milliseconds over 5,149 files of 65,556,723 bytes on the round's machine,
   four manifest pairs and four lists beside the build folder,
   one whole rebuild the first time each action meets a machine whose build folder another action warmed,
   and one whole rebuild on a machine that holds a build folder and no manifest.
   Measured on 2026-12-01 on a new `c3-16-flex` machine with the merged tree:
   `check` 1m 48s of `cargo`,
   whose first call also made and prepared the machine;
   `clippy` 1m 28s,
   its own first call there;
   `test` with the filter `foundation::iso_time` 2m 14s,
   its run 7 tests of 12,040,
   all passing.
3. `-Z checksum-freshness` with `build.fingerprint = "content"` in the machine's own Cargo configuration,
   which needs no change to the flow at all.
   Costs:
   it is unstable and may change or vanish (the book's own words above);
   the checksum algorithm changes between cargo versions,
   which invalidates the build folder the flow keeps across a toolchain bump;
   files a build script ingests keep using mtimes;
   and the configuration must be written on the machine,
   outside the snapshot the flow pushes,
   so a machine made by one release and driven by another can disagree about it.

## What does not work

- Waiting:
  the time is written by the round's own host,
  not by the machine,
  so no wait on the machine changes the answer.
  The trap needs no race either:
  a `touch --date` sets the failing input on purpose.
- Pushing with `tar --mtime=<now>` for the whole tree:
  it gives every file the time of the unpack,
  so every call recompiles the crate and every path crate.
  Measured on the round's machine as the other end of the range;
  see the guide's section.
- Reading the flow's log alone:
  before this branch a kept log held no line that told a skipped build from a fresh one,
  which is why the mend adds one.
- Touching only `Cargo.toml`:
  the dep-info of a unit lists its own sources,
  and a source's older time is what the comparison reads.
- Deleting the build folder:
  it answers the symptom with a whole rebuild on every call.

## Upstream filing decision

Nothing is filed upstream.
This repository's flow is the side that puts a time Cargo cannot use onto a source,
and filing anything about it is the project owner's decision,
not this round's.

The six constraints,
walked:

1. **Is it really upstream's fault?**
   No.
   Cargo's answer is documented,
   deliberate and conservative:
   mtime is the default freshness method,
   equality counts as fresh on purpose,
   and a content-based method exists behind an unstable feature.
   The defect is a caller that hands Cargo a time older than the build it needs.
2. **Can upstream fix it?**
   Not applicable,
   since the defect is not theirs.
   A stable content-based freshness method would remove the class,
   and the book's `checksum-freshness` section says that is the direction.
3. **Are they supporting this use case?**
   Partly:
   CI caches are named in that section as the reason the feature exists,
   which is this shape of use.
4. **Would the repo welcome our contribution?**
   Not checked,
   because nothing is filed.
5. **Will they likely fix it?**
   Not checked,
   because nothing is filed.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   Not applicable:
   the fix this round prototyped is in this repository's flow,
   not in Cargo.

No `agent-browser` link or tracker search was needed past the source citations in section `Upstream filing decision`,
because the record files nothing;
the source links in "Root cause" were each opened and confirmed to land on the quoted text.
