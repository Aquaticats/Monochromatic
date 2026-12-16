# Claude Code 2.1.332's Bash tool runs `find` and `grep` as its bundled `bfs` 4.1.1 and `ugrep` 7.8.4

Unapproved and non-final.
Written by one Pi run on 2026-11-29;
the owner declares completion.

## Symptom

A `find` command written for GNU find stops with a message that names a program nobody chose:

```text
bfs: error: bfs -S dfs -regextype findutils-default . -maxdepth 0 -newermt "-30 minutes" -print
bfs: error:                                                       ~~~~~~~~~~~~~~~~~~~~~~
bfs: error: Invalid timestamp.

Supported timestamp formats are ISO 8601-like, e.g.

  - 2026-11-29
  - 2026-11-29T22:33:23
  - 2026-11-29T22:33:23-05:00
  - 2026-11-30T03:33:23Z
```

Copied from the run of 2026-11-29T22:33:23-05:00,
in the fixture folder,
with the wrapper's own prefix in the echoed command line.
Exit status 1,
nothing on standard output.

Inside a Bash tool call the same `find` answers `--version` with `bfs 4.1.1`
and `--help` with `Usage: bfs [flags...] [paths...] [expression...]`.
`grep` answers `--version` with `ugrep 7.8.4 x86_64-pc-linux-gnu +sse2; -P:pcre2jit; ...`.

Three failure modes follow,
and the second is the one that misleads:

- GNU find expressions are refused,
  with the whole command line echoed and the offending argument underlined.
  A relative date is one:
  `-newermt "-30 minutes"`,
  `now`,
  `yesterday` and `"1 hour ago"` all give `Invalid timestamp.`;
  GNU find treats all four as dates.
- `grep -rn` over a tree answers fewer files than GNU grep and says nothing about the ones it left out.
  Files named by a `.gitignore` in the tree are skipped,
  and so is every file that looks binary.
  A search that "found nothing" is then indistinguishable from content that does not exist,
  which is the failure shape `AGENTS.md` rule `QRY` describes.
- The order of `grep -r` output changes from run to run,
  so `| head -1`,
  `| tail -1` and diffing two runs name different files for the same tree.

The process is named after the Claude Code version,
not after the tool:

```text
3876865 2.1.332         bfs -S dfs -regextype findutils-default /home/user/temp/agent/.../fixture-tree -maxdepth 1 -ok true {} ;
```

Read with `ps -o pid=,comm=,args=` on a bundled `bfs` held open on its `-ok` prompt
(measured by this round on 2026-11-29T22:17:52-05:00;
the fixture path is shortened here).
The coordinating session's transcript of 2026-11-29T19:31:11-05:00 records the same shape for a `find`
it started over `~/.cargo/build`:
a process named `2.1.332`,
in state `D<l` after 307 s,
with `bfs -S dfs -regextype findutils-default ~/.cargo/build -maxdepth 7 ...` as its arguments,
scanning a 3.1 TiB folder.
That line is restated here from the 2026-11-29 audit of owed records (`keep/ledger.md`,
entry 9);
this round did not open the session file,
because saved sessions are not opened here.

Every `find` and `grep` in a Bash tool call is affected,
because the shell snapshot the tool sources first defines functions with those two names.

## Root cause

Claude Code ships as a native executable with its JavaScript bundled,
not as open source,
so the trace has two halves:
the shell text Claude Code writes on this machine,
and the two open-source programs that text runs.

### The shell snapshot replaces both commands with functions

`/home/user/.claude/shell-snapshots/snapshot-bash-1795947620042-oohpu2.sh`
(last written 2026-11-29T05:20:20-05:00) holds the functions at lines 104 to 150;
the Linux branch,
shortened at the `…` marks,
is:

```sh
# snapshot-bash-1795947620042-oohpu2.sh, lines 107-125
function find {
  if [[ -x /home/user/.local/share/claude/versions/2.1.332 ]]; then
  if [[ -n ${ZSH_VERSION:-} ]]; then
    ARGV0=bfs /home/user/.local/share/claude/versions/2.1.332 -S dfs -regextype findutils-default ${1+"$@"}
  …
  else
    (exec -a bfs /home/user/.local/share/claude/versions/2.1.332 -S dfs -regextype findutils-default ${1+"$@"})
  fi
  elif [[ -x /home/user/.local/bin/claude ]]; then
  …
  else command find ${1+"$@"}; fi
}
```

and `function grep` at lines 126 to 149:

