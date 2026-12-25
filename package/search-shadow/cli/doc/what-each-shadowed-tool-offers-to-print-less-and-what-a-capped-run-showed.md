# What each shadowed tool offers to print less, and what a capped run of it showed

Unapproved and non-final:
the owner declares completion.

The stopped line a capped run prints names one sentence per tool on how to make
that tool print less
(`src/output_cap/ways_to_read_less.rs`).
This file is that table's backing,
in two kinds:

- for every shadowed name a capped run can stop,
  the lines of the tool's own `--help` the sentence was read from,
  quoted as printed,
  beside the version that printed them;
- for the four whole-tree readers,
  `du`,
  `tree`,
  `tokei` and `cloc`,
  what a run of the real tool under the shadow's cap printed,
  and what each option the row names took off that answer.

`ncdu` has no row and no section of that first kind here:
the cap never stops a run of it,
so the stopped line never asks the table for its sentence
(`src/output_cap/what_the_cap_applies_to.rs`).
What that tool offers to print less is measured in its own section below,
as the evidence the exemption rests on.

The quotations were taken from a run of the real tool on 2026-11-30,
between 20:59 and 21:25 -05:00,
in a folder of the round's own.
A script checked after the file was written,
that each one still appears in the capture it names.
Two kinds of capture stand behind the quotations:

- the tools this host has,
  run by absolute path:
  `/usr/bin/rg`,
  `/usr/bin/grep`,
  `/usr/bin/egrep`,
  `/usr/bin/fgrep`,
  `/usr/bin/find`,
  `/usr/bin/fd`,
  and `/usr/bin/du`;
- the tools this host lacks,
  run inside the image `localhost/monochromatic/search-shadow-test:latest`
  (image id `bd3c4f01ed21d09d1fac795894a1ea1bb35abca9eba3b77270b8c8159fc4449e`),
  which the package's own `Containerfile` builds.
  The image needs no network at run time,
  so each run was `podman run --rm --network=none` with `--cpus 2`,
  `--memory 2g`,
  `--pids-limit 256` and `--blkio-weight 10`.

## What a capped run of the four whole-tree readers showed

Measured 2026-12-01T09:41:24Z,
beside commit `359f330de5`,
with `tests/ways_to_read_less_measured/measure_the_ways_to_read_less.ts`
and the fixture `tests/ways_to_read_less_measured/make_the_deep_forest_fixture.ts` builds:
ten chains of 900 folders,
each chain ending in a `vendor` folder of 330 Rust files and a `kept` folder of 110 Python files,
9,030 folders and 4,400 files.
The numbers are the table `tests/ways_to_read_less_measured/table.json`,
which the test `src/output_cap/ways_to_read_less_measured_tests.rs` reads.

Each run went through a `search-shadow` link named for the tool,
so its standard output was a pipe and the cap was on.
The cap is 8,388,608 bytes and a run it stops ends with status 124.
The three tools this workstation does not have ran in a container of the round's own,
started from that image with the round's `search-shadow` copied in,
and `du` ran from `/usr/bin/du` (GNU coreutils 9.12) on this workstation.

What the four runs printed before the cap cut them:

- `du <forest>` printed 13,617,413 bytes,
  and the cap passed on 8,388,608 of them;
- `tree <forest>` printed 33,046,996 bytes,
  and the cap passed on 8,388,608;
- `tokei --output json --files <forest>` printed 26,158,303 bytes,
  and the cap passed on 8,388,608;
- `cloc --by-file <forest>` printed 13,037,428 bytes,
  and the cap passed on 8,388,608.

Ubuntu 26.04's `du` is the uutils one,
so `du` was measured a second time,
on 2026-12-24,
with the same script and fixture:
`du (uutils coreutils) 0.10.0`,
`coreutils` 0.10.0 from crates.io with the feature `du`,
bound over `/usr/bin/du` in a private mount namespace on this workstation.
`du <forest>` printed 13,192,956 bytes,
the cap passed on 8,388,608 of them and the run ended with status 124;
`--max-depth=2` printed 2,296 bytes and `--summarize` 106.
The fixture stood in another folder than in the first run,
so the two byte counts of `du` are not comparable.

