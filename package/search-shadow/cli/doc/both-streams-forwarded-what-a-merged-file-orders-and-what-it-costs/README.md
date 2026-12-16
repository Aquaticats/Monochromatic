# What forwarding both streams through a pipe orders, and what it costs

Unapproved and non-final.
Written by the round that measured it on 2026-11-30,
between 21:12 and 21:27 of the clock (`date --iso-8601=seconds`),
on this workstation's kernel `7.3.6-3-cachyos`,
with `ripgrep 16.0.0`,
`grep (GNU grep) 3.12-modified` and `find (GNU findutils) 4.11.0-modified`.
Nothing in the crate was changed;
the probes are throwaway programs kept beside this page,
and every claim below says whether it rests on a run of a program,
on a program's own source,
or on arithmetic over counted bytes.

The four facts were owed by `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The shadow tools' later questions:
what the session takes,
with the owner's veto open",
which records that one question waits on a measurement:
"whether the output cap also stops a search whose standard error runs away",
because its ranking "rests on a fact nobody has measured".
The gate read that drafted the question left four facts out.

## The four questions

1. Whether lines reach a file in another order when a search's two streams are each forwarded through a pipe of their own and both end in one file.
2. What a second pipe and the copy it needs cost.
3. How many bytes of standard error `find` and `grep` write when most directories cannot be read.
4. Whether the file that filled in issue 3474 also received the tool's standard error.

The third needed `rg` beside `find` and `grep`,
because a bound would apply to the standard error of any shadowed tool.

## What was measured, and with what

Three programs under `probes/` do the work.
They are throwaway:
none is built into `search-shadow`,
and no crate file names them.

- `a-throwaway-forwarder-that-pipes-both-streams.rs.txt`:
  starts a named tool,
  gives it a pipe for each stream,
  and copies each stream on as it arrives,
  in 64 KiB reads,
  which is the chunk size `package/search-shadow/cli/src/output_cap/passing_the_output_on.rs` copies with.
  It keeps the tool's exit status.
  It has four modes:
  `--both` (a pipe for each stream,
  the shape options A and B describe),
  `--stdout-only` (a pipe on standard output alone,
  which is what the shipped cap does),
  `--hold-stdout` and `--hold-stderr` (the positive controls:
  one stream is held in memory and written only after the tool has ended).
  It does **not** count bytes against a cap:
  a cap's counter is an addition in memory beside the copy,
  so what is measured here is the pipe and the copy without it.
- `the-driver-that-counts-order-and-times-the-arms.rs.txt`:
  the subcommand `order` runs each cell ten times and compares merged files line by line;
  the subcommand `cost` times four arms in five interleaved rounds per cell.
- `the-generator-of-the-fixture-trees.py`:
  builds the fixture trees once,
  so every round walks the same shape.

The two Rust sources are kept with a `.txt` ending because the repository's Rust linter reads every
`.rs` file as a crate source:
it wants every item documented and puts a file at 300 code lines,
and these are throwaway programs that were never part of the crate.
The build commands below copy each one to a `.rs` name in the scratch folder before `rustc` reads it.
The fixture trees,
under the run's scratch folder:

- `small-tree`:
  30 readable folders of two files,
  every fifth folder unreachable (mode 000).
  `grep -rn needle .` prints 24 lines and 6 error lines there.
- `wide-tree`:
  200 readable folders of 20 files of 50 lines,
  and 200 unreachable folders.
  `grep -rn needle .` prints 200,000 lines (10,764,000 bytes) and 200 error lines.
- `refused-tree`:
  2,000 unreachable folders and nothing readable,
  so standard output is empty.
- `volume-short-names` and `volume-long-names`:
  64 unreachable folders each,
  folder names of 4 and 60 digits.

The tools are run by absolute path (`/usr/bin/rg`,
`/usr/bin/grep`,
`/usr/bin/find`),
so no `PATH` lookup can pick a shadow.
`rg` gets `--no-config`,
so a configuration file cannot change a run.
`rg` is measured twice:
as it is normally invoked,
and with `--sort path --threads 1`.
The second form exists because the first does not write the same bytes twice (see the control below).

### The commands

Every run below started inside its own capped scope,
with a `HOME` and a `PATH` of its own,
in the run's scratch folder `~/temp/agent/search-shadow-cli-what-bounding-standard-error-would-cost-a-person-is-measured-with-a-throwaway-forwarder-scratch`.

```sh
# build the probes (the sources are kept as text, and rustc wants a .rs name)
cp probes/a-throwaway-forwarder-that-pipes-both-streams.rs.txt "$SCRATCH/forwarder.rs"
cp probes/the-driver-that-counts-order-and-times-the-arms.rs.txt "$SCRATCH/measurements.rs"
rustc --edition 2021 -O -o "$SCRATCH/both_streams_forwarder" "$SCRATCH/forwarder.rs"
rustc --edition 2021 -O -o "$SCRATCH/both_streams_forwarding_measurements" "$SCRATCH/measurements.rs"

