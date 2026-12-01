# What each shadowed tool's own help offers to print less

Unapproved and non-final:
the owner declares completion.

The stopped line a capped run prints names one sentence per tool on how to make
that tool print less
(`src/output_cap/ways_to_read_less.rs`).
This file is that table's backing:
for each shadowed name,
the lines of the tool's own `--help` the sentence was read from,
quoted as printed,
beside the version that printed them.

Every quotation below was taken from a run of the real tool on 2026-11-30,
between 20:59 and 21:25 -05:00,
in a folder of the round's own.
A script checked after the file was written that each one still appears in the capture it names.
Two kinds of capture stand behind the quotations:

- the tools this host has,
  run by absolute path:
  `/usr/bin/rg`,
  `/usr/bin/grep`,
  `/usr/bin/egrep`,
  `/usr/bin/fgrep`,
  `/usr/bin/find`,
  `/usr/bin/fd` and `/usr/bin/du`;
- the tools this host lacks,
  run inside the image `localhost/monochromatic/search-shadow-test:latest`
  (image id `bd3c4f01ed21d09d1fac795894a1ea1bb35abca9eba3b77270b8c8159fc4449e`),
  which the package's own `Containerfile` builds.
  The image needs no network at run time,
  so each run was `podman run --rm --network=none` with `--cpus 2`,
  `--memory 2g`,
  `--pids-limit 256` and `--blkio-weight 10`.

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

## `ncdu`

`ncdu --version` printed `ncdu 2.9.2`.
Its help has no option that limits what it prints,
because it does not print an answer:
it is a full-screen browser.
It offers `-x`,
`--exclude PATTERN` and `-o FILE`,
which narrow or divert the scan:

```text
  -x, --one-file-system      Stay on the same filesystem
  --exclude PATTERN          Exclude files that match PATTERN
```

Measured in that image,
it prints no answer for the cap to catch.
With standard input not on a terminal it ends 1 with its own line and prints nothing:

```text
[JStandard input is not a TTY. Did you mean to import a file using '-f -'?
```

With a terminal on standard input and a file on standard output it ends 1
because it cannot set up its terminal:

```text
[Jncurses: cannot initialize terminal type ($TERM="unknown"); exiting
```

So its row says there is nothing to narrow but the folder or the scan.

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

`cloc` and `tokei` have no option that bounds how much they print.
So their rows say what narrows what they count,
and leave the bound at the narrower request.

## A name this crate does not shadow

`ways_to_read_less` answers such a name with one sentence that names no option of any tool.
So a link made by hand for another program is never told to use a flag that program may not have.