`tokei` is the one of the four whose table output cannot reach the cap:
its rows are 80 characters wide whatever the path,
so `tokei --files` printed 358,432 bytes on this fixture.
The capped `tokei` run is the machine format `--output json --files`,
which prints each file's whole path.
The version that printed both lines above is `tokei 15.0.0 compiled with serialization support: json, cbor, yaml`.

A capped `tokei` run also ends with a line of its own after the shadow's,
`thread 'main' panicked at library/std/src/io/stdio.rs:1166:9`
with `failed printing to stdout: Broken pipe (os error 32)`,
because the tool writes again after the cap has closed its pipe.
Standard error is capped on its own since `0.2.3-alpha.5`,
at 8,388,608 bytes,
and both pipes close once either stream passes that cap,
so a line a tool writes on standard error after that closure is not passed on.
The line above is what a run of `0.2.3-alpha.4` and earlier left in the file.
Measured on 2026-12-06,
a stand-in writing 9 MiB to standard output and then one line to standard error
left that line at `0.2.3-alpha.4` and dropped it at `0.2.3-alpha.5`,
three runs of each arm.
A stand-in writing 9 MiB to standard error alone was stopped there too,
at 8,388,608 bytes with status 124 at `0.2.3-alpha.5`,
while `0.2.3-alpha.4` passed all 9,437,184 bytes with status 0.

## `rg`

`/usr/bin/rg --version` printed `ripgrep 16.0.0`.

```text
    -m NUM, --max-count=NUM
        Limit the number of matching lines per file searched to NUM.
```

```text
    -l, --files-with-matches
        Print only the paths with at least one match and suppress match
        contents.
```

The row also names `-M/--max-columns NUM`,
whose help says ripgrep replaces a line longer than that with a message,
and `-g/--glob GLOB`.

## `grep`

`/usr/bin/grep --version` printed `grep (GNU grep) 3.12-modified`.

```text
  -m, --max-count=NUM       stop after NUM selected lines
```

```text
  -l, --files-with-matches  print only names of FILEs with selected lines
```

```text
      --include=GLOB        search only files that match GLOB (a file pattern)
```

The help says `stop after NUM selected lines` and not `per file`.
That it counts per file was measured instead,
with two files that each hold three matching lines,
at 2026-11-30T21:08:31-05:00:

```text
$ grep -m1 m f1.txt f2.txt
f1.txt:m
f2.txt:m
```

## `egrep` and `fgrep`

`/usr/bin/egrep --version` printed the warning `egrep: warning: egrep is obsolescent; using grep -E`,
and then `grep (GNU grep) 3.12-modified`.
`/usr/bin/fgrep --version` printed the same warning with `using grep -F`.
They are the scripts GNU installs in place of two removed programs,
so every option in `grep`'s help is theirs.
The crate's README says the same in section "`egrep` and `fgrep` are scripts that run `grep`".

## `ugrep` and `ug`

`ugrep --version` printed
`ugrep 7.8.5 x86_64-pc-linux-gnu +avx512; -P:pcre2jit; -z:zlib,bzip2,lzma,lz4,zstd,brotli,7z,tar/pax/cpio/zip`.
`ug --help` is that same text byte for byte.

```text
    -m [MIN,][MAX], --min-count=MIN, --max-count=MAX
            Require MIN matches, stop reading input upon MAX matches.  Output
            MIN to MAX matches.  For example, -m1 outputs the first match and
            -cm1, (with a comma) counts nonzero matches.  When -u or --ungroup
            is specified, each individual match counts.  See also option -K.
```

```text
    --max-files=NUM
            Restrict the number of files matched to NUM.  Note that --sort or
            -J1 may be specified to produce replicable results.  If --sort is
            specified, then the number of threads spawned is limited to NUM.
```

