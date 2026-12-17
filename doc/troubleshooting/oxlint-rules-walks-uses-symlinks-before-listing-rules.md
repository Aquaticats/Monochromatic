# Oxlint 1.97.0 --rules walks every uses/ symlink path before printing its rule list, so it never ends in this checkout

`oxlint --rules` in this repository's checkout prints nothing and runs without end.
The rule table needs no linted file,
yet Oxlint drains its whole directory walk before it answers `--rules`,
and the walk follows the cycle-free `uses/` symlink folders whose paths expand to billions.

Unapproved and non-final:
this record states what was measured and read on 2026-12-15 by the run in this worktree,
and only the project owner declares completion.
This revision cites no owner acceptance,
rejection or requested edits.
Open:
the upstream comment draft in section `Oxlint 1.97.0 --rules walks every uses/ symlink path before printing its rule list, so it never ends in this checkout` was not posted,
no fix prototype was built because this work compiles nothing,
and no reproduction repository was created.

Since 2026-12-17 the file `.eslintignore` at the top of this repository keeps every run of Oxlint from this walk
(section `Keep a file .eslintignore at the top of the repository`).
What follows describes a checkout without that file.

## Symptom

The incident that opened this investigation,
reported on 2026-12-15,
had two copies of `oxlint --rules` each use a whole processor for 59 minutes and print nothing.
This page did not re-run at 59 minutes:
every run in the checkout below was bounded at 20 seconds and ended by process number.

With the installed Oxlint 1.97.0,
a `--rules` run at the checkout root printed no output in 20 seconds and was killed at the bound,
status 137,
as were ordinary lint runs of the repository root and of `package/git-policy/cli/src`.
The same command in an empty folder printed 897 lines in 0.711 seconds,
including the first line:

```text
## Rules (889 total, 111 enabled)
```

A ten-second `strace -f -e trace=openat` sample of `--rules` in the checkout,
with the traced process under a one-core CPU quota,
recorded 127,395 `openat` calls:

- 105,017 contained `package/git-policy/cli/src`,
- 73,388 contained two or more `uses/` path segments.

A second ten-second sample,
of ordinary lint of `package/git-policy/cli/src`,
recorded 61,464 `openat` calls,
of which 61,386 contained that folder path and 41,577 contained two or more `uses/` segments.

### The same with --print-config

`oxlint --print-config` without a path does the same in this checkout.
On 2026-12-17 an agent's run of it had printed nothing after 22 minutes and was ended by process number.
Measured the same day with the installed Oxlint 1.98.0:

- in the checkout,
  no path:
  no output in 20 seconds,
  status 124 at the bound;
- in an empty folder:
  status 0,
  0.361 s,
  160 lines;
- in the checkout with one source file as the path:
  status 0,
  1.753 s,
  963 lines;
- in the checkout with `--ignore-pattern '**/uses'`:
  status 0,
  3.399 s,
  963 lines.

So the workarounds of section `Verified workarounds` hold for it too,
and naming one file keeps the repository's own settings in what it prints.

## Root cause

### Version under test

The installed package is `oxlint` 1.97.0;
`oxlint --version` prints `Version: 1.97.0`.
Its source is the oxc tag `oxlint_v1.97.0`,
commit `574b02ecbd6084c438b4b07d73afa7cae43c514c`.
The directory walker is `ignore` 0.4.33,
the version named by that tag's `Cargo.lock`,
whose source is tag `ignore-0.4.33`,
commit `3fce3b5bb0236da2df6d99672afb8a719642eca7`.

The newest release checked on 2026-12-15 is `oxlint` 1.98.0,
tag `oxlint_v1.98.0`,
commit `0c45df6e8cde88bdeaef432ace6b00620420135a`.
Its source keeps the same order and the same walker settings,
as the section "The newest release still does it" shows.

### The walk runs before --rules is answered

[`apps/oxlint/src/lint.rs:217-218`][lint-walk-197] builds and drains the walker
before the `list_rules` check at [`apps/oxlint/src/lint.rs:346-348`][lint-list-rules-197]:

```rust
// apps/oxlint/src/lint.rs:217-218 (oxlint 1.97.0)
let walker = Walk::new(&paths, &self.cwd, &ignore_options, override_builder);
let mut paths = walker.paths();
```

```rust
// apps/oxlint/src/lint.rs:346-348 (oxlint 1.97.0)
if self.options.list_rules && !misc_options.print_config {
    return crate::mode::run_rules(&lint_config, &output_formatter, stdout);
}
```

The nested-config search already knows that `--rules` does not lint files
and excludes itself there at [`apps/oxlint/src/lint.rs:243-249`][lint-nested-197]:

```rust
// apps/oxlint/src/lint.rs:243-249 (oxlint 1.97.0)
let search_for_nested_configs = !disable_nested_config &&
    // If the `--config` option is explicitly passed, we should not search for nested config files
    // as the passed config file takes absolute precedence.
    basic_options.config.is_none() &&
    !misc_options.print_config &&
    !self.options.list_rules &&
    config_discovery().nested_configs();
```

But the walk above that stays unconditional.
The rule table itself reads only the resolved configuration and the formatter,
never a collected path,
as [`apps/oxlint/src/mode/rules.rs:6-22`][rules-run-197] shows:

```rust
// apps/oxlint/src/mode/rules.rs:6-22 (oxlint 1.97.0)
/// If the user requested `--rules`, print a CLI-specific table that
/// includes an "Enabled?" column based on the resolved configuration.
pub fn run_rules(
    lint_config: &Config,
    output_formatter: &OutputFormatter,
    stdout: &mut dyn std::io::Write,
) -> CliRunResult {
    // Build the set of enabled builtin rules from the resolved config.
    let enabled: FxHashSet<(&str, &str)> =
        lint_config.rules().iter().map(|(rule, _)| (rule.plugin_name(), rule.name())).collect();

    if let Some(output) = output_formatter.all_rules(enabled) {
        print_and_flush_stdout(stdout, &output);
    }

    CliRunResult::None
}
```

So `--rules` pays for the full walk and then uses none of its result.
The same order exists in 1.98.0:
[`lint.rs:216-217`][lint-walk-198] drains the walker before
[`lint.rs:345-347`][lint-list-rules-198] answers `list_rules`.

### What the walk looks for

The walk is built from the command-line paths,
or from the current directory when no path is given,
as [`apps/oxlint/src/walk.rs:88-115`][walk-builder-197] shows.
`configure_walk_builder` enables hidden files,
gitignore handling and parent lookup,
but no setting there prunes a directory by name
([`crates/oxc_config/src/walk.rs:16-35`][oxc-config-walk-197]).
The call then unconditionally turns on link following and parallel threads:

```rust
// apps/oxlint/src/walk.rs:110-114 (oxlint 1.97.0)
let inner = configure_walk_builder(&mut inner, has_vcs_boundary)
    .follow_links(true)
    // Use the same thread count as rayon (controlled by `--threads`)
    .threads(rayon::current_num_threads())
    .build_parallel();
```

Every visited entry is tested by `is_wanted_entry`,
at [`apps/oxlint/src/walk.rs:132-150`][walk-wanted-197]:

```rust
// apps/oxlint/src/walk.rs:132-150 (oxlint 1.97.0)
fn is_wanted_entry(dir_entry: &DirEntry, extensions: &Extensions) -> bool {
    let Some(file_type) = dir_entry.file_type() else { return false };
    #[expect(
        clippy::filetype_is_file,
        reason = "non-regular files like named pipes can block indefinitely on open"
    )]
    if !file_type.is_file() {
        return false;
    }
    let Some(file_name) = dir_entry.path().file_name() else { return false };
    let file_name = file_name.to_string_lossy();
    let file_name = file_name.as_ref();
    if [".min.", "-min.", "_min."].iter().any(|e| file_name.contains(e)) {
        return false;
    }
    let Some(extension) = dir_entry.path().extension() else { return false };
    let extension = extension.to_string_lossy();
    extensions.0.contains(&extension.as_ref())
}
```

The default extension list is `Extensions::default()`,
which wraps `LINTABLE_EXTENSIONS`
([`apps/oxlint/src/walk.rs:13-21`][walk-extensions-197]).
That list is `VALID_EXTENSIONS` (`js`,
`mjs`,
`cjs`,
`jsx`,
`ts`,
`mts`,
`cts`,
`tsx`,
at [`crates/oxc_span/src/source_type.rs:103`][valid-ext-197])
plus `vue`,
`astro` and `svelte`
([`crates/oxc_linter/src/loader/partial_loader/mod.rs:18-25`][lintable-ext-197]).

A directory entry is not itself wanted,
but the walker still visits it and descends into it.
So `--rules` walks the whole tree looking for lintable JavaScript and TypeScript files,
and a directory chain of symlinks is traversed even when it contains no such file.

### Following links is Oxlint's own choice

`follow_links(true)` is set in Oxlint's walker.
In the same tag,
Oxfmt's walker sets the opposite with a reason
at [`apps/oxfmt/src/cli/walk.rs:419-425`][oxfmt-walk-197]:

```rust
// apps/oxfmt/src/cli/walk.rs:419-425 (oxlint 1.97.0 tree)
configure_walk_builder(&mut inner, has_vcs_boundary)
    // Do not follow symlinks like Prettier does.
    // See https://github.com/prettier/prettier/pull/14627
    .follow_links(false)
    // Use the same thread count as rayon (controlled by `--threads`)
    .threads(rayon::current_num_threads())
    .build_parallel()
```

The `ignore` crate then re-stats a symlink entry as its target and descends when the target is a directory,
at [`ignore/src/walk.rs:1887-1901`][ignore-follow]:

```rust
// ignore 0.4.33, crates/ignore/src/walk.rs:1887-1901
let is_symlink = dent.file_type().map_or(false, |ft| ft.is_symlink());
if self.follow_links && is_symlink {
    let path = dent.path().to_path_buf();
    dent = match DirEntryRaw::from_path(depth, path, true) {
        Ok(dent) => DirEntry::new_raw(dent, None),
        Err(err) => {
            return self.visitor.visit(Err(err));
        }
    };
    if dent.is_dir() {
        if let Err(err) = check_symlink_loop(ig, dent.path(), depth) {
            return self.visitor.visit(Err(err));
        }
    }
}
```

Its loop check compares the target only with the directory's own ancestors,
at [`ignore/src/walk.rs:2038-2059`][ignore-loop]:

```rust
// ignore 0.4.33, crates/ignore/src/walk.rs:2038-2059
fn check_symlink_loop(
    ig_parent: &Ignore,
    child_path: &Path,
    child_depth: usize,
) -> Result<(), Error> {
    let hchild = Handle::from_path(child_path).map_err(|err| {
        Error::from(err).with_path(child_path).with_depth(child_depth)
    })?;
    for ig in ig_parent.parents().take_while(|ig| !ig.is_absolute_parent()) {
        let h = Handle::from_path(ig.path()).map_err(|err| {
            Error::from(err).with_path(child_path).with_depth(child_depth)
        })?;
        if hchild == h {
            return Err(Error::Loop {
                ancestor: ig.path().to_path_buf(),
                child: child_path.to_path_buf(),
            }
            .with_depth(child_depth));
        }
    }
    Ok(())
}
```

It bounds cycles only.
A cycle-free fan-out is followed once for every distinct path through it.

### What the tree expands to

On 2026-12-15,
in this checkout at commit `663c8914892ac4662c959567b817fa29f5d4b47a`,
reading the symlink entries with `readdir` and `readlink`,
without following them,
and summing per-folder path counts over the cycle-free graph,
gave:

- 569 directories under `package/git-policy/cli/src`,
- 2,526 symlink entries,
  all pointing to directories inside that tree,
- no cycle,
- 4,120,828,602 distinct directory paths,
- the widest folder reached by 442,491,085 of those paths:
  `waits_logs_names_and_checksums_used_everywhere/text_time_and_records_written_like_javascript`.

The ordinary-lint side of the same walker
is recorded in
[`oxlint-walks-uses-symlinks-that-config-ignore-patterns-cannot-prune.md`](oxlint-walks-uses-symlinks-that-config-ignore-patterns-cannot-prune.md).

### Why the config's ignorePatterns cannot stop this walk

The repository's shared Oxlint config,
spread by `oxlint.config.ts`,
already carries `**/uses` in `ignorePatterns`,
with a comment saying it keeps Oxlint from descending into symlink chains,
at `package/config/oxlint/src/config-base.ts:63-72`.
That entry is applied only after the walk,
to the finished path list,
at [`apps/oxlint/src/lint.rs:350-361`][lint-ignore-matcher-197]:

```rust
// apps/oxlint/src/lint.rs:350-361 (oxlint 1.97.0)
let ignore_matcher = LintIgnoreMatcher::new(
    &root_config.ignore_patterns,
    // Without a config file there are no patterns and the root is never consulted,
    // so the CWD fallback is an arbitrary placeholder.
    root_config.dir().unwrap_or(&self.cwd),
    nested_ignore_patterns,
);

let files_to_lint = paths
    .into_iter()
    .filter(|path| !ignore_matcher.should_ignore(Path::new(path)))
    .collect::<Vec<Arc<OsStr>>>();
```

The CLI flag `--ignore-pattern` takes the earlier path:
it becomes an `ignore` crate override before the walk,
at [`apps/oxlint/src/lint.rs:128-141`][lint-overrides-197],
with the leading `!` inverting the glob's sense
([`ignore/src/overrides.rs:136-145`][ignore-overrides]).
The override reaches the walker at [`apps/oxlint/src/walk.rs:101-107`][walk-overrides-197]:

```rust
// apps/oxlint/src/walk.rs:101-107 (oxlint 1.97.0)
if !options.no_ignore {
    inner.add_custom_ignore_filename(&options.ignore_path);

    if let Some(override_builder) = override_builder {
        inner.overrides(override_builder);
    }
}
```

Inside the walker,
overrides are checked before ignore files and their match stops the entry immediately
([`ignore/src/dir.rs:511-524`][ignore-dir-matched]).
A skipped directory is never queued as work,
as [`ignore/src/walk.rs:1902-1906`][ignore-walk-skip] shows.
That is why `--ignore-pattern '**/uses'` prunes the walk while the config entry cannot.
The repository's lint wrapper already forwards that flag for lint tasks,
at `package/monorepo-task/core-exec/src/oxlint-wrapper.ts:89-92`,
with a comment naming Oxlint 1.97.0's behavior;
a bare `oxlint --rules` does not pass through that wrapper.

## Verification

All checkout runs on 2026-12-15 were bounded at 20 seconds and run through
`systemd-run --user --scope --slice=agent-work.slice --expand-environment=no`
with CPU and memory properties.
The bound was `timeout --signal=KILL 20s`;
status 137 means the bound killed the process.
The trace runs captured `strace`'s process number from `$!`,
sent `SIGKILL` to that number after ten seconds,
and used `--kill-on-exit` so the tracee ended too.
No Oxlint process started by this work remained.

### Version under test

- Installed npm package `oxlint` 1.97.0,
  `oxlint --version` prints `Version: 1.97.0`,
  source tag `oxlint_v1.97.0`,
  commit `574b02ecbd6084c438b4b07d73afa7cae43c514c`.
- Newest release `oxlint` 1.98.0,
  standalone binary `oxlint-x86_64-unknown-linux-gnu`,
  release asset sha256 `d2164b6549c2caf308ea755ca5aeab486fe7a0132e1bdc7f29d5f9423d1c559f`,
  binary sha256 `9e5a9fd4119f2b0bb18f0bdd7491b21f41aa80f02b1ee211adb3195120334f67`,
  `--version` prints `Version: 1.98.0`,
  source tag `oxlint_v1.98.0`,
  commit `0c45df6e8cde88bdeaef432ace6b00620420135a`.

### Harness

Run from the worktree root:

```sh
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  --property=CPUQuota=200% --property=MemoryMax=2G --quiet -- \
  timeout --signal=KILL 20s node ./node_modules/oxlint/bin/oxlint --rules
```

A trace run,
bounded at ten seconds inside the 20-second run:

```sh
strace --quiet --kill-on-exit -f -e trace=openat -o trace.log \
  node ./node_modules/oxlint/bin/oxlint --rules &
trace_pid=$!
sleep 10
kill -KILL "$trace_pid"
```

### Patterns that complete cleanly

- `oxlint --rules` in an empty folder,
  Oxlint 1.97.0:
  status 0,
  0.711 s,
  897 lines,
  first line `## Rules (889 total, 111 enabled)`.
- `oxlint --rules` in an empty folder,
  Oxlint 1.98.0 standalone:
  status 0,
  0.321 s,
  897 lines,
  first line `## Rules (889 total, 111 enabled)`.
- `oxlint --rules /path/to/an-empty-directory`
  from the checkout root,
  Oxlint 1.97.0:
  status 0,
  1.759 s,
  897 lines,
  first line `## Rules (889 total, 404 enabled)`.
- `oxlint --rules package/git-policy/cli/src/main.rs` from the checkout root,
  Oxlint 1.97.0:
  status 0,
  2.131 s,
  897 lines,
  first line `## Rules (889 total, 404 enabled)`.
- `oxlint --rules --ignore-pattern '**/uses'` from the checkout root,
  Oxlint 1.97.0:
  status 0,
  3.636 s,
  897 lines,
  first line `## Rules (889 total, 404 enabled)`.
  Traced,
  the same run took 8.533 s,
  recorded 3,721 `openat` calls,
  and zero paths under an `/uses/` folder.
- `oxlint package/monorepo-task/core-exec/src/oxlint-wrapper.ts`
  from the checkout root,
  Oxlint 1.97.0:
  status 0,
  2.319 s,
  no output.
  Traced,
  it took 10.913 s,
  recorded 3,118 `openat` calls,
  zero paths under an `/uses/` folder,
  and opened the named file.

### Patterns that fail or do not finish

Every result here is status 137 at the 20-second bound with empty stdout and stderr.