```sh
# snapshot-bash-1795947620042-oohpu2.sh, lines 126-130 and 137
function grep {
  local _cc_a
  for _cc_a in ${1+"$@"}; do
    case "$_cc_a" in -*-filter*|…|-[Zz]*|-[!-]*[Zz]*|--null|--null-data) command grep ${1+"$@"}; return ;; esac
  done
  …
    (exec -a ugrep /home/user/.local/share/claude/versions/2.1.332 -G --ignore-files --hidden -I --encoding=UTF-8 --exclude-dir=.git --exclude-dir=.svn --exclude-dir=.hg --exclude-dir=.bzr --exclude-dir=.jj --exclude-dir=.sl ${1+"$@"})
```

So the two commands gain a fixed argument prefix,
and a short list of `grep` options
(`--null`,
`--null-data`,
`-Z`,
`-z`,
`---*` forms,
`-@*`,
`--pager`,
`--config` and others) hands the whole call back to the real `grep` instead:

```text
grep --version          -> ugrep 7.8.4 ...
grep --null --version   -> grep (GNU grep) 3.12-modified
grep -Z --version       -> grep (GNU grep) 3.12-modified
```

Measured through a fresh `bash --noprofile --norc` that sourced the snapshot.

`rg` is not replaced,
because the snapshot only defines its `rg` function when no `rg` resolves
(`if ! hash rg 2>/dev/null && ! typeset -f rg >/dev/null 2>&1; then function rg …`,
lines 82 to 105).
Measured:
`type rg` through the same shell names a real binary,
and `rg --version` answers `ripgrep 16.0.0`.

The surviving snapshot is the bash one;
`CLAUDE_CODE_SHELL` is unset in this environment.
Claude Code writes one function body that covers both shells,
choosing `ARGV0=` under zsh and `exec -a` otherwise,
which is why the file a bash run leaves behind also holds the zsh branch.

### The binary behind both functions is a multicall

`~/.local/share/claude/versions/2.1.332` is one 402 MB executable
(`file` calls it an ELF 64-bit LSB executable,
BuildID `24889a915d13b00c65a2ee107976d2fea709352c`).
It chooses what to be from `argv[0]`:
`exec -a bfs` and `ARGV0=bfs` both answer `bfs 4.1.1`,
`exec -a ugrep` and `ARGV0=ugrep` answer `ugrep 7.8.4`,
and `exec -a rg` answers ripgrep.
`exec -a` changes only `argv[0]`,
not the process name,
which is why `ps` shows `2.1.332` for a running `bfs`.

### `bfs` turns a relative date into `Invalid timestamp.`

`bfs` parses `-newerXY` references with its own reader,
not GNU's `parse_datetime`;
[`src/parse.c:1750-1760`][bfs-parse] refuses anything that reader rejects:

```c
// bfs 4.1.1 src/parse.c:1750-1760
/** Parse an explicit reference timestamp for -newerXt and -*since. */
static int parse_reftime(const struct bfs_parser *parser, struct bfs_expr *expr) {
	if (xgetdate(expr->argv[1], &expr->reftime) == 0) {
		return 0;
	} else if (errno != EINVAL) {
		parse_expr_error(parser, expr, "%s.\n", errstr());
		return -1;
	}

	parse_expr_error(parser, expr, "Invalid timestamp.\n\n");
	fprintf(stderr, "Supported timestamp formats are ISO 8601-like, e.g.\n\n");
```

`xgetdate` accepts `@epochseconds` and one fixed grammar,
`YYYY[-MM[-DD]][Thh[:mm[:ss]]][Z|±hh[:mm]]` ([`src/xtime.c:211-243`][bfs-xtime]):

```c
// bfs 4.1.1 src/xtime.c:211-212 and 238-243
int xgetdate(const char *str, struct timespec *result) {
	// Handle @epochseconds
	…
	// YYYY
	if (xgetpart(&str, 4, &tm.tm_year) != 0) {
		goto invalid;
	}
	tm.tm_year -= 1900;
```

There is no word for "now",
no "yesterday",
no relative offset and no unit word,
so every GNU habit that spells a date in words lands in that error.
The man page states the same range of inputs
([`docs/bfs.1:596-598`][bfs-man]):

```roff
.\" bfs 4.1.1 docs/bfs.1:596-598
to parse
.I REFERENCE
as an ISO 8601-style timestamp.  For example:
```

`-regextype findutils-default`,
which the wrapper always passes,
is there because `bfs --help` says
`-regextype TYPE` uses `TYPE`-flavored regexes `(default: posix-basic; see -regextype help)`,
while a GNU find with no `-regextype` behaves the way `findutils-default` does,
as the regex measurements in section `bfs turns a relative date into Invalid timestamp.` show.
The flag keeps `-regex` and `-iregex` in GNU's flavour of regular expression.

### `ugrep`'s fixed flags are what drop files