# build the fixture trees once
python3 probes/the-generator-of-the-fixture-trees.py "$SCRATCH/fixtures"

# the order measurement: ten rounds per tool and tree
HOME="$SCRATCH/runs/order-home" PATH=/usr/bin:/bin \
  "$SCRATCH/both_streams_forwarding_measurements" order \
  --workspace "$SCRATCH" --forwarder "$SCRATCH/both_streams_forwarder" --rounds 10

# the cost measurement: four arms, five rounds, interleaved
HOME="$SCRATCH/runs/cost-home" PATH=/usr/bin:/bin \
  "$SCRATCH/both_streams_forwarding_measurements" cost \
  --workspace "$SCRATCH" --forwarder "$SCRATCH/both_streams_forwarder" \
  --repo <the checkout> --rounds 5
```

Each was wrapped as `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no -p MemoryMax=2G -p CPUQuota=200% -p TasksMax=256 -p IOWeight=1 -p RuntimeMaxSec=1200`.
The volume runs and the issue 3474 runs were shell loops;
each reading in `readings/` names the shape it ran over.

## Fact one: the order of lines in a merged file

### What moves the order

Two mechanisms are at work,
and neither is the second pipe alone.

The first is the pipe the shipped cap already puts on standard output (`package/search-shadow/cli/src/output_cap.rs`,
`command.stdout(Stdio::piped())`).
A tool whose standard output is on a pipe hands those bytes to a reader,
and a write the tool makes to standard error can reach the file before the reader has copied on the standard-output bytes the tool wrote first.
That is measured,
not reasoned:
in this capture of one `find -type f` cell
(the probe starts the tool by its absolute path,
so its error lines carry that path),
the shipped shape's merged file holds 5 lines of its 54 that neither stream wrote (`readings/find-small-tree-merged-file-three-ways.txt`,
third block):

```text
     1	/usr/bin/find: ‘./d20’: Permission denied
     2	/usr/bin/find: ./d12/one.txt
     3	./d12/two.txt
     ...
    10	‘./d15’: Permission denied
    11	/usr/bin/find: ./d27/one.txt