- `oxlint --rules` from the checkout root,
  Oxlint 1.97.0:
  killed at 20.107 s,
  0 lines.
- `oxlint --rules --disable-nested-config` from the checkout root,
  Oxlint 1.97.0:
  killed at 20.684 s,
  0 lines.
- `oxlint --rules --config <empty JSON object>` from the checkout root,
  Oxlint 1.97.0:
  killed at 20.148 s,
  0 lines.
- `oxlint --rules --config <JSON `{ "ignorePatterns":
  ["**/uses"] }`>` from the checkout root,
  Oxlint 1.97.0:
  killed at 20.292 s,
  0 lines.
- Ordinary lint `oxlint .` from the checkout root,
  Oxlint 1.97.0:
  killed at 20.227 s,
  0 output.
- Ordinary lint `oxlint package/git-policy/cli/src` from the checkout root,
  Oxlint 1.97.0:
  killed at 20.299 s,
  0 output.

### The newest release still does it

- Oxlint 1.98.0 standalone with `--rules --config <empty JSON object>` in the checkout:
  status 137 at 20.242 s,
  0 lines.
- Oxlint 1.98.0 standalone with `--rules --config <empty JSON object> --ignore-pattern '**/uses'`:
  status 0,
  3.296 s,
  897 lines,
  first line `## Rules (889 total, 111 enabled)`.
- Oxlint 1.98.0 standalone with `--rules` and no `--config` in the checkout:
  killed at 20.357 s,
  0 lines.
  The standalone binary cannot load the repository's TypeScript config;
  with `--ignore-pattern '**/uses'` the same run reached that config parse in 0.840 s
  and printed `Failed to parse oxlint configuration file.`.
  The hang therefore happens before config parsing,
  and the JSON-config runs in section `The newest release still does it` reach the same walk with a parseable config.
- Source at tag `oxlint_v1.98.0` keeps the walk before the `--rules` answer
  ([`lint.rs:216-217`][lint-walk-198],
  [`lint.rs:345-347`][lint-list-rules-198])
  and keeps `.follow_links(true)`
  ([`walk.rs:112-116`][walk-follow-198]).

## Verified workarounds

Each was run as written,
the first on 2026-12-17 and the others on 2026-12-15.
None changes a linter setting of this repository.

### Keep a file .eslintignore at the top of the repository

```text
**/uses
```

Oxlint hands the walker an ignore file by name,
`--ignore-path`,
which is `.eslintignore` when nobody names one
(`inner.add_custom_ignore_filename(&options.ignore_path)`,
quoted in section `Why the config's ignorePatterns cannot stop this walk`).
The walker reads it in each folder and in the folders over the start,
so the links are left out before they are followed,
whoever starts Oxlint and with whatever arguments.

Measured on 2026-12-17 with Oxlint 1.98.0:

- at the top of the checkout,
  `--print-config`:
  no output in 20 seconds without the file,
  1.7 s and 963 lines with it;
- `--rules` there:
  1.8 s and 897 lines;
- the same two from `package/git-policy/cli` and its `src`:
  1.1 s and 1.4 s;
- an ordinary lint of `package/watch-restart/cli/src`:
  the same findings before and after;
- in a small tree with the same kind of links,
  a lint of the whole folder ended in 0.2 s with every file found once,
  and did not end in 8 s without the file.

A file `.ignore` with the same pattern does not help.
Tradeoffs:

- the name is ESLint's,
  which this repository does not use,
  so the file says in its first lines who reads it;
- a real source folder called `uses` would be skipped,
  as with the settings' own entry;
- `--ignore-path` with another file,
  and `--no-ignore`,
  switch it off.

### Pass `--ignore-pattern '**/uses'` to the invocation

```sh
node ./node_modules/oxlint/bin/oxlint --rules --ignore-pattern '**/uses'
```

This prunes the symlink folders in the walker,
finishes in 3.636 s on 1.97.0 and 3.296 s on 1.98.0 with a JSON config,
and keeps the repository config's 404 enabled rules on 1.97.0.
Tradeoffs:

- the pattern is a name,
  so any real source folder called `uses` is skipped too,
- `--no-ignore` disables it along with Oxlint's other ignore sources,
- it reaches only callers that pass it,
  so a bare `--rules` invocation has to repeat it,
- the config `**/uses` entry is still needed for the post-walk filter.

### Pass one file or an empty directory as PATH

```sh
node ./node_modules/oxlint/bin/oxlint --rules package/git-policy/cli/src/main.rs
node ./node_modules/oxlint/bin/oxlint --rules /path/to/an-empty-directory
```