`-G` selects basic regular expressions,
which is what a caller of `grep` gets anyway;
an explicit `-E` still wins,
because the later option decides (measured:
`-E` after the prefix matched `nee(dle|dle)`).
`--hidden` adds dotfiles,
which GNU `grep -r` searches anyway.
The two flags that remove files from the answer are `--ignore-files` and `-I`.
`--ignore-files` reads a `.gitignore` met in the walk and applies its globs to the files and directories beside it,
and `-I` skips anything that looks binary
([`src/ugrep.cpp:14421-14432`][ugrep-ignore]):

```c
// ugrep 7.8.4 src/ugrep.cpp:14421-14432 (the quoted macro is expanded when the help is printed)
    --ignore-files[=FILE]\n\
            Ignore files and directories matching the globs in each FILE that\n\
            is encountered in recursive searches.  The default FILE is\n\
            `" DEFAULT_IGNORE_FILE "'.  Matching files and directories located in the\n\
            directory of the FILE and in subdirectories are ignored.  When FILE is\n\
            a full pathname, FILE is read ahead of the recursive search and\n\
            globs are globally applied to ignore files and directories.  When\n\
            FILE is a `-', standard input is read.  Globbing is the same as for\n\
            --exclude-from=FILE, except that --ignore-files excludes files and\n\
            also directories when globs match.  This option may be repeated.\n\
    --no-ignore-files\n\
            Do not ignore files, i.e. cancel --ignore-files when specified.\n\
```

```c
// ugrep 7.8.4 src/ugrep.hpp:464-467
// the default ignore file
#ifndef DEFAULT_IGNORE_FILE
# define DEFAULT_IGNORE_FILE ".gitignore"
#endif
```

A `.gitignore` needs no repository around it:
the fixture this round used has no `.git` directory
and its `.gitignore` was still honoured in one measurement.
A `.ignore` file beside it was not honoured.

`-I` does not only drop "binary content".
It also hides the `Binary file ... matches` line GNU grep prints,
so a user who wants that line sees nothing at all.

### A directory argument without `-r` is searched one level deep

GNU grep refuses a directory without `-r`,
and `ugrep` walks it:

```text
$ command grep -n needle . ; echo $?     # GNU grep
/usr/bin/grep: .: Is a directory
2
$ grep -n needle . ; echo $?             # through the wrapper, one file matched
keep.txt:1:needle in keep
0
```

The reason is `ugrep`'s descent rule:
a directory named on the command line counts as an argument,
and an argument is always descended,
while its subdirectories are descended only under `-r`/`-R`
([`src/ugrep.cpp:9567`][ugrep-arg]):

```c
// ugrep 7.8.4 src/ugrep.cpp:9567
          if (is_argument || flag_directories_action == Action::RECURSE)
```

The help text states the default action for the same case
([`src/ugrep.cpp:14200-14209`][ugrep-dirhelp]):

```c
// ugrep 7.8.4 src/ugrep.cpp:14208-14209
            -R option.  When no files or directories are specified on the\n\
            command line, ACTION defaults to `recurse` or option -r.\n\
```

### `ugrep` searches files in parallel, so `grep -r` output order is not stable

`ugrep` spawns threads to search files at once,
and its own help says how to stop that
([`src/ugrep.cpp:14490-14494`][ugrep-jobs],
[`src/ugrep.cpp:14541-14545`][ugrep-replicable]):

```c
// ugrep 7.8.4 src/ugrep.cpp:14490-14494
    -J NUM, --jobs=NUM\n\
            Specifies the number of threads spawned to search files.  By\n\
            default an optimum number of threads is spawned to search files\n\
            simultaneously.  -J1 disables threading: files are searched in the\n\
            same order as specified.\n\
```

```c
// ugrep 7.8.4 src/ugrep.cpp:14541-14545
    --max-files=NUM\n\
            Restrict the number of files matched to NUM.  Note that --sort or\n\
            -J1 may be specified to produce replicable results.  If --sort is\n\
            specified, then the number of threads spawned is limited to NUM.\n\