`-m1` over two files that each hold three matching lines printed one line from each,
`f1.txt:m` and `f2.txt:m`.
So the option's own `stop reading input upon MAX matches` is per file,
and the bound on the whole output is `--max-files`.

## `ag`

`ag --version` printed `ag version 2.2.0-255-g7b571a8+`.

```text
  -m --max-count NUM      Skip the rest of a file after NUM matches (Default: 10,000)
```

`-m1` over the same two files printed `f1.txt:1:m` and `f2.txt:1:m`,
beside one `ERR: Too many matches in f1.txt. Skipping the rest of this file.` line for each.
So this limit is per file too.

## `ack`

`ack --version` printed `ack v3.10.0 (standard build)`.

```text
  -m, --max-count=NUM           Stop searching in each file after NUM matches
  -1                            Stop searching after one match of any kind
```

`ack -1 m f1.txt f2.txt` printed `f1.txt:1:m` and nothing from `f2.txt`.
So `-1` is the one option in this table that stops the whole run.

## `find`

`/usr/bin/find --version` printed `find (GNU findutils) 4.11.0-modified`.
Its help lists its options,
tests and actions without describing them,
so the quotations are the lines that name them:

```text
Normal options (always true, specified before other expressions):
      -depth -files0-from FILE -maxdepth LEVELS -mindepth LEVELS
```

```text
Tests (N can be +N or -N or N):
```

```text
Actions:
      -delete -print0 -printf FORMAT -fprintf FILE FORMAT -print 
      -fprint0 FILE -fprint FILE -ls -fls FILE -prune -quit
```

`-quit` is the option that ends the run at the first match.
`-maxdepth` bounds how deep the walk goes and not how many paths it prints at
that depth.

## `fd` and `fdfind`

`/usr/bin/fd --version` printed `fd 10.5.2`.
`fdfind` is Debian's name for the same program and is absent here,
which the package's `Containerfile` says it expects to stay unlinked.
The row names the same options,
read from `fd`'s help.

```text
  -d, --max-depth <depth>
          Limit the directory traversal to a given depth. By default, there is no limit on the
          search depth.
```

```text
      --max-results <count>
          Limit the number of search results to 'count' and quit immediately.
```

## `bfs`

`bfs --version` printed `bfs 4.1.7`.

```text
  -maxdepth N
  -mindepth N
      Ignore files deeper/shallower than N
```

```text
  -limit N
      Quit after this action is evaluated N times
```

Measured in that image at 2026-11-30T21:25:13-05:00,
on a folder of nine files at its top and nine more one level down:
`bfs /t -name '*.txt' -print -limit 3` printed three paths and ended 0,
and `bfs /t -maxdepth 1 -name '*.txt' | wc --lines` printed `9` where the same
command without `-maxdepth` printed `18`.
So `-limit` bounds what is printed,
and `-maxdepth` bounds what is walked.

## `tree`

`tree --version` printed
`tree v2.3.2 (c) 1996 - 2026 by Steve Baker, Thomas Moore, Francesc Rocher, Florian Sesser, Kyosuke Tokoro`.

```text
  -L level      Descend only level directories deep.
```

```text
  --filelimit # Do not descend dirs with more than # files in them.
```

What the capped run showed,
on the fixture above:

- `tree -L 2 <forest>` printed 221 bytes of the 33,046,996-byte answer.
- `tree --filelimit 3 <forest>` printed 87 bytes,
  and the three lines it printed name what stopped the walk:

  ```text
  /fixture/forest  [10 entries exceeds filelimit, not opening dir]

  1 directory, 0 files
  ```

So `--filelimit N` is not a filter over the walk.
It stops at the first folder between the command line and the rest,
where that folder holds more than N entries,
it counts entries rather than files
(the top folder of that fixture holds ten folders and no files),
and answers the command line and the folders above it.
Only a depth that keeps such a folder out of the walk lets the rest through,
which is what the row now says.
The help text says "files";
the tool's own notice says "entries",
and the run says the notice is right.
The row now reads:

```text
`-L LEVEL` descends fewer levels, and `--filelimit N` stops at a folder holding more than N entries, which only a depth that leaves that folder out of the walk keeps from being the first one
```

## `du`

`/usr/bin/du --version` printed `du (GNU coreutils) 9.12`.
Each line of its help starts with the option's name wrapped in a hyperlink escape,
so the quotations are the description lines and the option names are named here in backticks:
`-d, --max-depth=N` is the first,

```text
         print the total for a directory (or file, with --all)
         only if it is N or fewer levels below the command
         line argument;  --max-depth=0 is the same as --summarize
```

and `-s, --summarize` is the second:

```text
         display only a total for each argument
```

What the capped run showed,
on the fixture above:

- `du --max-depth=2 <forest>` printed 3,283 bytes in 21 lines,
  of an answer of 13,617,413 bytes,
  and through the shadow it ended 0 with no stop line.
- `du --summarize <forest>` printed 153 bytes in one line.

Both hold the row as it stands,
and both are the options a reader of the capped answer needs:
`-d` prints the totals within a depth and `-s` prints one total per argument.
The row reads:

```text
`-d/--max-depth=N` prints fewer totals, and `-s/--summarize` prints one total per argument
```

## `ncdu`

`ncdu --version` printed `ncdu 2.9.2`.
In its default mode it is a full-screen browser and prints no answer.
With standard input not on a terminal it ends 1 with its own line and prints nothing:

```text
[JStandard input is not a TTY. Did you mean to import a file using '-f -'?
```

With a terminal on standard input and a file on standard output it ends 1
because it cannot set up its terminal:

```text
[Jncurses: cannot initialize terminal type ($TERM="unknown"); exiting
```

Its export mode does print,
and that is the one way it works without a terminal.
`-o FILE` writes the tree as JSON and `-O FILE` writes it in the binary format,
and the manual says of both that a `FILE` of `-` writes the data to standard output
(`https://dev.yorhel.nl/ncdu/man`,
fetched 2026-12-01).
So `ncdu -o -` and `ncdu -O -` are exports,
and the owner decided on 2026-12-01 at 08:32:17 -05:00 that a run of this name is never capped
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Three answers of 2026-12-01T08:32:17-05:00:
`ncdu` and the output cap,
an acting `find` at the cap,
and a handed-on removal that finished"):
when the name is `ncdu`,
the shadow takes the start it already takes for a terminal.
A cut export is not a valid export,
so the whole of one arrives,
and what bounds an export is the number of entries the scan visits:
the byte bound is given up for this one tool.
These numbers are why the decision was needed,
and they were measured before it,
with the cap still on:
measured 2026-12-01T08:33:30-05:00 in that image,
`ncdu -o -` over a fixture of 310,501 entries wrote 9,633,087 bytes when run directly,
and 8,388,608 bytes through the shadow,
which ended 124 on a document no reader can parse.
After the decision,
the run measured for this section,
9,489,018 bytes of an export past the cap,
arrives whole through the shadow and parses as JSON.
Its help has no option that limits an export by size;
it offers `-x`,
`--exclude PATTERN`,
`-o FILE` and `-O FILE`,
which narrow or divert the scan:

```text
  -x, --one-file-system      Stay on the same filesystem
  --exclude PATTERN          Exclude files that match PATTERN
```

