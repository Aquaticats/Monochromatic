# The figures behind the cargo-shadow cleanup proposal, and the scripts that took them

Unapproved and non-final.
This folder holds every count,
measurement and check the proposal `../cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md` rests on,
so that a later reader can see how each figure was taken and can take it again.
Each script is read-only towards everything it does not write,
and each ran in its own `systemd-run --user --scope --slice=agent-work.slice` with a memory,
CPU,
task and runtime bound.

Two readings in here are not repeatable in the same hour,
because the folder and the repository move while rounds are made and removed:
the tree counts and the three samples.
Their scripts are here so that a reader allowed to read inside the build folder can take them again;
the page says at each figure when it was read.

## The counts

### `count-build-base-trees.ts` and `build-base-trees-2026-11-29.txt`

What it does:
lists every shard directory of `/home/user/.cargo/build` once,
`stat`s each tree,
and lists each tree to three directories deep to find its profile directories,
which is what `profile_dirs_read` does (`package/cargo-shadow/cli/src/lean_build_trees/profile_directories.rs:146-190`).
It reads nothing below a profile directory,
and it deletes nothing.

Command:
`node count-build-base-trees.ts /home/user/.cargo/build 7`

What it printed,
read at 2026-11-29T05:54:19-05:00:
17,174 trees in all;
12,514 under `toolchain/nightly-2026-11-16`,
479 of them holding a profile directory and 144 whose own writes are older than seven days;
133 under `toolchain/nightly-2026-11-28`,
90 holding a profile directory;
80 under `toolchain/nightly-2026-11-29`,
40 holding a profile directory;
2 under `toolchain/nightly-x86_64-unknown-linux-gnu`,
1 holding a profile directory;
and 4,445 in the template shape,
every one holding a profile directory.

The 144 is a **ceiling** and not a floor:
the tool's own `last_activity` reads more timestamps than this script does,
and a newest-of-more-timestamps can only be newer.
The script says so in the comment above `treeOwnActivity`.

### `count-worktree-toolchain-pins.ts` and `checkout-pins-2026-11-29.txt`

What it does:
finds the checkouts `list_checkouts` would find (the main checkout and every registered worktree whose directory exists),
reads the four files a checkout pins a toolchain in,
and prints the dated nightly each names,
then how many checkouts pin each name.
It reads one key of each file and nothing else.

Command:
`node count-worktree-toolchain-pins.ts . /home/user/.rustup`

What it printed,
run at 2026-11-29T07:27:52-05:00:
23 checkouts;
7 pin `nightly-2026-11-16`,
1 pins `nightly-2026-11-28` and 15 pin `nightly-2026-11-29`;
and rustup's `settings.toml` names no dated nightly,
only the floating `nightly-x86_64-unknown-linux-gnu`.
The count moved during the hour:
22 at 05:54:49,
26 at 06:28 and 23 at 07:27:52,
because a round that ends takes its worktree with it.

### `build-base-names-2026-11-29.txt`

What it holds:
the names of single named folders and nothing inside them,
which is all this work is allowed to read of the build folder:
the build folder's own names (256 two-hex-digit shards,
one `toolchain` folder and one stray probe file),
the four toolchain folders,
and how many shard directories each of them holds.

Command:
`ls /home/user/.cargo/build`,
`ls /home/user/.cargo/build/toolchain`,
and `ls <each toolchain folder> | wc --lines`.

What it printed,
read at 2026-11-29T07:07:18-05:00:
256 shards,
four toolchain folders holding 256,
107,
74 and 2 shard directories.

## The three samples

### `read-units-and-ages.ts` with the three summaries

What it does:
enumerates trees,
profile directories and units exactly as `lean_unit_reader.rs` and `lean_build_trees.rs` do,
reads the `rustc` field from the first JSON file of each unit's fingerprint directory,
takes each unit's time from `invoked.timestamp` where it exists and from that JSON otherwise,
and sums each path's allocated blocks (`st_blocks` times 512),
counting a hardlinked inode once per scan.
It also applies the shipped sweep's rule sample-wide,
which is not what the tool does per profile directory,
and the page says so where it uses that figure.

Command:
`node read-units-and-ages.ts /home/user/.cargo/build --shards 00,01 --json <summary>` for sample 1,
and the same with the toolchain folder as the base for samples 2 and 3.

What the three printed,
all read on 2026-11-28:

- `sample-1-two-shard-buckets-2026-11-28.json`:
  147 trees of 16,800,
  70 profile directories,
  30,031 units,
  27.00 GiB of units,
  225 incremental directories of 2.51 GiB;
  a one-day bar removes 28,819 units (25.48 GiB),
  three days 26,610 (23.52 GiB),
  seven days 23,560 (20.58 GiB),
  thirty days nothing;
  23 trees were written to within a day.
