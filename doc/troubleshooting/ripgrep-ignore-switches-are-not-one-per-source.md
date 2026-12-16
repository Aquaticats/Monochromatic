# ripgrep 16.0.0's ignore switches are not one per source: `--no-ignore-vcs` also stops the repository's `.git/info/exclude` and git's global ignore file

A tool that reads `rg --help` and gives each ignore source one switch models the walk wrongly,
in both directions:
`rg --no-ignore-vcs needle` reads files that `.git/info/exclude` kept out,
while nothing in that flag's help text says it does,
and `rg --no-ignore-files needle` reads exactly what `rg needle` reads,
because the switch it sets governs no file unless `--ignore-file` named one.

What follows was measured with ripgrep 16.0.0 and read in its source at the tag's commit,
`669cb4c755db20b26c3af3d923c042ae224c7496` (the revision `rg --version` of the toolchain build prints).

## Symptom

A person,
or a wrapper,
expects each of ripgrep's filter flags to govern one thing,
so that `--no-ignore-exclude` is the only flag that stops a repository's `.git/info/exclude` from being read,
`--no-ignore-global` the only one for git's global ignore file,
`--no-ignore-parent` the only one for the ignore files of parent directories,
and `--no-ignore-files` the only one for the files `--ignore-file` names.

Measured against a fixture that hides one file per place ripgrep reads rules from
(the fixture is described under "Verification"),
`rg --files --ignore-file=<rules> <flags>` printed,
per flag alone:

- `--no-ignore-vcs`:
  the files `.gitignore`,
  `.git/info/exclude` and git's global ignore file hide.
  Neither `--no-ignore-exclude` nor `--no-ignore-global` was given.
- `--no-ignore-exclude`:
  only the file `.git/info/exclude` hides.
- `--no-ignore-global`:
  only the file git's global ignore file hides.
- `--no-ignore-dot`:
  the file `.ignore` hides and the file that only the parent directory's `.ignore` hides.
- `--no-ignore-parent`:
  only the file that only the parent directory's `.ignore` hides.
- `--no-ignore-files`:
  only the file the named rule file hides.
  With no `--ignore-file` on the command line it prints nothing new at all.
- `-u` once:
  the five sources `--no-ignore` covers,
  and no hidden file.
  `-u` twice,
  or `-uuu`:
  also hidden files.
  Four `-u` uses are not a wider walk:
  `rg: error parsing flag -u: flag can only be repeated up to 3 times`,
  exit status 2,
  no walk.
- `--hidden` or `-.`:
  hidden files,
  and nothing about the ignore sources.

## Root cause