```

Three identical invocations over one unchanged fixture printed three different orders,
with three different `md5sum` values of the output;
`-J1` printed the same order three times,
and GNU grep did too.
The lines within one file keep their order;
it is the files that arrive in a different sequence.

### A first reading that the measurement corrected

`bfs`'s strategies could be taken to mean that the wrapper's `-S dfs` restores GNU find's order.
It does not.
On one fixture,
with `-print`,
all four strategies (`-S bfs`,
`-S dfs`,
`-S ids`,
`-S eds`) printed byte-identical output,
and all four differed from GNU find's.
With `-depth`,
`bfs` and `dfs` still agreed,
and `ids` and `eds` differed from them.
GNU find interleaves:
it prints `dist`,
then `dist/bundle.js`,
and only then the next entry.
`bfs` prints the entries of a directory before descending into any of them.
So a command that relies on find's order names a different file,
and the wrapper's strategy flag is not a route back to GNU's order.

## Verification

Everything in the catalogues below was run by this round on 2026-11-29 between 22:12 and 22:35 -05:00,
on fixtures inside one scratch folder;
the transcript line in the Symptoms section is the only claim restated from elsewhere.

Versions under test,
all read on this machine on 2026-11-29:

- Claude Code `2.1.332` (`~/.local/share/claude/versions/2.1.332`,
  BuildID `24889a915d13b00c65a2ee107976d2fea709352c`);
  the versions directory also holds `2.1.330` and `2.1.331`,
  which were not run.
- `bfs 4.1.1` and `ugrep 7.8.4`,
  as printed by the bundle and as read from
  `tavianator/bfs` tag `4.1.1` (commit `f220fb5afd8dd7f46b1d1a2ae9c36261eaccf3cd`) and
  `Genivia/ugrep` tag `v7.8.4` (commit `550599a6434fc5315fb6ecd415a5d859e6d846a8`).
  The bundle reports a build configured `--with-oniguruma --without-libselinux --without-libacl`
  with glibc and musl symbol poisons,
  so it is upstream `4.1.1` with local build changes,
  not a stock build.
- The comparison arm:
  `find (GNU findutils) 4.11.0-modified` and `grep (GNU grep) 3.12-modified`,
  the system binaries behind `command find` and `command grep`.

### Harness: the snapshot, sourced in a plain bash

No Claude Code session is needed;
the snapshot file is the thing to read.

```sh
# run in any bash; prints what the Bash tool's `find` and `grep` are
SNAP=/home/user/.claude/shell-snapshots/snapshot-bash-1795947620042-oohpu2.sh
bash --noprofile --norc -c "
  source $SNAP > /dev/null 2>&1
  type find; type grep; type rg
  find --version | head -1
  grep --version | head -1
  command find --version | head -1
  command grep --version | head -1
  grep --null --version | head -1