```

The same cell's direct run and its `--both` run hold the same 54 lines,
unbroken,
in the other two blocks of that file.

The second is the copy's chunk boundary.
The forwarder writes each read to the caller's stream as one write of up to 64 KiB,
so a read that ends inside a line lets the other stream's line land in the middle of it.
Measured:
the `--both` arm's merged file over `wide-tree` holds between 32 and 67 lines per run that neither stream wrote (`forwarded_spliced` in `readings/order-of-ten-rounds-per-tool-and-tree.txt`),
while each stream taken separately is byte-identical to the direct run's (`stdout_identical=yes`,
`stderr_identical=yes` in the same log).

### The control that must not differ

A direct run was repeated with both streams on one file,
and compared with the first.
`grep` and `find` wrote the same bytes in all ten rounds,
and so did `rg` with `--sort path --threads 1`.
`rg` as it is normally invoked did not:
in the wide tree a second direct run in the same round differed from the first at line 153 of a 200,200-line file,
and only round one's direct file matched round one's (`direct_matching_first_round=1`,
`settled=no`).
So the order counts below are made for the three settled arms,
and `rg`'s ordinary walk stays in the log as the case that shows why a settled direct run is needed at all.

### How often the forwarded file differed from the direct one

Ten rounds per cell,
settled arms,
comparing the `--both` merged file with that round's direct merged file (`readings/order-summary-by-cell.txt`):

- `rg --sort path --threads 1`,
  `small-tree`:
  30 lines,
  1 point where the two streams meet.
  Differed in 1 of 10 rounds;
  that round's first difference was line 4 and 26 positions differed,
  because its 1 meeting point broke.
- `rg --sort path --threads 1`,
  `wide-tree`:
  200,200 lines,
  2 meeting points.
  Differed in 0 of 10 rounds.
- `grep -rn`,
  `small-tree`:
  30 lines,
  10 meeting points.
  Differed in 7 of 10 rounds;
  between 3 and 9 of the 10 meeting points broke,
  between 4 and 24 positions differed,
  and the first difference stood at line 18,
  19,
  12,
  1,
  0,
  5 or 6 depending on the round.
- `grep -rn`,
  `wide-tree`:
  200,200 lines,
  89 meeting points.
  Differed in 10 of 10 rounds;
  between 21 and 60 of the 89 meeting points broke,
  between 310 and 16,147 positions differed,
  and between 32 and 67 lines per run were lines neither stream wrote.
- `find -type f`,
  `small-tree`:
  54 lines,
  10 meeting points.
  Differed in 8 of 10 rounds;
  between 2 and 8 of the 10 meeting points broke,
  between 2 and 17 positions differed,
  and up to 4 lines per run were lines neither stream wrote.
- `find -type f`,
  `wide-tree`:
  4,200 lines,
  89 meeting points.
  Differed in 10 of 10 rounds;
  between 4 and 35 of the 89 meeting points broke,
  between 10 and 1,029 positions differed,
  and up to 20 lines per run were lines neither stream wrote.

Where the tool writes its whole standard error before its standard output (the settled `rg` case),
there is little to move and the forwarded file matched in every wide-tree round.
Where the two streams meet many times (`grep`,
`find`),
the file differs in most or all rounds,
and the difference is not a tidy reordering:
lines are cut and glued.

### The shipped shape already differs, and differs differently

`--stdout-only` is the shape the crate ships:
one pipe on standard output,
standard error left to the tool.
Compared with the same direct runs over the same ten rounds (`order-shadow-shaped` lines in the log):

- `rg --sort path --threads 1`:
  0 of 10 rounds on `small-tree`,
  2 of 10 on `wide-tree`.
- `grep -rn`:
  10 of 10 on both trees;
  between 67 and 99 lines per run on `wide-tree` were lines neither stream wrote.
- `find -type f`:
  10 of 10 on both trees;
  between 44 and 90 such lines per run on `wide-tree`.
- `rg` as normally invoked:
  9 of 10 on `small-tree`,
  10 of 10 on `wide-tree`.

So the second pipe is not what introduces an order difference in a merged file.
Measured,
adding it changed the count in both directions:
`rg --sort path --threads 1` moved from 0 to 1 differing rounds on `small-tree` and from 2 to 0 on `wide-tree`,
`grep` from 10 to 7 on `small-tree` and stayed at 10 on `wide-tree`,
and `find` from 10 to 8 on `small-tree` and stayed at 10 on `wide-tree`.
What the moved lines are also differs,
because the shipped shape splices and the both-piped shape glues at a different place.

### The same thing through the built shadow

The built binary (`search-shadow` 0.2.3-alpha.3,
built from this worktree) was put in front of `rg` over a 14-file tree with two unreachable folders,
and the run's two streams were taken twice,
once to one file and once to two (`readings/issue-3474-replay-through-the-shadow.txt`):

- both streams on one file:
  612 bytes,
  14 lines,
  exit status 2.
- two files:
  standard output 516 bytes,
  standard error 96 bytes,
  exit status 2.
- the bytes add up (612 = 516 + 96),
  and 2 of the 14 merged lines are lines neither stream wrote,
  while 2 more lost the `rg: ` prefix of an error line:

```text
1  rg: ./dir07/notes.log.jsonl:the log of the run
2  ./closed02: Permission denied (os error 13)
3  rg: ./dir04/notes.log.jsonl:the log of the run
4  ./closed01: Permission denied (os error 13)
```

With the same shape over `wide-tree` (11.8 MB of standard output,
past the cap) the run stopped at the cap with status 124:
the merged file held 8,396,189 bytes,
of which 7,581 were the tool's standard error,
and the separate files held 8,388,608 bytes of standard output and 7,581 bytes of standard error (`readings/issue-3474-capped-run-through-the-shadow.txt`).
The stop line is part of those standard-error bytes and reached the merged file.

### The shipped shape after standard error got its own pipe, measured again

Added 2026-12-01T10:57:41-05:00,
after the owner's answer of the same day that standard error gets a pipe and a bound of its own.
The shipped `search-shadow` now pipes both streams and counts each by itself,
which is the shape of this page's `--both` arm,
so the order measurement was run again through the built binary.
Its driver grew one arm for that (`probes/the-driver-that-counts-order-and-times-the-arms.rs.txt`,
`--shadow <link folder>`),
and every arm of the run ran under the same `PATH=/usr/bin:/bin` and a `HOME` and `TMPDIR` of its own.
The run was made twice:
once on the branch,
whose whole log is `readings/order-of-ten-rounds-through-the-shipped-shadow-2026-12-01.txt`,
and again after `origin/main` was merged into it,
whose log is `readings/order-of-ten-rounds-through-the-shipped-shadow-final-2026-12-01.txt`
(started 2026-12-01T11:14:41-05:00,
the merged tree at `8dd1a60198`).
The two runs differ only in how many rounds a chunk boundary moved a line:
every other count is the same,
and the counts below are the second run's.
each shipped round is one `order-shipped` line,
and the figures are its `identical=`,
`stream_set_identical=`,
`spliced=` and `broken_pairs=` fields over ten rounds.

What one change of method was needed for:
the shadow gives the real tool its own name as `argv[0]`,
so its messages name the program `find` where a run by `/usr/bin/find` names `/usr/bin/find`.
The shipped arm is therefore compared with a direct run of the same tool by its own name on the same `PATH`
(`order-shipped ... against=typed-direct`),
which writes the same words.
Compared with the absolute-path direct run instead,
every one of `find`'s and `grep`'s error lines counts as a line neither stream wrote,
which is a fact about the program's name and not about the copy.

Under both caps:

- `rg --no-config --sort path --threads 1 needle .` on `small-tree`:
  the merged file was identical to the direct run's in 10 of 10 rounds.
- `grep -rn needle .` on `small-tree`:
  10 of 10.
- `find -type f` on `small-tree`:
  8 of 10,
  with the same 54 lines every round and up to 41 positions and 10 meeting points moved,
  because one path and one error line meet several times in that tree.
- `find -type f` on `wide-tree` (4,000 paths and 200 refused folders,
  87,200 bytes):
  7 of 10 rounds identical,
  9 of 10 with the same set of lines,
  0 to 2 lines per run that neither stream wrote,
  and up to 486 positions and 11 meeting points moved in the other rounds,
  which is the copy's chunk boundary cutting a line.
- `rg` as it is normally invoked on `small-tree`:
  8 of 10 rounds and 9 of 10 with the same line set,
  0 to 2 lines neither stream wrote,
  which is `rg`'s own walk varying in the same rounds (this page's "The control that must not differ").

Over a cap,
the two runs are no longer the same amount of material,
so a line-by-line comparison says only what the cut left:

- `rg --sort path --threads 1` on `wide-tree`:
  the direct run ended `2` with 10,216,400 bytes;
  the shipped run ended `124` with 8,389,544 bytes,
  1 line neither stream wrote (the stop line),
  and 2 meeting points broken,
  in 10 of 10 rounds.
- `grep -rn needle .` on `wide-tree`:
  the direct run ended `2` with 10,770,800 bytes;
  the shipped run ended `124` with 8,394,710 bytes,
  1 line neither stream wrote,
  and 21 to 27 meeting points broken,
  in 10 of 10 rounds.
- `find -type f` on `wide-tree` ends `1` in both shapes and never reaches either cap,
  so it is the under-the-cap row above.

So the shipped shape still differs from a caller's own merge,
and the difference is the one this page's `--both` arm measured:
a line cut at the copy's 64 KiB chunk boundary and glued to a line of the other stream,
at 0 to 2 such lines per run on the cells under both caps and 29 to 67 on `rg`'s ordinary wide walk,
which is a walk that varies on its own.
That is fewer than the forwarder's `--both` arm moved on the same trees,
by a mechanism this run did not instrument:
the shipped copy waits on both pipes in one thread and steps them in a fixed order,
while the probe's `--both` arm copies standard error on a thread of its own beside the copy of standard output
(`probes/a-throwaway-forwarder-that-pipes-both-streams.rs.txt`,
`thread::spawn`).
Which of the two orders is easier to read was not put to a person and is not measured.
What the cap adds is the stop line itself,
which is one line in the merged file and is written there by the shadow.

## The positive control

A probe that cannot show a difference shows nothing,
so each cell also ran two arms that must differ:
one holds standard output until the tool has ended,
one holds standard error.

In every cell at least one of the two differed from the direct run (`order-positive-control` lines in the log):

- `rg --sort path --threads 1`,
  `small-tree`:
  `--hold-stdout` was identical,
  because that tool writes its whole standard error first and its whole standard output after,
  so holding standard output moves nothing.
  `--hold-stderr` differed at line 0,
  over 30 positions.
- Every other cell:
  both arms differed.
  `--hold-stdout` differs at line 0 or 1 where the streams meet early;
  `--hold-stderr` differs where the tool writes standard output first (`rg-sorted`,
  `wide-tree`:
  first difference at line 199,983,
  217 positions).

So the apparatus can report a difference on this material,
including in the one cell whose tool order hides one of the two controls.

## Fact two: what a second pipe and its copy cost

Four arms,
five rounds,
interleaved with a rotating start so no arm always runs first or last (`readings/cost-of-four-arms-over-five-rounds.txt`):

- `direct`:
  the tool alone,
  both streams on one file.
- `today`:
  the forwarder in `--stdout-only`,
  one pipe on standard output,
  standard error inherited.
- `today-again`:
  the same arm again,
  which gives the noise floor.
- `both`:
  the forwarder in `--both`,
  a pipe on each stream.

Each round's ratio pairs that round's two arms,
so a change in the host's load moves both.
Ratios are minimum,
median and maximum over the five rounds;
the arms' own spans are in the `cost-span` lines of the same log.

### Answers and refusals, with a file as the caller's stream

- `rg --sort path --threads 1` over `wide-tree`,
  10,216,400 bytes:
  `both/direct` 0.752 to 0.814,
  `both/today` 0.872 to 0.895,
  `today/direct` 0.841 to 0.916,
  noise floor `today/today-again` 0.922 to 1.021.
- `grep -rn` over `wide-tree`,
  10,772,600 bytes:
  `both/direct` 0.845 to 0.911,
  `both/today` 0.837 to 0.967,
  noise floor 0.618 to 1.045.
- `find -type f` over `wide-tree`,
  89,800 bytes:
  `both/today` 0.518 to 0.853 against a noise floor of 0.684 to 1.150.
  This cell cannot separate the arms from the noise,
  and is reported as such.
- `rg --sort path --threads 1` over `refused-tree`,
  156,000 bytes of standard error and nothing on standard output:
  `both/direct` 0.280 to 0.300,
  `both/today` 0.265 to 0.298,
  `today/direct` 0.984 to 1.073,
  noise floor 0.989 to 1.085.
- `grep` over `refused-tree`,
  82,000 bytes:
  `both/today` 0.303 to 0.391.
- `find` over `refused-tree`,
  94,000 bytes:
  `both/today` 0.285 to 0.364.

### The flood the question is about

`rg --no-config --trace nosuchneedlepattern doc/planning` writes 3,143,622 bytes of standard error over 4,296 files and nothing on standard output:

- `rg --sort path --threads 1`:
  `both/direct` 0.144 to 0.177,
  `both/today` 0.149 to 0.185,
  noise floor 0.952 to 1.127,
  and the direct arm itself took 1,136 to 1,230 ms.
- `rg` as normally invoked:
  `both/today` 0.156 to 0.183,
  the direct arm 1,110 to 1,219 ms.

### Why a piped arm can be faster, and where the copy's cost shows

A ratio below 1 with a file as the caller's stream is not a measurement error.
Writing 2,000 error lines straight to a file costs more than writing the same bytes through a pipe:
a read from a pipe returns many messages' bytes at once,
so the forwarder writes them in one call,
while the tool writes a file in small pieces.
That explanation is arithmetic over the two measured times below and the tools' own message lengths,
not a system-call trace.
Two controls separate it from the copy's own cost,
five rounds each,
with both destinations `/dev/null` so no file's write cost is in the number (`readings/refusal-batching-control-two-destinations.txt`,
`readings/cost-of-rg-trace-with-both-destinations-dev-null.txt`):

- 2,000 refused directories,
  `find -type f`,
  94,000 bytes:
  `direct` to `/dev/null` 12.1 to 20.2 ms,
  `both` to `/dev/null` 14.2 to 16.8 ms;
  `direct` to a file 39.5 to 47.2 ms,
  `both` to a file 13.6 to 31.5 ms.
- 3,143,622 bytes of trace,
  `rg`:
  `direct` to `/dev/null` 149 to 175 ms,
  `both` to `/dev/null` 195 to 222 ms,
  a per-round ratio of 1.11 to 1.49 (median 1.27).

So the copy itself costs about 13 ms per 3.1 MB of standard error (arithmetic on that pair),
and with a file as the caller's stream the same pipe saves more than the copy costs,
because it batches the tool's small writes.
A caller whose destination is `/dev/null` or a terminal pays the copy and nothing else.

## Fact three: bytes of standard error per refused directory

Measured by running each tool over trees of mode-000 folders and counting the bytes and lines of standard error (`readings/standard-error-bytes-per-refused-directory.txt`,
`readings/standard-error-bytes-of-rg-over-a-wide-tree.txt`,
`readings/three-invocation-shapes.txt`,
`readings/three-invocation-shapes-long-names.txt`).

One refused directory is one line of standard error,
for all three tools:

- `find -type f`:
  47 bytes per refused directory when the program is named by its absolute path
  (`/usr/bin/find: ‘./0626’: Permission denied`,
  42 bytes plus the folder name),
  and 38 when it is typed and found on `PATH` (`find: ‘./0626’: Permission denied`).
- `grep -rn needle .`:
  41 bytes by absolute path,
  32 typed (`grep: ./0626: Permission denied`,
  28 bytes plus the folder name).
- `rg --no-config needle .`:
  78 bytes either way,
  because `rg` names itself rather than the path it was started from
  (`rg: ./0626: IO error for operation on ./0626: Permission denied (os error 13)`,
  70 bytes plus the folder name twice).

Three invocation shapes were run over the same tree,
64 refused folders with 4-digit names:

- typed,
  found on `PATH` through links to `/usr/bin`:
  `find` 38,
  `grep` 32,
  `rg` 78 bytes.
- `/usr/bin/<tool>`,
  the absolute path:
  `find` 47,
  `grep` 41,
  `rg` 78 bytes.
- the same names through the built shadow:
  `find` 38,
  `grep` 32,
  `rg` 78 bytes,
  which is the typed shape,
  because the shadow gives the real tool its own name as `argv[0]`
  (`package/search-shadow/cli/src/shadow_identity/vetted_program.rs`,
  "Every start is given the tool's own name as `argv[0]`").

The folder's name is in the line,
and `rg` puts it in twice:
with 60-character folder names the same tree gave `find` 94 typed and 103 by absolute path,
`grep` 88 and 97,
and `rg` 190 both ways,
which is 56 bytes more than the 4-digit tree for `find` and `grep` and 112 more for `rg`.

At those counts a bound of 8,388,608 bytes is passed by:

- 220,752 refused folders for `find` and 262,144 for `grep` at 38 and 32 bytes,
  178,481 and 204,600 at 47 and 41 bytes,
  and 89,240 and 95,325 at the 60-digit names' 94 and 88.
- 107,546 for `rg` with 4-digit names and 44,150 with 60-digit names.

A flood of refusals therefore needs a tree of more than a hundred thousand unreadable folders for `find` and
`grep` at the 4-digit names' 38 and 32 bytes,
and 44,150 of them for `rg` at the 60-character names' 190 bytes,
which is the fewest of the counts above.
Corrected 2026-12-01:
this sentence said "more than a hundred thousand" for every tool,
which its own counts two lines above contradict for `rg` with long names.

The other flood is a flag:

- `rg --no-config` over `doc/planning` (4,296 files),
  pattern matching nothing:
  0 bytes,
  0 lines.
- `--debug`:
  10,040 bytes,
  43 lines,
  2.3 bytes per file.
- `--trace`:
  3,143,622 bytes,
  17,230 lines,
  731.8 bytes per file.

## Fact four: issue 3474's output file and the tool's standard error

Issue 3474 says what filled the file and by how much,
and says nothing about the two streams:

> The command's output file reached 13,328,044,032 bytes in the session's task folder under `/tmp`
> (a 16 GB tmpfs),
> held it near 80 percent full,
> and another session's Bash output failed with
> `EDQUOT` until the file was deleted.

The command it names is:

```sh
find /var/home/user/temp/agent -maxdepth 5 -path /var/home/user/temp/agent/module-test-logs -prune -o -name '*.log.jsonl' -newermt '2026-10-31T19:15:08Z' -print 2>&1 | rg --invert-match 'Permission denied' .
```

In that command `find`'s standard error goes into the pipe,
which `rg` never reads because a search path is named,
so the only standard error that could reach the file is `rg`'s own.

No record says how that file was fed.
Searching `doc/` and `package/` finds issue 3474 named in this package's README,
in its source,
and in the issue tracker,
and in none of them a statement of which harness wrote the file or whether the harness sent the tool's standard error into it.
The answer to the fourth question is therefore **not known for that run**.
What the parts measure is this:

- The harness that runs on this workstation today merges the two streams into one file.
  Source:
  `@earendil-works/pi-coding-agent` 1.7.0,
  `dist/core/tools/bash.js` lines 114 and 115 hand both `child.stdout` and `child.stderr` data to one handler,
  which appends to one `OutputAccumulator`,
  and `dist/core/tools/output-accumulator.js` line 44 writes every chunk of that accumulator into one temp file once the output passes its bound.
  A file fed that way does receive the tool's standard error.
- The shipped shadow passes the tool's standard error to the caller unchanged.
  Measured:
  an uncapped run's standard-error file was byte-identical to the direct tool's (`shadow_stderr_equals_direct_stderr=yes` in `readings/issue-3474-capped-run-through-the-shadow.txt`).
  A harness that merges both streams into one file therefore merges the tool's standard error into it,
  and one that keeps them apart does not.
- If the file did receive both,
  standard error was a small share of it.
  In the replay above the merged file held 7,581 bytes of standard error against 8,388,608 bytes of standard output,
  0.090 percent of the file's bytes (arithmetic on the counted bytes).
  The incident's own split is not recorded and cannot be recovered from the issue.
- In the incident's shape a merged file is not a faithful merge:
  the replay through the built shadow had 2 lines of its 14 that neither stream wrote.
  A line count of such a file is not a count of lines either stream wrote.

## What this means for the question, and what it does not

The gate read the decision doc's section names,
a second pass by a reader of the session's own vendor and never an independent review,
ranked the options and put "C now,
A after the order is measured" within reach,
and gave C one advantage:
"When a caller sends both streams to one file,
their lines appear in exactly the order the tool wrote them."
That draft is kept in a scratch folder that expires,
so these two sentences are quoted here as the draft's own words,
and the findings beside them are the ones a reader can check.
That advantage is not what ships.
The shipped cap already puts standard output on a pipe,
and a capped run's merged file,
measured,
holds lines in the reader's order,
some of them spliced (`readings/issue-3474-replay-through-the-shadow.txt`).

Adding the second pipe does not create the order difference and does not remove it:
measured,
it changed the count in both directions and cut or glued a different set of lines.
Which of the two merged files is easier to read was not put to a person and is not measured.

On cost,
with a file as the caller's stream,
the both-piped shape took 0.87 to 0.97 of today's shape over the 10 MB answer cells,
0.27 to 0.39 over the refusal cells and 0.15 to 0.19 over the 3.1 MB trace;
with `/dev/null` as both destinations,
the same copy cost 1.11 to 1.49 times the direct run at 3.1 MB.

On volume,
a standard-error flood needs an explicit `--trace`,
at 731.8 bytes per file measured,
or a tree of more than a hundred thousand unreadable folders.

Nothing here ranks the three options,
sizes a bound,
or answers the owner's question.
The question itself,
with these four facts in place of the unmeasured lines,
is the session's to write.

## What stays unmeasured

- The other fourteen shadowed names (`fd`,
  `bfs`,
  `tree`,
  `du`,
  `ncdu`,
  `tokei`,
  `cloc`,
  and the grep family's `ugrep`,
  `ug`,
  `ag` and `ack`).
  None of them was run.
- Any corpus other than the four fixture trees and `doc/planning`.
  The counts belong to those shapes;
  a tree whose files are larger,
  or whose folders are readable,
  moves them.
- The kernel's own count of writes.
  The batching explanation is arithmetic over measured times and the tools' own message lengths,
  not a system-call trace.
- The copy's CPU time,
  its memory,
  and the cost under a slow or remote destination.
  Every file here is on this machine's home pool,
  and only wall-clock time was taken.
- A cap's byte counter.
  The forwarder has none,
  so a capped forwarder's cost is the measured copy plus an addition in memory that was not measured;
  the shipped shape's copy now carries that counter and a wait on both pipes,
  and the order measurement of 2026-12-01 reran the order through it without timing it,
  so its cost against the probe is still not measured.
- The order a terminal sees,
  and the order a harness sees when it reads both pipes itself and merges them in its own process.
  Both differ from a file both streams are sent to.
- The incident's own output file:
  it was deleted,
  and no record of its contents survives.
- Whether a person prefers one merged file's order.
  Nothing was put to a reader.

## Where each reading is

- `readings/order-of-ten-rounds-per-tool-and-tree.txt`:
  the whole order log,
  8 cells,
  10 rounds each,
  with the baseline,
  content and control lines.
- `readings/order-summary-by-cell.txt`:
  the same log reduced to one line per cell.
- `readings/find-small-tree-merged-file-three-ways.txt`:
  one cell's merged file from the direct run,
  the `--both` run and the `--stdout-only` run.
- `readings/cost-of-four-arms-over-five-rounds.txt`:
  the whole cost log,
  10 cells,
  four arms,
  five rounds,
  with ratio and span lines.
- `readings/refusal-batching-control-two-destinations.txt`:
  the two-destination control over 2,000 refused directories.
- `readings/cost-of-rg-trace-with-both-destinations-dev-null.txt`:
  the two-destination control over 3.1 MB of trace.
- `readings/standard-error-bytes-per-refused-directory.txt`:
  the volume runs,
  with one line of each tool quoted.
- `readings/standard-error-bytes-of-rg-over-a-wide-tree.txt`:
  `rg`'s bytes flag by flag over `doc/planning`.
- `readings/three-invocation-shapes.txt` and `readings/three-invocation-shapes-long-names.txt`:
  the same 64-folder tree run with typed names,
  with absolute paths and through the built shadow.
- `readings/the-tool-name-in-an-error-line-three-shapes.txt`:
  one error line of each shape,
  and its bytes.
- `readings/issue-3474-replay-through-the-shadow.txt`:
  the built shadow,
  two files and one,
  on a 14-file tree.
- `readings/issue-3474-capped-run-through-the-shadow.txt`:
  the built shadow over the 11.8 MB tree,
  stopped at the cap,
  both files and one.
- `readings/issue-3474-shape-refused-by-the-shadow.txt`:
  the incident's own command shape,
  refused by the built shadow and run by the real `rg`.
- `readings/order-of-ten-rounds-through-the-shipped-shadow-2026-12-01.txt` and
  `readings/order-of-ten-rounds-through-the-shipped-shadow-final-2026-12-01.txt`:
  the order measurement run again after standard error got its pipe,
  8 cells,
  10 rounds,
  with the shipped arm's `order-shipped` lines,
  the typed direct arm it is compared with,
  and the forwarder's arms beside them;
  the second is the same measurement after `origin/main` was merged.
- `readings/status-of-the-shipped-and-typed-arms-per-cell-2026-12-01.txt`:
  what each cell's shipped arm and typed direct arm ended with,
  and the bytes of each merged file.

Each reading is a raw capture of a command's output.
Its first line,
where it has one,
is the wrapping scope's own message naming the unit it ran in.

## What was built, run and checked

Built:
`rustc --edition 2021 -O` for the two probes,
and `mise run //package/search-shadow/cli:build` for the shadow the replay used.
Run:
the order measurement (8 cells,
10 rounds,
280 runs of the tools),
the cost measurement (10 cells,
4 arms,
5 rounds,
200 runs),
the two destination controls (30 runs),
the volume runs (12) and the issue 3474 runs (11).
Checked:
the direct arm's own repeat,
both positive controls,
and the two-file content equality in every order cell.
Run also:
`mise run //package/search-shadow/cli:lint`,
`:lint:clippy` and `:test`,
the last reporting 238 tests run and 238 passed with 0 skipped.
Run again on 2026-12-01T10:57:41-05:00,
after standard error got a pipe and a bound of its own:
the order measurement through the built shadow (8 cells,
10 rounds,
and one arm for the shipped shape and one for the typed direct run in each round).
Checked in that run:
the content equality of each stream in every cell,
the two positive controls,
and the direct arm's own repeat.
Not run:
the cost measurement again,
so what the shipped shape costs over the probe's `--both` arm,
whose counter and wait it adds,
is not measured;
the package's container check,
which builds a `podman` image,
and any release step.

Unapproved and non-final;
the owner declares completion.