Both ran from the checkout root,
so the root config was still resolved and the table reported 404 enabled rules.
The single file test finished in 2.131 s;
the empty directory test finished in 1.759 s.
Tradeoffs:

- the path must be a file or a directory with no symlink fan-out;
  passing a folder that holds the `uses/` links still expands the same walk,
- the chosen file must exist,
  and passing an unrelated path in a script is opaque and needs a note,
- a path whose root is a gitignored directory is filtered by the separate
  `--rules` gitignored-root behavior tracked in issue #29589.

### Run it in an empty folder

```sh
cd /path/to/an-empty-directory
node /path/to/checkout/node_modules/oxlint/bin/oxlint --rules
```

This finished in 0.711 s on 1.97.0 and 0.321 s on 1.98.0.
Tradeoff:

- no repository config is found,
  so the table's enabled count is the default 111 rather than the repository's 404,
  and plugin rules are not in the resolved set.

## What does not work

- The config `ignorePatterns: ["**/uses"]` entry alone:
  the repository config already holds it at `package/config/oxlint/src/config-base.ts:72`,
  and the plain checkout `--rules` run still hung at 20 seconds.
  A separate JSON config holding only that entry also hung at 20.292 s on 1.97.0.
- `--disable-nested-config`:
  killed at 20.684 s.
- `--config <empty JSON object>`:
  killed at 20.148 s.
- Ordinary lint of the repository or of `package/git-policy/cli/src`:
  both took the same walk and were killed at 20 seconds.
- The same walk happens with `--rules` in 1.98.0,
  so upgrading to the newest release is not a workaround.

## Upstream filing decision

### `.out-of-scope/` check

`rg -n -i 'oxc|oxlint' .out-of-scope/*.md` on 2026-12-15 returned passing mentions in
`lightningcss.md`,
`low-impact-typescript-formatting.md` and
`typescript-project-references.md`,
and no entry for Oxc,
Oxlint,
walker traversal,
symlinks or ignore handling.
No exemption applies.

### Duplicate search and work in progress

All on 2026-12-15,
against `oxc-project/oxc`:

- `gh search issues --repo oxc-project/oxc -- '<query>'` returned nothing for each of:
  `--rules symlink`,
  `--rules hang`,
  `--rules never finishes`,
  `follow symlinks`,
  `symlink walk`,
  `ignorePatterns symlink`,
  `walker symlink`,
  `uses symlink`.