"
```

Printed on 2026-11-29:

```text
find is a function
grep is a function
rg is /home/user/Monochromatic/.cache/search-shadow-bin/rg
bfs 4.1.1
ugrep 7.8.4 x86_64-pc-linux-gnu +sse2; -P:pcre2jit; -z:zlib,bzip2,zstd,brotli,7z,tar/pax/cpio/zip
find (GNU findutils) 4.11.0-modified
grep (GNU grep) 3.12-modified
grep (GNU grep) 3.12-modified
```

`rg` resolves to this repository's `search-shadow` link in a Pi session and to whatever `rg` is on `PATH` in another;
either way it is not a function,
which is why `rg` is the search to reach for.

For a call to be run exactly as the Bash tool runs it,
source the snapshot and then type the command;
for the measurements in section `Harness: the snapshot, sourced in a plain bash` the same calls were also made by giving the bundle the wrapper's own prefix,
`exec -a bfs <binary> -S dfs -regextype findutils-default …`,
which printed the same text.

### Fixture

One folder,
built with `mkdir --parents` and `printf`,
holding a `.gitignore` that names `*.log` and `dist/`,
a nested `.gitignore` and a nested `.ignore`,
a log file,
a `dist/bundle.js`,
a dot-directory,
a `node_modules` folder,
a file with a NUL byte,
a file with one invalid UTF-8 byte,
a deep chain `chain/a/b/c.txt`,
and a `skip/inner/inside.txt`:

```sh
# build the fixture; write FIX as the folder's full path
mkdir --parents FIX/dist FIX/.hidden FIX/node_modules/pkg FIX/chain/a/b FIX/skip/inner FIX/sibs
printf 'needle in keep\n'        > FIX/keep.txt
printf 'needle in a log\n'       > FIX/note.log
printf 'needle in bundle\n'      > FIX/dist/bundle.js
printf 'needle in hidden\n'      > FIX/.hidden/secret.txt
printf 'needle in node module\n' > FIX/node_modules/pkg/index.js
printf 'needle\0binary\n'        > FIX/binary.bin
printf 'needle\x80tail\n'        > FIX/latin1.txt
printf 'needle deep\n'           > FIX/chain/a/b/c.txt
printf 'needle pruned\n'         > FIX/skip/inner/inside.txt
printf '*.log\ndist/\n'          > FIX/.gitignore
printf 'sib-2.txt\n'             > FIX/sibs/.gitignore
printf 'sib-3.txt\n'             > FIX/sibs/.ignore
for n in 1 2 3; do printf 'needle sib %s\n' "$n" > "FIX/sibs/sib-$n.txt"; done
```

### Catalogue: GNU find habits that pass unchanged

Checked through the wrapper (the function,
so with `-S dfs -regextype findutils-default` prepended):

- `-type f`,
  `-name '*.txt'`,
  `-mmin -60`,
  `-print0`,
  `-exec … {} ;`,
  `-exec … {} +`,
  `-printf '%p %s %TY-%Tm-%Td\n'`.
- `-noleaf`,
  the obsolete GNU option,
  is accepted silently by both tools.
- `-size -1M` matched nothing under both,
  which is right for both:
  GNU find's `-size` rounds up,
  so a 15 byte file is 1M and not less than 1M.
- `-depth`,
  `-prune`,
  `-mindepth`,
  `-maxdepth`,
  `-newer FILE`.
- `find` with a missing path exits 1 under both tools,
  though the message differs (Variant B).
- `-newermt` with an ISO 8601 date (`2026-11-29`) or `@1700000000` passes under both.
- `-regex` under the wrapper's forced type:
  `.*/\(keep\|note\)\.txt` matched `keep.txt`,
  and the same expression matched the same file under GNU find with `-regextype findutils-default`;
  POSIX alternation `.*/(keep|note)\.txt` matched nothing under both,
  because neither had `posix-extended` in force.
- `-delete` with `-prune`:
  `bfs --help` says `-delete` `Delete any found files (implies -depth)`,
  and with `-depth` in force both tools ignore `-prune` and print `skip/inner/inside.txt`.
  So `AGENTS.md` rule `FDL` holds under the bundled tool as it does under GNU find.

### Catalogue: what fails, by variant

Variant A,
a date in words.
Through the wrapper,
in the fixture folder,
exit status 1 and nothing on standard output:

```text
$ find . -maxdepth 0 -newermt "-30 minutes" -print
bfs: error: bfs -S dfs -regextype findutils-default . -maxdepth 0 -newermt "-30 minutes" -print
bfs: error:                                                       ~~~~~~~~~~~~~~~~~~~~~~
bfs: error: Invalid timestamp.
```

`now`,
`yesterday` and `"1 hour ago"` fail the same way.
The echoed command line and the underline are printed for parse-time errors;
a runtime error is one line.

Variant B,
a missing path.
GNU find quotes the path with typographic quotes;
`bfs` ends its sentence with a period
and does not name the device it came from:

```text
$ find absent -print        # through the wrapper
bfs: error: absent: No such file or directory.
$ command find absent -print
/usr/bin/find: ‘absent’: No such file or directory
```

Both exit 1.
A script that matches `find:` now matches nothing.

Variant C,
files `grep` never sees.
`grep -rn needle .` through the wrapper printed `chain/a/b/c.txt`,
`.hidden/secret.txt`,
`keep.txt`,
`latin1.txt`,
`node_modules/pkg/index.js`,
`sibs/sib-1.txt`,
`sibs/sib-3.txt` and `skip/inner/inside.txt`.
It did not print `dist/bundle.js`,
`note.log`,
`sibs/sib-2.txt` (named by the nested `.gitignore`) or `binary.bin`,
and it printed no line about any of them.
GNU grep searched all twelve files,
and wrote its `binary file matches` notices for `binary.bin` and `latin1.txt` to standard error.
A second difference is in the printed path:
GNU grep keeps the `./` that the argument gave it,
and the wrapper's output has no `./` at all.
A file holding one invalid UTF-8 byte (`latin1.txt`) is searched by the wrapper and printed with a replacement glyph,
where GNU grep calls it binary;
so the report of 2026-11-29 in `anthropics/claude-code#109020`,
that the embedded `grep` silently skips a whole file holding one invalid byte,
did not reproduce for that file at `2.1.332`.
`sibs/sib-3.txt` is printed although `sibs/.ignore` names it,
so that file is not an ignore source here.

Variant D,
order.
Three runs of the same `grep -rn` over the unchanged fixture printed three different orders;
`grep -rn -J1` printed one order three times,
and GNU grep one order three times.

Variant E,
a directory without `-r`.
Wrapped `grep -n needle .` exits 0 with the directory's own matches;
GNU grep exits 2 with `Is a directory`.

Variant F,
error text and status from `grep`.
A missing path gives

```text
ugrep: warning: <path>: No such file or directory
```

against GNU's `<grep>: <path>: No such file or directory`;
both exit 2.
`-v` exit status diverges too:
`printf 'a\nb\n' | grep -qv a` exits 1 through the wrapper and 0 with GNU grep.

## Verified workarounds

### Call the real tool, per command

```sh
command find . -name '*.txt' -newermt "now" -print
command grep -rn needle .
/usr/bin/find . -newermt "yesterday" -print
env find --version
```

All four reach GNU find 4.11.0 and GNU grep 3.12 (measured).
A backslash does not:
`\find --version` runs neither the function nor a binary,
and stops with `bash: line 4: \find: command not found` (measured in bash 5.3.20).
`unalias find` does not help either:
these are functions,
and the snapshot clears aliases itself
before defining them.