- `sample-2-nightly-2026-11-28-2026-11-28.json`:
  79 trees,
  43 profile directories,
  13,086 units,
  12.96 GiB,
  445 incremental directories of 26.92 GiB,
  10 unreadable units;
  no bar removes anything,
  on that folder's first day.
- `sample-3-built-trees-under-nightly-2026-11-16-2026-11-28.json`:
  479 trees,
  566 profile directories,
  155,304 units,
  175.42 GiB,
  2,480 incremental directories of 20.52 GiB,
  624 unreadable units;
  a one-day bar removes 132,030 units (147.03 GiB),
  three days 10,277 (10.39 GiB),
  seven days 6,705 (7.27 GiB),
  thirty days nothing;
  82 trees were written to within a day.

### `hand-made-base-cross-check-of-the-scan-2026-11-28.json`

What it is:
the scan's own output over a hand-made build base of two compiler groups,
one unit of each,
a hardlinked pair of files,
an old incremental directory and one new-layout unit.
It is the check that the scan and the tool agree:
the tool's dry run over that base printed `would remove 1 units and 1 incremental directories (0.07 GiB)`,
and the scan reported 52,737,024 bytes of unit and 21,067,776 bytes of incremental state,
which is the same 0.07 GiB with the same two entries.
The tool was pointed at that base by a `CARGO_HOME` of that round's own,
never at the real one.

## The age fields

### `measure-age-fields.ts` and `measure-age-fields-2026-11-29.txt`

What it does:
makes ordinary file states in a disposable folder it is given,
and prints each one's modification and status-change times.
It writes only inside that folder.

Command:
`node measure-age-fields.ts <a disposable folder of the caller's own>`

What it printed,
run at 2026-11-29T07:22:04-05:00 on this machine's ZFS:
a file written a moment ago has both times equal;
a file whose modification time was put nine days back with `utimes` reads 9.00 days by modification and 0.00 by status change;
a copy that keeps the timestamps reads the same pair,
and so does a plain copy followed by `utimes`;
a `chmod` on a nine-day-old file moves the status-change time forward and leaves the modification time alone,
by the whole separation between the two operations,
which is why the repeatable reading prints that step in microseconds;
and two names hardlinked to one inode share one status-change time,
which a `chmod` through either name moves for both.
That is the reading the proposal's floor for a copied tree stands on,
and it agrees with the one taken on 2026-11-28 by a fixture whose script did not outlive its scratch.

## The checks on this page

### `check-quotes-against-records.ts`

What it does:
finds every quotation the page makes of a record of this repository,
with whitespace collapsed and blockquote markers stripped on both sides,
and looks each one up in the record it came from.
It checks a blockquoted paragraph and any double-quoted span of forty characters or more,
and a quotation the page shortened with an ellipsis is checked piece by piece.

Command:
`node check-quotes-against-records.ts ../cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md <record>...`
where the records are the owner's answers of 2026-11-28,
`doc/planning/lean-build-dirs.md`,
the tool's `README.md`,
the measurement record,
the third read's own text,
and the page's own text at `c3bff2f326` for the quotations of what
it used to say (`git show c3bff2f326:doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md`).

What it printed:
149 quotations,
49 of them blockquotes,
every one found in a record and none missing.
The third read's text expires with the machine's scratch;
the page's text at `c3bff2f326` does not,
because it is a commit,
and a later reader can pass either.

### `rewrap-quoted-blocks.ts`

What it does:
re-wraps the page's blockquoted paragraphs so each line ends after a comma,
a colon,
a semicolon or a full stop,
which is the break the repository's linter asks for.
It joins the quoted lines with one space first,
so the collapsed text and the rendering are unchanged.

Command:
`node rewrap-quoted-blocks.ts ../cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md`

What it printed:
689 quoted lines written.

## The check on this page's citations

### `check-cited-lines.ts`

What it does:
finds every `path:line` and `path:from-to` the proposal cites,
resolves each cited path (cargo and `cargo-sweep` at the commits the page names,
everything else in this worktree),
checks that the range lies inside the file and does not run backwards,
and for the ranges the page's claims lean on checks that a token the claim depends on stands inside the range.

Command:
`node check-cited-lines.ts ../cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md <worktree> <cargo-at-ae8f06eb4> <cargo-sweep-at-94a7cf012>`

What it printed:
190 citations with every range in bounds,
and every one of the range checks for content holding,
once the six wrong `lean_run_steps.rs` ranges and two minor offsets were corrected.
The cargo and `cargo-sweep` files it needs are fetched with `gh api` at the commits the page names;
they are not committed here,
because the commit hash is what pins them.
