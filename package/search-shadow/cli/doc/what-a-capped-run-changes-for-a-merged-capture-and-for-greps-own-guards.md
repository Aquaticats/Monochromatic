# What a capped run changes for a merged capture and for grep's own guards

Unapproved and non-final:
the owner declares completion.
Written by the round that measured it on 2026-12-01,
from runs of the built `search-shadow` 0.2.3-alpha.4,
and every count below was printed by a command this file gives.

These runs reproduce findings M5 and M7 of the second-pass read of this version,
`doc/second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md`.
That read reasoned both of them and ran nothing;
its numbers were the crate's earlier measurement of a throwaway forwarder,
and its M7 was not reproduced at all.
The README's "What the cap is not" list now carries what these runs showed.

## What was run

The binary was built from this worktree by `mise run //package/search-shadow/cli:build`,
and it answered its own version line:

```text
search-shadow 0.2.3-alpha.4, a shadow of rg, grep, egrep, fgrep, ugrep, ug, ag, ack, find, fd, fdfind, bfs, tree, du, ncdu, tokei, cloc
```

Every arm ran in a folder of its own under the round's scratch folder,
with a `HOME`,
a `TMPDIR` and an `XDG_RUNTIME_DIR` of its own,
and with one of two `PATH` values:

- direct:
  `/usr/local/bin:/usr/bin:/bin`,
  which holds no shadow;
- through the shadow:
  the same,
  with one folder of links to the built binary in front of it.

The tools were typed by their words (`grep`,
`find`),
never by their paths,
so the two arms differ in the `PATH` alone.
The machine's `/usr/bin/grep` is GNU grep 3.12 and `/usr/bin/find` is findutils 4.11.0.

## Case one: both streams into one file

The tree:
ten folders of eight files,
each file holding sixty lines that match `needle`,
and one directory nothing may read beside them,
so the tool prints an error line while it prints result lines.

Each round built that tree twice,
once per arm,
ran the arm in its own copy,
and kept the one file:

```sh
grep -rn needle fixture > merged.txt 2>&1     # and, in its own round,
find fixture -type f > merged.txt 2>&1
```

A line of the merged file was counted as the tool's own when it was one of the lines the tool's two streams
write for that tree,
which the tree's own numbers give:
4,800 matching lines and 10 error lines for `grep`,
80 paths and 10 error lines for `find`.
The error lines are `grep: fixture/folderN/closed: Permission denied` and
`find: 'fixture/folderN/closed': Permission denied`,
both read from the direct arm's own file.

Ten rounds,
alternating which arm ran first:

- `grep -rn needle fixture > merged.txt 2>&1`,
  direct:
  the file was the tool's own lines in 10 of 10 rounds,
  0 lines belonged to neither stream.
- the same through the shadow:
  10 of 10 rounds differed,
  with 13 to 21 lines belonging to neither stream in files of 4,807 to 4,810 lines
  (the direct run's file held 4,810),
  0 to 2 lines that were an error line's prefix glued to a result line,
  and 0 to 3 lines that were the half of an error line the splice left behind.
- `find fixture -type f > merged.txt 2>&1`,
  direct:
  10 of 10 rounds were the tool's own lines.
- the same through the shadow:
  10 of 10 rounds differed,
  with 8 to 10 of the 90 lines glued and 8 to 10 more the half of an error line.

The lines that belong to neither stream are where an error line's two writes met a result line:

```text
fixture/folder3/closedfixture/folder3/file1.txt:25:needle 025: Permission denied in folder3 file1
grep: fixture/foldfixture/folder3/closeder3/file2.txt:37:needle 037 in folder3 file2
: Permission denied
```

and for `find`,
whose error line the kernel splits the same way:

```text
find: fixture/folder3/file7.txt
'fixture/folder3/closed': Permission denied
```

So the two direct arms are the control this apparatus needed:
it reports a clean file when the file is clean.

## Case two: what a pipe takes away from GNU grep

### The file that is also the output

Each arm got its own copy of a tree of four files of two hundred matching lines,
whose whole answer is far under the cap:

```sh
cd TREE && grep -rn needle . > results.txt
```

Ten rounds,
alternating which arm ran first:

- direct:
  status 2 in 10 of 10 rounds,
  the file 29,168 bytes in 10 of 10,
  and standard error `grep: ./results.txt: input file is also the output` in 10 of 10.
- through the shadow:
  status 124 with the cap's stop line in 7 of 10 rounds,
  the file 8,388,608 bytes in those rounds,
  and status 0 in the other 3,
  with a file of 35,167,
  35,209 and 558,699 bytes.

The capped rounds show the tool reading what the cap was writing:

```text
./d.txt:1:needle in the guard tree
...
./results.txt:24497:./results.txt:23697:./results.txt:22897:...:./results.txt:497:./b.txt:97:needle in the guard tree
```

The three rounds that ended under the cap are the other half of the same race:
the tool reached the end of the growing file before the copy caught up,
so it stopped with a file larger than the answer and no line from the shadow.
Which of the two happens is a race between the tool's read and the shadow's copy,
which is why the count is the measurement and one round is not.

### The output nothing reads

A tree of one 11,000,000-byte file whose every line matches `needle`,
so the whole answer is past the cap and the answer to a file is not:

```sh
grep -rn needle quiet-tree > /dev/null
```

- direct:
  status 0.
- through the shadow:
  status 124,
  and the cap's stop line on standard error:

  ```text
  search-shadow: stopped `grep -rn needle quiet-tree` after 8388608 bytes of output (the shadow's output cap, named `limit=output-cap`, exit status 124). Everything the real tool printed past that cap was dropped, so the output above is only its beginning, and its last line may be cut. To read less, narrow the request: a narrower path, and whatever that tool's own `--help` offers: `--include=GLOB` searches fewer files, `-m/--max-count=NUM` stops after NUM selected lines in each file, and `-l/--files-with-matches` prints one path per matching file. To read all of it, run the real tool itself, whose path is /usr/bin/grep; count the whole answer first, as `/usr/bin/grep ... | wc --bytes`, and send it to a file only if there is room for that many bytes, because the run this cap answers filled a 16 GiB disk. An output a terminal shows is never capped.
  ```

Both arms ran once more with `strace --trace=read` in front of the tool,
which counts what each process asked the kernel to read:

- direct:
  103,104 bytes.
- through the shadow:
  14,199,188 bytes.

The statuses are the same without `strace`,
which was run to be sure the count was not the tracing's.

GNU grep reads its own standard output with `fstat` and turns on `done_on_match` when it is `/dev/null`,
which is why the direct run stopped in each file at its first match
and the capped run read every file to its end and copied every match.
The source is `src/grep.c` of GNU grep,
which the earlier read fetched;
what this round measured is the effect,
not the source.

## What this does not show

- `rg`,
  `fd`,
  `bfs` and the rest:
  not run.
  The earlier read did not read ripgrep's source for either guard,
  and this round did not either.
- Why `find`'s error line is split where it is:
  the tools' own write calls were not traced.
  What is measured is the merged file's lines.
- A tree larger than these:
  4,810 and 90 lines,
  and one 11,000,000-byte file.
  The counts move with the number of error lines a tree has,
  which is what a splice needs.
- The host's load:
  the arms alternated one round at a time,
  and no timing is stated here,
  so nothing here depends on how busy the machine was.