Trade-offs:
`command grep` loses the ignore-file filtering,
so it descends into `node_modules`,
build output and any vendored tree a `.gitignore` was keeping out,
which on a large repository is most of the walk time the shadowing avoids;
it also loses `ugrep`'s parallel search.
`command find` keeps GNU's order and GNU's date grammar but loses `bfs`'s parallelism.
Neither changes anything on disk.

### Keep the shadowed tool and write what it accepts

- For dates,
  use `-mmin`/`-mtime`,
  an ISO 8601 timestamp,
  or `@epoch`:
  `find . -newermt "$(date --date='-30 minutes' --iso-8601=seconds)" -print`.
- To have ignored files searched,
  add `--no-ignore-files`;
  to search a binary file,
  add `-a`.
  Both work because they arrive after the wrapper's own flags (measured).
- To make `grep -r` output replicable,
  add `-J1` or `--sort`.

Trade-offs:
`--no-ignore-files` re-admits every build folder the repository ignores;
`-a` can put a whole binary in the transcript;
`-J1` searches one file at a time and gives up the parallel gain,
and its help says it searches files "in the same order as specified",
so it orders by the argument list,
not by directory order.
The date rewrite depends on GNU `date`,
which is the same habit the shadowing broke.

### Reach for `rg` for text, as the repository's rules already say

`rg` is not shadowed,
because the snapshot only defines it when no `rg` resolves.
This is why `AGENTS.md` rule `RT1` (`rg` for text search) is the cheap route on this machine:
one search tool across shells,
with its own ignore rules that a reader can look up in one place.

Trade-off:
`rg` is a third behaviour,
not GNU grep,
with its own ignore-file rules and regex syntax,
so a search written for `grep -E` has to be rewritten rather than re-run.

### Ask Claude Code not to install the shadows at all

A Claude Code collaborator's comment of 2026-08-17 in [`anthropics/claude-code#69736`][issue-69736]
says that launching with the dedicated search tools enabled (`claude --allowedTools Grep,Glob`,
or the same names in `--tools`) brings back the built-in Grep and Glob tools and stops the shell shadowing,
so `find` and `grep` resolve to the system binaries again.
That is upstream's statement,
read in that thread on 2026-11-29;
this round did not run it,
because it changes how the coordinating session is started.

Trade-off:
the agent then uses Claude Code's own Grep and Glob tools instead of shell commands,
so repository rules that name shell `grep` no longer describe what the agent does.

## What does not work

- `\find` and `\grep` as a bypass:
  a backslash suppresses alias expansion,
  not a function,
  and bash then looks for a command with that literal name.
- `unalias find`:
  the snapshot runs `unalias find 2>/dev/null || true` itself,
  then defines the function.
- Expecting `find --version` or `find --help` to name GNU find,
  or to reveal the difference before it bites:
  they name `bfs` and print `Usage: bfs …`,
  which is the only visible hint in a working command.
- `grep -I …` and expecting a `Binary file … matches` line:
  the flag removes the file and the report.
- `find … -newermt now` in any spelling of words:
  `bfs` has no word grammar for dates,
  and no option turns that reader into GNU's.
- Reading `grep -r` output as an ordered listing,
  or diffing two runs of it without `-J1` or `--sort`.
- `-S dfs` as a way back to GNU find's print order:
  measured equal to the default strategy's order.

## Not verified

- The zsh branch.
  `ARGV0=bfs` and `ARGV0=ugrep` were run and both dispatch correctly,
  but no real zsh Bash-tool call was made,
  because the only snapshot on the machine is the bash one and the call belongs to the session.
- `ugrep`'s terminal output mode.
  Every read here came through a pipe,
  which is the shape a Bash tool call produces;
  the grouping and colour a terminal gets (`--heading`,
  `-T`) were not exercised.
- The rest of GNU's date grammar.
  Four relative forms (`"-30 minutes"`,
  `now`,
  `yesterday`,
  `"1 hour ago"`) and two absolute ones (`2026-11-29`,
  `@1700000000`) were tried;
  GNU's grammar has many more,
  and each word form not tried is a shape this record does not speak for.
- `bfs` builds other than `4.1.1`,
  Claude Code versions other than `2.1.332`,
  and the `2.1.330` and `2.1.331` bundles that sit beside it.
- `.git/info/exclude` and a global `core.excludesFile`:
  whether `--ignore-files` reads them was not tested.
- Whether `-S ids` or `-S eds` restore any part of GNU's order on a deeper tree;
  only one fixture was used.
- The session's own transcript line about the 307 s walk:
  restated from the audit ledger,
  not re-read.

## Upstream filing decision

Nothing is filed,
and no draft here is fileable.

### The exemption that decides it