What the exemption gives a caller was run in the crate's own test image,
`localhost/monochromatic/search-shadow-test:latest`
(`ncdu 2.9.2`,
the image's own copy of the tool),
with the release binary of this crate linked in,
measured 2026-12-01T09:49:30-05:00:
over a fixture of 300,000 entries,
`ncdu -o - /tree` wrote 9,489,018 bytes through the shadow and 9,489,018 bytes when run directly,
both runs ended 0,
the shadow wrote nothing of its own to standard error,
and the export parsed as JSON.
That export is past the cap's 8,388,608 bytes,
which is the size at which the run was cut before this answer.
The two exports held the same tree,
record for record;
only the header's scan clock differed,
because `ncdu` writes the second it scanned in.
Its standard error holds one escape sequence in both runs,
`ESC [ J`,
which the tool writes whether or not a shadow starts it.

The `ncdu` section of `ncdu --help` says the same in one line:
that the run is never capped,
that a cut export would not be a valid one,
and that the number of entries it scans bounds an export instead.

The `ncdu` section of `ncdu --help` says the same in one line:
that the run is never capped,
that a cut export would not be a valid one,
and that the number of entries it scans bounds an export instead.

## `tokei`

`tokei --version` printed `tokei 15.0.0 compiled with serialization support: json, cbor, yaml`.

```text
  -e, --exclude <exclude>              Ignore all files & directories matching the pattern.
```

```text
  -t, --types <types>                  Filters output by language type, separated by a comma. i.e.
```

```text
  -C, --compact                        Do not print statistics about embedded languages.
```

What the capped run showed,
on the fixture above:

- `--exclude vendor` printed 6,536,401 bytes of the 26,158,303-byte answer,
  and through the shadow it ended 0 with no stop line.
- `--types Rust` printed 19,621,997 bytes,
  which is one language where the fixture holds two,
  and the answer it leaves is still past the cap,
  so it narrows what a reader gets without bringing it under the cap.
- `--compact` printed 26,158,303 bytes,
  byte for byte what the run printed without it,
  and `tokei --files <forest>` printed 358,432 bytes both ways.

So `-C` shortens the language table,
by one line per embedded language,
and takes nothing off a per-file listing:
a table of one HTML page with a script printed the page's JavaScript as a
`|- JavaScript` row without `-C` and one line per language with it.
Every `tokei` answer that reaches the cap is a per-file or machine-format one,
so the row cannot offer `-C` as a way to read less,
and says instead what it shortens.
The row now reads:

```text
`-e/--exclude PATTERN` and `-t/--types LANG` count fewer files or languages in any output, and `-C/--compact` shortens only the table, by one line per language
```

## `cloc`

`cloc --version` printed `2.10`.

```text
   --exclude-dir=<D1>[,D2,]  Exclude the given comma separated directories
```

```text
   --exclude-ext=<ext1>[,<ext2>[...]]
                             Do not count files having the given file name
                             extensions.
```

```text
   --quiet                   Suppress all information messages, including errors,
                             except for the final report.  Add --show-errors to
                             see errors.
```

What the capped run showed,
on the fixture above:

- `--exclude-dir=vendor` printed 3,270,516 bytes of the 13,037,428-byte answer.
- `--exclude-ext=rs` printed 3,270,515 bytes.
- `--quiet` printed 13,037,428 bytes,
  byte for byte the same answer,
  and through the shadow both runs ended 124 with the cap's stop line.

The table holds 13,037,427 bytes for the capped request itself:
`cloc` writes its own elapsed time into the first line it prints,
so its count moves by a byte or two between runs of the same command.

`--quiet` takes nothing off an answer the cap stopped,
because `cloc` writes its progress lines only when its standard output is a terminal,
and then on standard error.
With a pseudo-terminal on it,
the same run printed the progress lines
(`     100 files ... 4400 files. 4400 text files.`,
`classified 4400 files`,
`Duplicate file check 4400 files (6 known unique)`,
`Counting:  100 ...`),
13,043,364 bytes with them and 13,041,835 without.
So the row names `--quiet` only to say when it applies,
and the cap never sees that case.
The row now reads:

```text
`--exclude-dir=D1,D2` and `--exclude-ext=EXT` count fewer files, and `--quiet` drops the progress lines only when the output is a terminal, which the cap never sees
```

`cloc` and `tokei` have no option that bounds how much they print.
So their rows say what narrows what they count,
and leave the bound at the narrower request.

## A name this crate does not shadow

`ways_to_read_less` answers such a name with one sentence that names no option of any tool.
So a link made by hand for another program is never told to use a flag that program may not have.