- The same search returned unrelated hits for:
  `--rules walk` (#31130,
  #27602),
  `--rules slow` (#30586,
  #26095),
  and `follow_links` (#30853,
  closed,
  named pipe).
- `gh search prs --repo oxc-project/oxc -- '<query>'`:
  `--rules` returned #29608 and #30458 as the relevant open work,
  among docs and feature PRs;
  `follow symlinks` returned #12048 (merged,
  2025-07-03),
  #13606,
  #23824 and #27322;
  `ignorePatterns` returned #24339,
  #24341,
  #24286,
  #24908,
  #25356,
  #25357 and #27307,
  among others,
  none about traversal cost;
  `walker prune` returned nothing;
  `symlink` returned #30855 and oxfmt symlink PRs.
- Near miss:
  #29589 (open) is `--rules` fails with `No files found to lint` inside a gitignored folder,
  fixed by skipping file discovery.
  Its cause is the early return before the `--rules` answer,
  not the walk's expansion.
- Work in progress:
  #29608 (open since 2026-11-15) wraps the gitignore walk-root check and the
  `Walk` call in an `if self.options.list_rules && !misc_options.print_config` branch
  that skips the walk for `--rules`;
  its diff would remove this hang too.
  #30458 (open since 2026-11-28) only skips `Walk::new` when `paths` is already empty,
  which does not happen in this checkout,
  so it would not fix this symptom.
  Neither PR has a comment about symlink walk;
  #29589 has one failed triage bot comment.
- Commits touching the code path:
  `apps/oxlint/src/lint.rs` latest at `cba4c31e75` and `c2d4d1641d` (2026-12-11,
  `--no-ignore` kinds),
  `4ba48f1b75` (2026-12-08) and
  `9116f9dc00` (2026-12-06,
  non-regular files);
  `apps/oxlint/src/walk.rs` latest at `c2d4d1641d`,
  `9116f9dc00`,
  `4c9ca72b5f` (2026-05-17) and
  `5851d2c425` (2025-07-03,
  always follow symlinks).
  The files are live and no issue or open pull request names this symlink walk.

### The six constraints

1.  Upstream's fault:
    yes,
    as behaviour rather than wording.
    `--rules` needs no file list
    ([`apps/oxlint/src/mode/rules.rs:6-22`][rules-run-197]),
    yet the walk is drained before the `list_rules` answer
    ([`lint.rs:217-218`][lint-walk-197],
    [`lint.rs:346-348`][lint-list-rules-197]).
    Oxlint itself chooses `.follow_links(true)`
    ([`walk.rs:110-114`][walk-follow-197]),
    unlike Oxfmt's `.follow_links(false)` in the same tag.
2.  Can upstream fix it:
    yes,
    by skipping the walk when `list_rules` is set,
    or by returning before the walk.
    #29608 already carries that shape of fix;
    no architecture blocker is involved.
3.  Are they supporting the case:
    yes.
    `--rules` is a documented CLI surface,
    it is expected to work in a checkout,
    and #29589 shows maintainers treating file discovery as unnecessary for it.
4.  Would the repo welcome our contribution:
    yes,
    with disclosure.
    `CONTRIBUTING.md` carries an "AI Usage Policy" that says
    "Please disclose AI usage",
    "You are responsible for all AI-generated issues or PRs you submit",
    "Low-quality or unreviewed AI content will be closed immediately",
    and repeated low-quality ("slop") PRs are banned without prior warning.
    A repository root and `.github` listing check found no trust or blocklist file.
5.  Will they likely fix it:
    likely.
    #29608 is open and already skips the walk for `--rules`;
    no won't-fix statement was found,
    and the walker files received merged changes in the last week of the tag's history.
6.  Prototyped a minimal fix:
    not by this work.
    The brief for this work says compiles nothing and do not build Oxlint,
    so no prototype was built or verified here.
    #29608's open diff already carries a minimal fix for the same skipped walk,
    and it remains unbuilt by this work.

### Risk to the poster

Oxc's `CONTRIBUTING.md` names AI-assisted filings directly:
disclosure is required,
low-quality or unreviewed content is closed,
and repeated low-quality submissions can be banned.
The triage workflow answers new issues and comments on issues,
and a maintainer can judge a report low-effort however thorough its evidence is.
Filing or commenting would carry the poster's account in front of that policy;
whether to post is the poster's decision,
not this document's.
This run posts nothing.

### Readiness check

Checked on 2026-12-15 against tag `oxlint_v1.97.0` and release `oxlint_v1.98.0`:

1.  Reproduce on the latest release and other lines:
    1.97.0 was run from npm and 1.98.0 from the official standalone release;
    both hang under `--rules` in this checkout.
    No older release line was run in this work.
2.  Prior art read:
    #12048 (always follow symlinks),
    #29589,
    #29608,
    #30458 and #30855;
    searches covered the other hits listed under duplicate search.
3.  Intake fit:
    the linter issue form asks for Oxlint version,
    command,
    config and what happened;
    the repository has no `.github/PULL_REQUEST_TEMPLATE.md`.
    The kept artifact is an additive comment on #29608,
    not a new issue.
4.  Automation:
    `.github/workflows/triage.yml` runs an Issue Triage job on issues and issue comments,
    but its condition excludes comments on pull requests;
    `.github/labeler.yml` labels changed files by path.
5.  Duplicate,
    work-in-progress and trust searches:
    run above on the same day;
    no VOUCHED or trust/blocklist file was found in the repository root or `.github`.
6.  Draft reproduction run exactly as written:
    not run as a standalone minimal reproduction;
    the checkout measurements cited in this page were run as written,
    and the kept comment draft has no standalone layout.
7.  Reproduction repository others can run:
    not created.
    This run posts nothing on GitHub and has no owner permission to create one.
8.  Verdict:
    do not post as-is by this work.
    Constraint 6 was not built here and readiness item 7 did not run;
    any future poster must re-run the reproduction and check #29608's state first.

### Additive comment draft on #29608, do not post as-is

Kept because it would add the symlink-walk symptom and affected-version data to the open
fix that already skips the walk for `--rules`.
Not fileable as-is in this work:
this run posts nothing,
no prototype was built here,
and no reproduction repository exists.

~~~md
Skipping the walk when `--rules` is requested also fixes a separate symptom from the
same dependence on file discovery:

In a checkout whose Rust source folders carry `uses/` symlink DAGs (569 directories,
2,526 cycle-free directory symlinks,
4,120,828,602 distinct directory paths on 2026-12-15),
`oxlint --rules` never returns on 1.97.0 or 1.98.0.
On 1.97.0 in that checkout,
every run bounded at 20 seconds with `SIGKILL` printed nothing and was killed at the bound,
while the same command in an empty folder printed 897 lines in 0.711 seconds.
The repository's shared Oxlint config already has `"**/uses"` in `ignorePatterns`,
which is applied after the walk, and `--ignore-pattern '**/uses'` finishes the run in 3.636 s
(the flag becomes a walker override).

Source trace at tag `oxlint_v1.97.0` (commit `574b02ecbd6084c438b4b07d73afa7cae43c514c`):
[`apps/oxlint/src/lint.rs:217`](https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L217-L218)
drains `Walk`,
[`apps/oxlint/src/lint.rs:346`](https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L346-L348)
answers `list_rules` afterwards,
and [`apps/oxlint/src/mode/rules.rs:8`](https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/mode/rules.rs#L6-L22)
uses no collected paths.
The walker turns on links at
[`apps/oxlint/src/walk.rs:110`](https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/walk.rs#L110-L115),
and `ignore` 0.4.33's loop check only compares a symlink target with its own ancestors
([`ignore/src/walk.rs:2038`](https://github.com/BurntSushi/ripgrep/blob/3fce3b5bb0236da2df6d99672afb8a719642eca7/crates/ignore/src/walk.rs#L2038-L2059)).
1.98.0 keeps the same order and `.follow_links(true)`
([`apps/oxlint/src/lint.rs:216`](https://github.com/oxc-project/oxc/blob/0c45df6e8cde88bdeaef432ace6b00620420135a/apps/oxlint/src/lint.rs#L216-L217),
[`apps/oxlint/src/lint.rs:345`](https://github.com/oxc-project/oxc/blob/0c45df6e8cde88bdeaef432ace6b00620420135a/apps/oxlint/src/lint.rs#L345-L347),
[`apps/oxlint/src/walk.rs:112`](https://github.com/oxc-project/oxc/blob/0c45df6e8cde88bdeaef432ace6b00620420135a/apps/oxlint/src/walk.rs#L112-L116)).

A comment here is not a new issue:
the open fix's skipped walk is the shape this symptom needs.
~~~

That draft is the poster's to re-evaluate,
and nothing in this document posts it.

[walk-extensions-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/walk.rs#L13-L21
[walk-builder-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/walk.rs#L88-L115
[lint-walk-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L217-L218
[lint-nested-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L243-L249
[lint-list-rules-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L346-L348
[lint-overrides-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L128-L141
[lint-ignore-matcher-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L350-L361
[walk-overrides-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/walk.rs#L101-L107
[walk-follow-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/walk.rs#L110-L115
[walk-wanted-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/walk.rs#L132-L150
[rules-run-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/mode/rules.rs#L6-L22
[lintable-ext-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/crates/oxc_linter/src/loader/partial_loader/mod.rs#L18-L25
[valid-ext-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/crates/oxc_span/src/source_type.rs#L103
[oxc-config-walk-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/crates/oxc_config/src/walk.rs#L16-L35
[oxfmt-walk-197]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxfmt/src/cli/walk.rs#L419-L425
[lint-walk-198]: https://github.com/oxc-project/oxc/blob/0c45df6e8cde88bdeaef432ace6b00620420135a/apps/oxlint/src/lint.rs#L216-L217
[lint-list-rules-198]: https://github.com/oxc-project/oxc/blob/0c45df6e8cde88bdeaef432ace6b00620420135a/apps/oxlint/src/lint.rs#L345-L347
[walk-follow-198]: https://github.com/oxc-project/oxc/blob/0c45df6e8cde88bdeaef432ace6b00620420135a/apps/oxlint/src/walk.rs#L112-L116
[ignore-follow]: https://github.com/BurntSushi/ripgrep/blob/3fce3b5bb0236da2df6d99672afb8a719642eca7/crates/ignore/src/walk.rs#L1887-L1901
[ignore-loop]: https://github.com/BurntSushi/ripgrep/blob/3fce3b5bb0236da2df6d99672afb8a719642eca7/crates/ignore/src/walk.rs#L2038-L2059
[ignore-overrides]: https://github.com/BurntSushi/ripgrep/blob/3fce3b5bb0236da2df6d99672afb8a719642eca7/crates/ignore/src/overrides.rs#L136-L145
[ignore-dir-matched]: https://github.com/BurntSushi/ripgrep/blob/3fce3b5bb0236da2df6d99672afb8a719642eca7/crates/ignore/src/dir.rs#L511-L524
[ignore-walk-skip]: https://github.com/BurntSushi/ripgrep/blob/3fce3b5bb0236da2df6d99672afb8a719642eca7/crates/ignore/src/walk.rs#L1902-L1906