`.out-of-scope/claude-code-upstream-bugs.md` says this project "does not file or track Claude Code bugs as
GitHub issues",
that upstream reports "sit without response or get marked duplicate / wontfix",
and that what is done instead is to document the defect in `doc/troubleshooting/<topic>.md` and skip the issue.
This record is that documentation.
The exemption covers the wrapper,
its flags and the version-dependent bundle path,
which are Claude Code's own choices.

### Duplicate search, run 2026-11-29

`gh search issues` and `gh search prs`,
open and closed,
per repository:

- `anthropics/claude-code`,
  terms `bfs ugrep`:
  [`#69736`][issue-69736] (open,
  "Add an opt-out for the built-in find→bfs / grep→ugrep shadow functions injected into the Bash tool shell",
  created 2026-06-20),
  [`#91040`][issue-91040] (closed 2026-11-20 as a duplicate of `#69736`,
  "Shell-snapshot grep/find shadowing has no opt-out,
  and --ignore-files makes gitignored content silently invisible"),
  `#81916` (open,
  the bundled `ugrep 7.5.0` busy-loops when `--ignore-files` resolves to a directory),
  `#109020` (closed,
  an embedded `grep` reported to skip a file with one invalid UTF-8 byte,
  which did not reproduce for the fixture's file at `2.1.332`),
  `#89609` (open,
  an auto-update leaving a stale binary),
  and `#101116` (open,
  one descriptor per directory).
- `anthropics/claude-code`,
  terms `find Invalid timestamp`:
  no result.
- `tavianator/bfs`,
  terms `newermt`,
  `relative timestamp` and `parse_datetime`:
  no result;
  `timestamp` returned four closed issues about `-printf` and stat fields,
  none about date parsing.
  `gh search prs` for `timestamp`
  and for `xgetdate`:
  no result.
- `Genivia/ugrep`,
  terms `ignore-files`:
  `#579` and `#581` (open,
  `.gitignore` pattern semantics),
  `#526` and `#518` (closed,
  "problem" and "works as documented");
  `order of output`:
  no result.

So the wrapper's existence,
the opt-out request and the silent skipping of gitignored files are already tracked in `#69736`.
What this record adds is not in that thread:
the relative-date failure and its exact text,
the unstable order of `grep -r` with `-J1` as the remedy,
the directory argument searched without `-r`,
and the measurement that `-S dfs` does not restore GNU find's order.
A search of the thread's body and all of its comments for `timestamp`,
`newermt`,
`output order`,
`nondeterministic`,
`-J1` and `--sort` returned no hit (read and counted on 2026-11-29).

### Work in progress

Searched on 2026-11-29,
and nothing is claimed on these paths:
`gh search prs --repo tavianator/bfs "xgetdate"` and `"timestamp"` returned nothing;
`gh search issues --repo anthropics/claude-code "bfs ugrep"` shows `#69736` open with no assignee and no
linked pull request,
and `#91040` closed by a maintainer as a duplicate.
No commit history of `tavianator/bfs`'s `src/xtime.c` was read beyond the tag itself.

### The six constraints, walked

1. Is it upstream's fault?
   Claude Code's:
   yes for the shadowing and for the flags it prepends,
   which are its own choices.
   The two components:
   no. `bfs` documents ISO 8601-style timestamps in its man page,
   and `ugrep` documents `--ignore-files`,
   `-J`,
   `--sort` and the descent rule for an argument directory in its own help text;
   those are documented behaviour,
   not defects,
   and the divergence only becomes a defect in the combination Claude Code chose.
   A second reading exists:
   `bfs`'s author posted in `#69736` that `bfs` "is intended to be a truly drop-in replacement for GNU find",
   and against that stated goal a refused GNU date is a gap rather than a design.
   Both readings are recorded;
   the owner picks one.
2. Can upstream fix it?
   Claude Code could expose the opt-out the thread asks for,
   or refuse earlier with a clearer message.
   That is a fix,
   not an architectural impossibility.
3. Are they supporting the use case?
   Yes:
   the Bash tool is the surface,
   and maintainers answer in the thread.
4. Would the repo welcome our contribution?
   No,
   by this project's own policy in `.out-of-scope/claude-code-upstream-bugs.md`;
   upstream's templates were not audited,
   because the policy decides first.
5. Will they likely fix it?
   No signal either way beyond the open thread and the collaborator's workaround comment.
   Absence of a signal is not a fail on its own.
6. Have we prototyped a minimal fix?
   Not possible for Claude Code:
   the code path is inside a bundled,
   closed-source executable,
   so there is nothing to patch and nothing to test.
   For `bfs`'s date reader a prototype would mean writing a relative-date parser in C;
   this round did not attempt that,
   because constraint 1 fails on the documented-behaviour reading
   and no filing is proposed.

Constraint 4 fails,
so no auto-prototype is due and no draft becomes fileable.

### Risk to the poster

Filing would put a real account in front of a large project's maintainers and their automation,
and Claude Code's tracker runs an auto-duplicate bot that closed one of the reports in section `Risk to the poster` within three days.
The trust and blocklist systems some projects run can follow a poster into other projects,
and an agent-written report judged low-effort is the case those systems exist for.
No trust-system search was run,
because nothing is proposed for filing;
a future filer checks the live repository on the day.

### Draft, kept for a future filer, not to be filed as it stands

The project's policy forbids filing Claude Code issues,
so this is an audit record only.

~~~md
<!-- do not file as-is: .out-of-scope/claude-code-upstream-bugs.md forbids filing Claude Code issues -->

Four measurements of the shadow functions, from Linux, Claude Code 2.1.332,
bundled bfs 4.1.1 and ugrep 7.8.4.

One: `find -newermt` with a relative date is refused, and the diagnostic echoes the wrapper's own prefix:

```
bfs: error: bfs -S dfs -regextype findutils-default . -maxdepth 0 -newermt "-30 minutes" -print
bfs: error:                                                       ~~~~~~~~~~~~~~~~~~~~~~
bfs: error: Invalid timestamp.
```

`now`, `yesterday` and `"1 hour ago"` fail the same way; `2026-11-29` and `@1700000000` are accepted.
bfs parses these itself (`src/xtime.c`, `xgetdate`) and GNU's `parse_datetime` grammar is not there,
so every GNU habit that spells a date in words stops at parse time.

Two: `grep -r` output order is not stable. Three runs over one unchanged tree gave three orders,
because ugrep searches files in parallel; `grep -r -J1` gave one order three times, and ugrep's help
names `--sort` or `-J1` for "replicable results". A script that takes `head -1` from a `grep -r` gets
a different file each run.

Three: `grep PATTERN <dir>` without `-r` exits 0 and searches the directory's own files, where GNU grep
exits 2 with `Is a directory`, because ugrep descends a directory argument unconditionally.

Four: `-S dfs`, which the find shadow always passes, does not restore GNU find's print order:
with `-print` all four strategies printed byte-identical output on the same tree, and all of it differed
from GNU find's. `command`, `env` or an absolute path reach the system binaries; `\find` does not,
because bash then looks for a command with that literal name.
~~~

### A note on the two components

`bfs` and `ugrep` are open source,
and their source was cloned and read for this record
(`tavianator/bfs` and `Genivia/ugrep`,
both with `git remote set-url --push origin DISABLED` set at the clone).
Claude Code is closed source;
its behaviour was measured,
and its bundle read only for the version string,
the build identifier and the argument dispatch.

## Related records

- `claude-code-bash-tool-runs-zsh-when-the-launch-shell-is-fish.md`:
  which shell the Bash tool runs,
  which decides whether the snapshot defines these functions for bash or for zsh.
- `claude-code-bash-timeout-moves-or-stops-a-command.md`:
  what the same tool does to a command that outlives its time limit.
- `doc/planning/agent-search-io-throttle.md`:
  the planning page that first noted the embedded `ugrep` and `bfs` in Claude Code shells,
  without the differences this record measures.

[bfs-man]: https://github.com/tavianator/bfs/blob/f220fb5afd8dd7f46b1d1a2ae9c36261eaccf3cd/docs/bfs.1#L596-L598
[bfs-parse]: https://github.com/tavianator/bfs/blob/f220fb5afd8dd7f46b1d1a2ae9c36261eaccf3cd/src/parse.c#L1750-L1760
[bfs-xtime]: https://github.com/tavianator/bfs/blob/f220fb5afd8dd7f46b1d1a2ae9c36261eaccf3cd/src/xtime.c#L211-L243
[issue-69736]: https://github.com/anthropics/claude-code/issues/69736
[issue-91040]: https://github.com/anthropics/claude-code/issues/91040
[ugrep-arg]: https://github.com/Genivia/ugrep/blob/550599a6434fc5315fb6ecd415a5d859e6d846a8/src/ugrep.cpp#L9560-L9575
[ugrep-dirhelp]: https://github.com/Genivia/ugrep/blob/550599a6434fc5315fb6ecd415a5d859e6d846a8/src/ugrep.cpp#L14200-L14209
[ugrep-ignore]: https://github.com/Genivia/ugrep/blob/550599a6434fc5315fb6ecd415a5d859e6d846a8/src/ugrep.cpp#L14421-L14432
[ugrep-jobs]: https://github.com/Genivia/ugrep/blob/550599a6434fc5315fb6ecd415a5d859e6d846a8/src/ugrep.cpp#L14488-L14495
[ugrep-replicable]: https://github.com/Genivia/ugrep/blob/550599a6434fc5315fb6ecd415a5d859e6d846a8/src/ugrep.cpp#L14541-L14546