The high-level arguments hand ripgrep's traversal one boolean per traversal option,
not one per source,
and three of those booleans are built from two switches.
In [ripgrep's `crates/core/flags/hiargs.rs` at 669cb4c755, `HiArgs::walk_builder`](https://github.com/BurntSushi/ripgrep/blob/669cb4c755db20b26c3af3d923c042ae224c7496/crates/core/flags/hiargs.rs#L896-L922):

```rust
        if !self.no_ignore_files {
            for path in self.ignore_file.iter() {
                if let Some(err) = builder.add_ignore(path) {
                    ignore_message!("{}", crate::messages::stderr_error(err));
                }
            }
        }
        builder
            // ...
            .hidden(!self.hidden)
            .parents(!self.no_ignore_parent)
            .ignore(!self.no_ignore_dot)
            .git_global(!self.no_ignore_vcs && !self.no_ignore_global)
            .git_ignore(!self.no_ignore_vcs)
            .git_exclude(!self.no_ignore_vcs && !self.no_ignore_exclude)
```

Three readings come out of those five lines:

- `git_exclude` and `git_global` are each the conjunction of two switches,
  so `--no-ignore-vcs` turns off the repository's `.git/info/exclude` and git's global ignore file
  as well as `.gitignore`.
  Naming `--ignore-exclude` back afterwards changes nothing while `no_ignore_vcs` stands:
  measured,
  `rg --files --no-ignore-vcs --ignore-exclude` printed what `--no-ignore-vcs` alone prints.
- The `--ignore-file` source is read only inside `if !self.no_ignore_files`,
  and `self.ignore_file` holds only the paths `--ignore-file` words added.
  With no such word,
  the `no_ignore_files` switch has nothing to stop,
  so it narrows nothing.
- `hidden`,
  `parents` and `ignore` are one switch each,
  but a parent directory's `.ignore` rules are read only while its own option is on,
  which `--no-ignore-parent` turns off and which `--no-ignore-dot` also leaves off.
  That is why `--no-ignore-dot` also prints the file only the parent's `.ignore` hides.

The switches themselves are plain booleans written at the flag's position,
so the last flag for one switch decides.
[`NoIgnoreFiles::update` in `crates/core/flags/defs.rs`](https://github.com/BurntSushi/ripgrep/blob/669cb4c755db20b26c3af3d923c042ae224c7496/crates/core/flags/defs.rs#L4872-L4881)
is one example:
`args.no_ignore_files = v.unwrap_switch();`.
So `--no-ignore-files --ignore-files` leaves the source respected,
and the help text's "even ones that come after this flag,
are ignored" describes a consequence of that,
not a separate rule.

[`Unrestricted::update` in the same file](https://github.com/BurntSushi/ripgrep/blob/669cb4c755db20b26c3af3d923c042ae224c7496/crates/core/flags/defs.rs#L7620-L7636)
expands `-u` at the position it stands:
the first use calls `NoIgnore.update`,
the second calls `Hidden.update`,
the third `Binary.update`,
and the count is refused past three:

```rust
        args.unrestricted = args.unrestricted.saturating_add(1);
        anyhow::ensure!(
            args.unrestricted <= 3,
            "flag can only be repeated up to 3 times"
        );
```

Earlier reading that was wrong:
`--no-ignore-vcs`'s help text says it "implies --no-ignore-parent for source control ignore files",
which suggests the flag reaches only `.gitignore` and parent rules.
The file that disproves that is the one measured here:
`.git/info/exclude` and git's global ignore file are dropped too,
because the traversal builds those two options from the vcs switch as well.

## Verification

Version under test:
ripgrep 16.0.0 at commit `669cb4c755db20b26c3af3d923c042ae224c7496`,
the build `/usr/bin/rg` prints no revision and the toolchain build prints `(rev 669cb4c755)`.

The fixture is one repository root with one rule file per place:

- `repository/.ignore` holds `dot-ignored.txt`;
- `repository/.gitignore` holds `vcs-ignored.txt`;
- `repository/.git/info/exclude` holds `exclude-ignored.txt`;
- `$HOME/.config/git/ignore` holds `global-ignored.txt`;
- the rule file named on the command line holds `files-ignored.txt`;
- the parent folder's `.ignore` holds `parent-ignored.txt`;
- and `repository/.hidden-marker.txt` is hidden by its name alone.

Each marked file holds `needle`,
and `repository/plain.txt` matches no rule,
so one `rg --files` run prints a marked file exactly when the place that hides it was not in force.

```sh
# in <fixture>/repository, with HOME=<fixture>/home and no RIPGREP_CONFIG_PATH
rg --files
# files-ignored.txt
# plain.txt

rg --files --ignore-file=../ignore-rules.txt --no-ignore-vcs
# exclude-ignored.txt
# global-ignored.txt
# plain.txt
# vcs-ignored.txt

rg --files --ignore-file=../ignore-rules.txt --no-ignore-exclude
# exclude-ignored.txt
# plain.txt

rg --files --ignore-file=../ignore-rules.txt --no-ignore-files
# files-ignored.txt
# plain.txt

rg --files --no-ignore-files
# files-ignored.txt
# plain.txt

rg --files --ignore-file=../ignore-rules.txt --no-ignore-dot
# dot-ignored.txt
# parent-ignored.txt
# plain.txt

rg --files --ignore-file=../ignore-rules.txt --no-ignore-vcs --ignore-exclude
# exclude-ignored.txt
# global-ignored.txt
# plain.txt
# vcs-ignored.txt

rg --files -uuuu
# rg: error parsing flag -u: flag can only be repeated up to 3 times
# [status 2]
```

Rules that work cleanly:
one flag,
one source,
for `--no-ignore-dot`,
`--no-ignore-exclude`,
`--no-ignore-global`,
`--no-ignore-parent` and `--hidden`,
and for every one of them the pairing above holds.

Rules that do not:
`--no-ignore-vcs` (three sources at once),
`--no-ignore-dot` (two,
because of the parent folder's `.ignore`),
`--no-ignore-files` with no rule file (none),
`--no-ignore-vcs --ignore-exclude` (the exclude source stays off),
and four `-u` uses (refused).

The full catalog is the crate's own table,
`package/search-shadow/cli/tests/widening_flag_pairs/table.json`:
631 rows,
one per `rg --files` run,
covering every flag above alone and every ordered pair of two of them,
once with the rule file named and once without it for the two `files` flags,
and once with a ripgrep configuration file in front of the command line.
It was written by `tests/widening_flag_pairs/measure_the_widening_flag_pairs.ts` beside it,
which records the version,
the revision and the command that measures it again.
`src/widening_flag_pair_tests.rs` holds the walk reader of `src/policy.rs` against those rows.

## Verified workarounds

### Model the traversal's own switches, not one per source

A consumer that must decide whether a walk is wide should keep the switches ripgrep's parser sets
(`hidden`,
`no_ignore_dot`,
`no_ignore_exclude`,
`no_ignore_files`,
`no_ignore_global`,
`no_ignore_parent`,
`no_ignore_vcs`),
each written by the last flag for it,
and derive the wide *parts* with the three conjunctions above.

`package/search-shadow/cli/src/policy.rs` does exactly that in `widened_parts_of`.
Tradeoff:
the derived answer is only as right as its reading of the traversal,
so it needs a measurement per part;
this repository's answer is the 631-row table in section `Model the traversal's own switches, not one per source`,
and the part a row cannot observe (the `files` source when no rule file is named) is held by
the source and by the row's own printed marks rather than by a mark of its own.

### Name the rule file's switch only beside a named rule file

A consumer that refuses `rg --no-ignore-files needle` for being a wide walk refuses a bounded search.
The guard is to treat that switch as widening only when an `--ignore-file` word stands in the run's words,
the configuration file's included.
Tradeoff:
a rule file named in a configuration file the consumer cannot read makes it unable to say,
so it has to decline the decision rather than guess,
which is what `src/rg_config.rs` already does for an unreadable file.

### Restore git's three sources with `--ignore-vcs`

`--ignore-vcs` puts back `.gitignore`,
the repository's `.git/info/exclude` and git's global ignore file in one word,
because it clears the switch all three read:
measured,
`rg --files --ignore-file=../ignore-rules.txt --no-ignore-vcs --ignore-vcs` prints `plain.txt` alone.
Tradeoff:
`--ignore-exclude` and `--ignore-global` cannot restore either of the two on their own
while `--no-ignore-vcs` still stands,
so a script that wants one of them back has to undo the vcs switch too.

## What does not work

- `--no-ignore-vcs --ignore-exclude`,
  expecting the exclude source back.
  Measured:
  the run prints what `--no-ignore-vcs` alone prints.
- `--no-ignore-vcs --no-ignore-parent --ignore-parent`,
  expecting the parent folder's rules back.
  Measured:
  the run prints what `--no-ignore-vcs` alone prints,
  because the parent folder's `.ignore` rules still need `.ignore` files read.
- `--no-ignore-files` alone,
  expecting a wider walk.
  Measured:
  nothing changes,
  because no rule file is named for the switch to stop.
- `--no-ignore-dot --ignore-parent`,
  expecting the parent folder's `.ignore` rules back.
  Measured:
  `dot-ignored.txt` and `parent-ignored.txt` are both printed;
  `--ignore-dot` is the word that brings those rules back,
  whatever `--ignore-parent` says.
- Four `-u` uses.
  ripgrep refuses the arguments before walking anything;
  there is no wider walk to measure.

## Upstream filing decision

Nothing to file.
The behaviour is the traversal's own design,
and two of its three implications are stated in the help text:
the `files` source's read is inside `if !self.no_ignore_files`,
and `--no-ignore-vcs`'s help text names the parent implication.
The exclude and global implications are not in the help text,
but they are the same one-line design decision in `walk_builder`,
not a defect a maintainer would act on.

The six-constraint check,
walked for the record:

1. Is it upstream's fault?
   No:
   the options are built that way on purpose,
   and the flags' own help describes the switches as filter settings rather than as one source each.
2. Can upstream fix it?
   It could,
   by giving `--no-ignore-exclude` and `--no-ignore-global` their own traversal options,
   but that is a behaviour change and not a fix of a fault.
3. Are they supporting this use case?
   Yes:
   `--no-ignore-vcs` is documented as a way to stop git's rules,
   and issue 2744
   ("Include --no-ignore-files in --unrestricted option?",
   closed as wontfix) shows the maintainer's position on the `files` switch is deliberate.
4. Would the repository welcome the contribution?
   No rule against it was found,
   and none was needed:
   constraint 1 already fails.
5. Will they likely fix it?
   No signal,
   and no defect.
6. Have we prototyped a minimal fix?
   Not applicable:
   there is nothing to fix.

Searches run on this machine,
2026-12-01:
`gh search issues --repo BurntSushi/ripgrep` and `gh search prs --repo BurntSushi/ripgrep`
for `no-ignore-vcs`,
`no-ignore-files` and `git_exclude no-ignore-vcs`,
open and closed.
No thread reports the exclude or global implication as a bug;
issue 1509 (closed,
wontfix,
"Ignore VCS" + "search hidden" flags include the .git directory)
and issue 2744 are the nearest threads and say something else.
`.out-of-scope/` holds no entry for ripgrep or for search tools.

Unapproved and non-final.
