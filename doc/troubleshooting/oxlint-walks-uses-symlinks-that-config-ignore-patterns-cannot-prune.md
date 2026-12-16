# oxlint 1.97.0 walks every path a symlink folder expands to, because a config `ignorePatterns` entry only filters after the walk while `--ignore-pattern` prunes during it

One glob,
`**/uses`,
decides whether `oxlint` finishes a package in half a minute,
or never finishes it at all.
The difference is which surface carries the glob:
a configuration `ignorePatterns` entry cannot stop the directory walk,
while the `--ignore-pattern` flag can.

Unapproved and non-final:
this record states what was measured and read on 2026-12-10,
and only the project owner declares completion.

## Symptom

After Round 9C (`53a943d74d`) gave every Rust source folder a `uses/` folder of relative
directory symlinks (AGENTS.md `LYD`),
`mise run //package/git-policy/cli:lint:oxlint` stopped finishing.
The observed run printed nothing,
stayed at roughly 595% CPU,
and held open file descriptors whose paths sat under `src/.../uses/`,
still running after more than 77 minutes.
That measurement,
and the 38.0 s completion of the same package with the flag forwarded,
are recorded in the message of commit `444ecf75a0`.

The tree that triggers it has two properties together:

- a configuration file,
  `oxlint.config.ts` here,
  whose `ignorePatterns` names the folder the symlinks live in:
  `**/uses`,
  through `package/config/oxlint/src/config-base.ts`,
- folders holding relative directory symlinks to other folders in the same tree,
  with no cycle:
  2,473 links in 263 `uses/` folders over 569 directories,
  all under `package/git-policy/cli/src` at commit `444ecf75a0`.

Removing either property removes the symptom:
the first is what this repository asks for,
and the second is the layout it documents.

## Root cause

The two surfaces are read at different stages of one run,
and only the earlier stage can stop the walk.

All line numbers in section `Root cause` come from oxc at `574b02ecbd6084c438b4b07d73afa7cae43c514c`,
the tag `oxlint_v1.97.0`.

### The walk finishes before any config file is read

[`apps/oxlint/src/lint.rs:217`][lint-walk] builds and drains the walker,
and [`apps/oxlint/src/lint.rs:257`][lint-config-load] is where any config file is read:

```rust
// apps/oxlint/src/lint.rs:217 (oxlint 1.97.0)
let walker = Walk::new(&paths, &self.cwd, &ignore_options, override_builder);
let mut paths = walker.paths();
```

```rust
// apps/oxlint/src/lint.rs:257 (oxlint 1.97.0)
let config_result = config_loader.load_root_and_nested(
    &self.cwd,
    basic_options.config.as_ref(),
    &paths,
    search_for_nested_configs,
    &enable_plugins,
);
```

Everything a configuration says about ignoring paths arrives after the walk,
so it cannot shorten that walk.

### `--ignore-pattern` is a walker override, so it prunes

The flag becomes an `ignore` crate override before the walk is built,
as [`apps/oxlint/src/lint.rs:128-141`][lint-overrides] shows,
with the meaning of a leading `!` inverted as that crate documents it
([`ignore/overrides.rs:136-145`][ignore-overrides-add]):

```rust
// apps/oxlint/src/lint.rs:128 (oxlint 1.97.0)
let mut override_builder = None;

if !ignore_options.no_ignore {
    let mut builder = OverrideBuilder::new(&self.cwd);

    if !ignore_options.ignore_pattern.is_empty() {
        for pattern in &ignore_options.ignore_pattern {
            // Meaning of ignore pattern is reversed
            // <https://docs.rs/ignore/latest/ignore/overrides/struct.OverrideBuilder.html#method.add>
            let pattern = format!("!{pattern}");
            builder.add(&pattern).unwrap();
        }
    }
```

The override reaches the walker at [`apps/oxlint/src/walk.rs:101-107`][walk-overrides]:

```rust
// apps/oxlint/src/walk.rs:101 (oxlint 1.97.0)
if !options.no_ignore {
    inner.add_custom_ignore_filename(&options.ignore_path);

    if let Some(override_builder) = override_builder {
        inner.overrides(override_builder);
    }
}
```

Inside the walker,
overrides are consulted for every entry before any ignore file,
and a matching ignore glob stops the entry there ([`ignore/src/dir.rs:511-524`][ignore-dir-matched]):

```rust
// ignore 0.4.33, src/dir.rs
// Match against the override patterns. If an override matches
// regardless of whether it's whitelist/ignore, then we quit and
// return that result immediately. Overrides have the highest
// precedence.
if !self.inner.overrides.is_empty() {
    let mat = self
        .inner
        .overrides
        .matched(path, is_dir)
        .map(IgnoreMatch::overrides);
    if !mat.is_none() {
        return mat;
    }
}
```

A skipped entry is never queued as work,
so a skipped directory is never descended into.
The walk and its entry helper ask the same question:
[`ignore/src/walk.rs:1904-1906`][ignore-walk-skip],
and [`ignore/src/walk.rs:2085-2096`][ignore-walk-should-skip].

```rust
// ignore 0.4.33, src/walk.rs
// N.B. See analogous call in the single-threaded implementation about
// why it's important for this to come before the checks below.
if should_skip_entry(ig, &dent) {
    return WalkState::Continue;
}
```

### A config `ignorePatterns` entry is a matcher over collected paths

`ignorePatterns` never reaches the walker.
It is handed to `LintIgnoreMatcher` and applied to the finished path list,
after the walk has already paid for every path
([`apps/oxlint/src/lint.rs:350-361`][lint-filter]):

```rust
// apps/oxlint/src/lint.rs:350 (oxlint 1.97.0)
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

The matcher works on paths alone,
with no notion of a directory it could refuse to enter
([`crates/oxc_linter/src/config/ignore_matcher.rs:52-65`][matcher]):

```rust
// crates/oxc_linter/src/config/ignore_matcher.rs (oxlint 1.97.0)
pub fn should_ignore(&self, path: &Path) -> bool {
    // If a nested config matches, only use its ignore patterns (do not fall back to base)
    for (ignore, root) in &self.nested {
        if path.starts_with(root) {
            return ignore
                .as_ref()
                .is_some_and(|gi| gi.matched_path_or_any_parents(path, false).is_ignore());
        }
    }
    self.base.as_ref().is_some_and(|base| {
        path.starts_with(base.path())
            && base.matched_path_or_any_parents(path, false).is_ignore()
    })
}
```

So the entry keeps its correctness half:
files under `uses/` are never linted.
It loses the half that matters here,
which is not walking them.

### The walker follows directory symlinks

The walker turns symlink following on unconditionally
([`apps/oxlint/src/walk.rs:110-112`][walk-follow]):

```rust
// apps/oxlint/src/walk.rs:110 (oxlint 1.97.0)
let inner = configure_walk_builder(&mut inner, has_vcs_boundary)
    .follow_links(true)
    // Use the same thread count as rayon (controlled by `--threads`)
    .threads(rayon::current_num_threads())
    .build_parallel();
```

`configure_walk_builder` is the set of rulings Oxlint shares with Oxfmt,
and none of them prunes a directory by name
([`crates/oxc_config/src/walk.rs:16-35`][oxc-config-walk]):

```rust
// crates/oxc_config/src/walk.rs (oxlint 1.97.0)
pub fn configure_walk_builder(
    builder: &mut WalkBuilder,
    has_vcs_boundary: bool,
) -> &mut WalkBuilder {
    builder
        // Include hidden files to lint|format; VCS directories are skipped by each tool
        .hidden(false)
        // Ignore generic `.ignore` files
        .ignore(false)
        // Ignore the user's global gitignore
        .git_global(false)
        // Respect repository-local (nested) `.gitignore` files
        .git_ignore(true)
        // Also look up parent directories
        .parents(true)
        // Respect `$GIT_COMMON_DIR/info/exclude` as well
        .git_exclude(true)
        // Parent `.gitignore` lookup stops at the repository boundary when targets are inside a repo
        .require_git(has_vcs_boundary)
}
```

The `ignore` crate re-stats a symlink and treats the target as the entry,
so a symlink to a directory is descended into like the directory itself
([`ignore/src/walk.rs:1887-1901`][ignore-walk-follow]):

```rust
// ignore 0.4.33, src/walk.rs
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

[`check_symlink_loop`][ignore-walk-loop] refuses a target that is one of the directory's own ancestors,
which bounds cycles only:
a cycle-free fan-out is followed in full,
once per distinct path through it.

### What that costs in this tree

Each distinct path to a folder is a separate visit,
because a visit is what produces the next directory entry to match and descend.
Counting the link graph of `package/git-policy/cli/src` at commit `444ecf75a0`
gives 2,473 directory links over 569 directories,
and 3,489,875,161 distinct directory paths.
The widest single folder is reachable by 365,700,568 of them:
`waits_logs_names_and_checksums_used_everywhere/text_time_and_records_written_like_javascript`.
The counting script reads every link,
orders the graph (it holds no cycle),
and sums the per-folder path counts.

The six-folder fixture below shows the same shape at a size one reading can follow,
with 9 links expanding to 73 directory paths.

### The reading this replaces

An earlier reading of the same incident held that adding `**/uses` to the config's
`ignorePatterns` would stop the walker from opening `uses/`,
and that the CLI flag was needed for an unrelated reason.
Measurement says otherwise,
and the numbers are under "Verification":
with the pattern in the config only,
the walker opens 262 paths under `uses/` on the fixture,
exactly as with no config at all,
and 52,019 in a ten-second sample of the real package.

## Verification

### Version under test

- `oxlint --version` prints `Version: 1.97.0`,
  built from oxc tag `oxlint_v1.97.0`,
  commit `574b02ecbd6084c438b4b07d73afa7cae43c514c`,
- the walker is `ignore` 0.4.33,
  the version that tag's `Cargo.lock` names,
- `oxlint 1.96.0` and `oxlint 1.90.0` behave the same on the fixture,
  with 6 collected paths and 262 and 328 walker opens under `uses/` respectively.
  No other release line was tested.

### Fixture harness

`--debug files` prints the collected paths and returns before linting anything,
so the path list and the walker's own work are separable.
`strace -f -e trace=openat` counts what the walker opened.

```sh
work=$(mktemp --directory)
cd "$work" || exit 1
mkdir --parents .git
for i in 0 1 2 3 4 5; do
  mkdir --parents "src/f$i"
  printf 'export const value%s = %s;\n' "$i" "$i" > "src/f$i/index.ts"
done
for i in 0 1 2 3 4; do
  mkdir --parents "src/f$i/uses"
  for j in $(seq $((i + 1)) $((i + 2))); do
    if [ "$j" -lt 6 ]; then ln -s "../../f$j" "src/f$i/uses/f$j"; fi
  done
done
```

That leaves six folders offering the next two through `uses/`,
9 links and 73 distinct directory paths,
and 46 collected `.ts` paths when nothing is ignored.

### Failing catalog: the pattern does not prune

Run each from the fixture directory and read the two counts.

- No configuration file at all:
  `strace -f -e trace=openat -o openat.log oxlint --debug files > files.log 2>&1`
  gives 46 lines in `files.log` and 262 lines matching `/uses/` in `openat.log`,
- the pattern in the configuration file only:

```json
{
  "ignorePatterns": ["**/uses"]
}
```

the same command gives 6 lines in `files.log`,
which are the six `index.ts` at the top of each folder,
and none of the 40 reached through a `uses/` path,
and still 262 opens under `uses/`.
Three consecutive runs printed 262 each,
while the total number of `openat` calls moved between 458 and 602 across runs,
so the walker's cost is paid even though the diagnostics are gone.

### Working catalog: the pattern prunes

- `oxlint --ignore-pattern '**/uses' --debug files` gives 6 collected paths,
  and 0 lines matching `/uses/` in its trace,
- a `.eslintignore` holding `**/uses` in the fixture directory,
  which is the default `--ignore-path`,
  gives 6 collected paths and 0 opens,
- the same file one directory above the working directory does the same,
  because `add_custom_ignore_filename` is read through the walker's parent lookup,
- `--no-ignore` beside that `.eslintignore` collects all 46 paths and opens 262 again,
  which is the control for that mechanism.

### The real package

Run inside `package/git-policy/cli`,
with the repository's own `oxlint.config.ts` in place,
which holds `**/uses` in `ignorePatterns`:

- in a ten-second `strace -f -e trace=openat` sample,
  `oxlint` opens 52,019 paths under `uses/`,
  out of 86,544 `openat` calls,
- the same sample with `oxlint --ignore-pattern '**/uses'` opens 0 paths under `uses/`,
  out of 6,708 calls,
- `oxlint` bounded at 180 s with the configuration only was killed by the bound,
  exit 124,
  with no summary printed,
- the flag path finished the package:
  `Finished in 35.2s on 609 files with 492 rules using 6 threads.`
  That run reported `2226 warnings and 1070 errors` from the package's own files,
  which is this worktree's diagnostic state and unrelated to the traversal,
- `mise run //package/git-policy/cli:lint:oxlint` after commit `444ecf75a0`,
  which forwards the flag from the wrapper,
  printed the same trailer.

## Verified workarounds

Each was run as written on 2026-12-10.

### Forward `--ignore-pattern '**/uses'` beside the config entry

This is what commit `444ecf75a0` does in the wrapper,
`package/monorepo-task/core-exec/src/oxlint-wrapper.ts`,
so every `task-oxlint` invocation in the repository carries it,
while `package/config/oxlint/src/config-base.ts` keeps the `**/uses` entry,
for everything that reads the config.

Tradeoffs:

- the pattern is a name,
  so any real source folder called `uses` is skipped as well,
- `--no-ignore` turns the flag off with the rest of Oxlint's ignore sources,
- it reaches only callers that run through the wrapper,
  so an editor integration,
  a bare `oxlint` in a package directory,
  or another package's runner,
  has to repeat it,
- the same decision now lives in two places,
  and nothing fails when they disagree.

### Put `**/uses` in a `.eslintignore` at or above the linted directory

`.eslintignore` is Oxlint's default `--ignore-path`,
and `add_custom_ignore_filename` feeds it to the walker,
so it prunes,
as the fixture run shows.

Tradeoffs:

- it is a second ignore surface beside the config,
  with ESLint's legacy name,
  no schema and no editor support,
- `--no-ignore` disables it too,
- it is inherited by every package below the file,
  including ones whose layout should not be affected,
  and nothing records why it exists.

### Keep the config entry, and pair it with one of the three workarounds

The config entry is still worth keeping:
it is what keeps files reached through `uses/` out of the lint results,
for every consumer of the config,
including the runs that cannot prune.

Tradeoffs:

- on its own it does not bound the walk,
  so it is no workaround for this symptom.

## What does not work

- The `ignorePatterns` entry alone:
  6 collected paths and 262 walker opens under `uses/` on the fixture,
  52,019 in ten seconds on the real package.
- Moving the `uses/` folders out of `src/` would work,
  and it removes the layout AGENTS.md `LYD` asks for.
- `--no-ignore` with any of the above,
  because it disables exactly the sources that prune.
- A `.gitignore` entry for the links is not tried and not recommended:
  the 2,473 links are tracked files,
  as `git ls-files -s package/git-policy/cli/src` lists them with mode `120000`,
  so the entry would prune the walk while Git keeps the files,
  leaving the relationship in two places that disagree.

## Upstream filing decision

### `.out-of-scope/` check

`rg -n -i 'oxc|oxlint' .out-of-scope/*.md` on 2026-12-10 returns three passing mentions,
in `lightningcss.md`,
`low-impact-typescript-formatting.md` and `typescript-project-references.md`,
and no entry for Oxc,
Oxlint,
walker traversal or ignore handling.
No exemption applies.

### Duplicate search and work in progress

All on 2026-12-10,
against `oxc-project/oxc`:

- `gh search issues --repo oxc-project/oxc -- '<query>'` returned nothing for each of these queries:
  `ignorePatterns symlink`,
  `ignorePatterns directory walk performance`,
  `config ignorePatterns not pruned`,
  `"ignore-pattern" performance directory`,
  `symlink loop lint`,
  `hangs symlinked directory`,
  `ignorePatterns performance`,
  `ignorePatterns walk`,
  `walker prune ignore`,
  `config ignore does not prune`,
  `ignorePatterns node_modules performance`,
  `slow walk symlinks`,
  `ignore pattern directory symlink walk`,
  `follow_links ignore`,
  `symlink lint hang`,
- `gh search prs --repo oxc-project/oxc -- ignorePatterns` returned 10 results,
  the closest being `#30833` (docs on glob and ignore pattern examples),
  `#24908` (keep directories ignored when they contain a nested config),
  and `#25356` (`--no-ignore=<KIND>`),
  none about traversal cost,
- near miss:
  `#28001`,
  open,
  labelled `A-cli`,
  whose title names directory globs that silently do not apply when `-c` is an absolute
  path reaching the directory through a symlink.
  It is about `overrides[].files` not matching through a symlinked config path,
  not about traversal,
- work in progress:
  `gh search prs --repo oxc-project/oxc -- 'walker ignore pattern'`,
  which returned nothing,
  `gh pr list --state all --search 'walk.rs in:title'` and
  `gh pr list --state all --search 'walker in:title'` show only merged work,
  and commits touching the code path end at `9116f9dc00` (2026-12-06,
  `fix(oxlint): skip non-regular files when collecting lint paths`),
  `4c9ca72b5f` (2026-05-17,
  walker thread count) and `5851d2c425`
  (2025-07-03,
  always follow symlinks).
  The files are live,
  and nobody holds this report.

So no duplicate exists,
and there is no thread to comment on.

### The six constraints

1.  Upstream's fault:
    yes,
    as behaviour rather than wording.
    The documented definition of [`ignorePatterns`][config-reference]:
    "Globs to ignore during linting.
    Patterns use gitignore-style matching,
    rooted at the directory containing the configuration file.",
    which says nothing about paying for the walk,
    while the same glob through `--ignore-pattern` prunes.
2.  Can upstream fix it:
    yes,
    by loading the root config before the walk,
    and handing its `ignorePatterns` to the walker as a directory filter.
    Nested configs stay a post-walk filter,
    because their discovery needs the paths.
3.  Are they supporting the use case:
    yes.
    `ignorePatterns` is documented,
    has its own validation,
    in [`crates/oxc_config/src/ignore_patterns.rs`][config-ignore-patterns],
    and has a set of `ignore_patterns_*` CLI tests.
    Nothing in the docs or tests states that a config pattern may not shorten the walk.
4.  Would the repository welcome it:
    yes,
    with disclosure.
    [`CONTRIBUTING.md`][contributing] carries an "AI Usage Policy":
    "Please disclose AI usage",
    "You are responsible for all AI-generated issues or PRs you submit",
    "Low-quality or unreviewed AI content will be closed immediately",
    and repeated low-quality contributions get a ban.
    No trust or blocklist file exists in the checkout,
    as `ls .github/workflows`,
    `.github/labeler.yml` and `.github/ISSUE_TEMPLATE/` show.
5.  Will they likely fix it:
    likely.
    No won't-fix statement was found,
    and the walker received a merged fix on 2026-12-06 (`#30855`).
    The 2025 decision to always follow symlinks (`#12048`) was justified as cheap,
    and this report measures a counterexample to that.
6.  Prototyped minimal fix:
    yes,
    see section `The six constraints`.
    Three files,
    132 inserted lines,
    verified on the fixture and on a copy of the real 2,473-link tree,
    with the package's own ignore and walker tests still passing.

### Prototype (constraint 6)

The patch is beside this doc as
[`oxlint-walks-uses-symlinks-that-config-ignore-patterns-cannot-prune.patch`](oxlint-walks-uses-symlinks-that-config-ignore-patterns-cannot-prune.patch),
made in a throwaway clone of oxc at tag `oxlint_v1.97.0`,
and applied with `git apply`.

What it changes:

- `apps/oxlint/src/config_loader.rs`:
  the root config load becomes its own `load_root`,
  and `load_root_and_nested` takes that root as an argument,
- `apps/oxlint/src/lint.rs`:
  the root config,
  the JS workspace and the plugin store load
  before the walk,
  and the root's `ignorePatterns` build a `Gitignore` rooted at the config directory,
  which is handed to the walker,
- `apps/oxlint/src/walk.rs`:
  `Walk::new` takes that matcher,
  installing it through `WalkBuilder::filter_entry`,
  dropping an entry whose path is a directory the config ignores.
  Files are still filtered after the walk,
  so nothing about which paths get linted changes.

Verification,
in the order it was run:

- unpatched build,
  fixture,
  config pattern only:
  6 collected paths and 262 opens under `uses/`,
- patched build,
  same fixture and config:
  6 collected paths and 0 opens,
- patched build,
  `--ignore-pattern '**/uses'`:
  6 collected paths and 0 opens,
- patched build on an unmodified copy of `package/git-policy/cli/src`,
  under a config three directories above it,
  which is this repository's arrangement:
  no config gives 36,300 opens under `uses/` in ten seconds,
  a config with `"ignorePatterns": []` gives 45,069 in ten seconds,
  and a config with `"ignorePatterns": ["**/uses"]` gives 0 and a finished walk,
- `INSTA_REQUIRE_FULL_MATCH=1 cargo test --package oxlint --lib -- walk:: ignore_patterns`
  gives 12 passed and 1 failed.
  The failure is `lsp::server_linter::test::test_root_ignore_patterns`,
  a snapshot whose `<variable>` redaction does not cover this scratch path,
  and it fails identically with the patch reverted.
  All eleven `lint::test::ignore_patterns*` and `walk::test::*` cases pass.

Not verified:
the patch was not run against the whole oxc test suite,
was not benchmarked,
and does not prune from nested configs.

### Readiness check

Checked on 2026-12-10 against tag `oxlint_v1.97.0`:

1.  Reproduction on the latest release:
    `1.97.0`,
    which `gh release list` shows as Latest,
    dated 2026-12-07.
    `1.96.0` and `1.90.0` were also run and behave the same.
    Older lines were not run.
2.  Prior art read:
    `#12048` (always follow symlinks),
    `#13222` (ignore logic moved to `LintIgnoreMatcher`),
    `#24339` (patterns rooted at the config directory),
    `#28001` (open,
    near miss) and `#30855` (latest walker change).
    `#12048`'s body gives its reasoning as
    "I didn't know following symlinks had no perf impact if the file is not symlinked,
    my assumptions were all wrong many years".
3.  Intake fit:
    [`linter_bug_report.yaml`][issue-form] asks for the Oxlint version,
    the exact command,
    the config file and what happened,
    in that order.
    The draft in section `Readiness check` carries all four,
    and no field needs an answer only the poster has.
    The form has no "I am working on a fix" checkbox,
    so the prototyped fix would go in as a pull request beside the issue.
4.  Automation:
    [`.github/workflows/triage.yml`][triage-workflow] runs an Issue Triage job,
    able to "open a pull request with a verified fix",
    and `.github/labeler.yml` adds `A-cli` or `A-linter` by changed path.
5.  Duplicate,
    work-in-progress and trust searches:
    run above,
    same day.
6.  The draft's reproduction run exactly as written:
    yes,
    the harness under "Verification" is the one that produced the numbers above.
7.  A reproduction repository others can run,
    with two red CI runs:
    created on `2026-12-11T11:36:35-05:00` (approved by the owner) at
    `https://github.com/Aquaticat/oxlint-ignore-patterns-symlink-walk-reproduction` (`b07df93`),
    with two verified red CI runs where the `--ignore-pattern` control step passes and the config `ignorePatterns`
    assertion step fails:
    `https://github.com/Aquaticat/oxlint-ignore-patterns-symlink-walk-reproduction/actions/runs/48827081702` (`push`)
    and `https://github.com/Aquaticat/oxlint-ignore-patterns-symlink-walk-reproduction/actions/runs/48827089736`
    (`workflow_dispatch`).
8.  Verdict:
    items 1 to 7 all hold;
    filing the upstream issue remains held pending explicit owner approval of that individual public-facing action.

### Risk to the poster

Oxc's contribution policy names AI-assisted filings directly:
disclosure is required,
low-quality or unreviewed content is closed,
and repeated low-quality submissions are banned without prior warning.
The triage workflow reads a new issue and may answer it automatically.
A filed report carries the poster's account in front of that policy,
and a maintainer can judge a report low-effort however thorough its evidence is.
Whether to file is the poster's decision,
not this document's.

### Draft issue, do not file as-is

Not fileable:
readiness item 7 is open.
Kept so a future session can re-evaluate it against the tracker.

~~~md
Title: linter: a config `ignorePatterns` entry does not prune the directory walk, so
symlinked folders are followed in full

## What version of Oxlint are you using?

1.97.0

## What command did you run?

`oxlint` in a package directory whose ancestor holds `oxlint.config.ts` with
`"ignorePatterns": ["**/uses"]`, and `oxlint --ignore-pattern '**/uses'` for comparison.

## What does your `.oxlintrc.json` (or `oxlint.config.ts`) config file look like?

```jsonc
{
  "ignorePatterns": ["**/uses"]
}
```

## What happened?

A tree of folders holding relative directory symlinks to other folders in the same tree
(`src/<folder>/uses/<other-folder> -> ../../<other-folder>`, 2,473 links over 569
directories) is walked in full even though the config's `ignorePatterns` names the
folders, so `oxlint` never finishes.
The same glob passed as `--ignore-pattern` prunes during the walk,
and the package finishes in 35.2 s on 609 files.

Measured on 1.97.0 with `strace -f -e trace=openat`:

- config pattern only, ten-second sample: 52,019 `openat` calls on paths under `uses/`,
- `--ignore-pattern '**/uses'`, same sample: 0,
- bounded at 180 s with the config only: no summary printed, killed by the bound.

[`apps/oxlint/src/lint.rs:217`](https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L217)
builds the walker,
and [`apps/oxlint/src/lint.rs:257`](https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L257)
is where any config file is read,
so `root_config.ignore_patterns` only reaches `LintIgnoreMatcher`
([`apps/oxlint/src/lint.rs:350`](https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L350-L361)),
which filters the collected paths,
while `--ignore-pattern` becomes an `ignore` crate override
([`apps/oxlint/src/lint.rs:128`](https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L128-L141))
that the walker consults per entry
([`apps/oxlint/src/walk.rs:101`](https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/walk.rs#L101-L107)).
With `.follow_links(true)` at [`apps/oxlint/src/walk.rs:110`](https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/walk.rs#L110-L112),
a cycle-free symlink fan-out is enumerated path by path.

## Reproduction

```sh
work=$(mktemp --directory)
cd "$work" || exit 1
mkdir --parents .git
for i in 0 1 2 3 4 5; do
  mkdir --parents "src/f$i"
  printf 'export const value%s = %s;\n' "$i" "$i" > "src/f$i/index.ts"
done
for i in 0 1 2 3 4; do
  mkdir --parents "src/f$i/uses"
  for j in $(seq $((i + 1)) $((i + 2))); do
    if [ "$j" -lt 6 ]; then ln -s "../../f$j" "src/f$i/uses/f$j"; fi
  done
done
printf '{\n  "ignorePatterns": ["**/uses"]\n}\n' > .oxlintrc.json
strace -f -e trace=openat -o openat.log oxlint --debug files > files.log 2>&1
grep -c '/uses' openat.log   # 262
wc -l < files.log            # 6
strace -f -e trace=openat -o openat-cli.log oxlint --ignore-pattern '**/uses' --debug files > files-cli.log 2>&1
grep -c '/uses' openat-cli.log   # 0
wc -l < files-cli.log            # 6
```

## Suggested fix

Load the root config before the walk, and give the walker the root's `ignorePatterns`
as a directory prune.
That touches `apps/oxlint/src/lint.rs`, which builds the walker before it reads any
config, `apps/oxlint/src/config_loader.rs`, where `load_root` is split out of
`load_root_and_nested`, and `apps/oxlint/src/walk.rs`, where
`WalkBuilder::filter_entry` takes a `Gitignore` rooted at the config directory.
A prototype of exactly that passes the existing `ignore_patterns*` and `walk::*` tests,
and drops `uses/` opens to 0 on the reproduction above.
~~~

That draft is the poster's to file or drop,
and nothing in this document files it.

[lint-walk]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L217
[lint-config-load]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L257
[lint-overrides]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L128-L141
[walk-overrides]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/walk.rs#L101-L107
[lint-filter]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/lint.rs#L350-L361
[matcher]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/crates/oxc_linter/src/config/ignore_matcher.rs#L52-L66
[walk-follow]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/apps/oxlint/src/walk.rs#L110-L112
[oxc-config-walk]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/crates/oxc_config/src/walk.rs#L16-L35
[config-ignore-patterns]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/crates/oxc_config/src/ignore_patterns.rs
[contributing]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/CONTRIBUTING.md
[triage-workflow]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/.github/workflows/triage.yml
[issue-form]: https://github.com/oxc-project/oxc/blob/574b02ecbd6084c438b4b07d73afa7cae43c514c/.github/ISSUE_TEMPLATE/linter_bug_report.yaml
[ignore-overrides-add]: https://docs.rs/ignore/0.4.33/src/ignore/overrides.rs.html#:~:text=is%20inverted
[ignore-dir-matched]: https://docs.rs/ignore/0.4.33/src/ignore/dir.rs.html#:~:text=Overrides%20have%20the%20highest
[ignore-walk-skip]: https://docs.rs/ignore/0.4.33/src/ignore/walk.rs.html#:~:text=if%20should_skip_entry
[ignore-walk-should-skip]: https://docs.rs/ignore/0.4.33/src/ignore/walk.rs.html#:~:text=fn%20should_skip_entry
[ignore-walk-follow]: https://docs.rs/ignore/0.4.33/src/ignore/walk.rs.html#:~:text=follow_links%20%26%26%20is_symlink
[ignore-walk-loop]: https://docs.rs/ignore/0.4.33/src/ignore/walk.rs.html#:~:text=fn%20check_symlink_loop
[config-reference]: https://oxc.rs/docs/guide/usage/linter/config-file-reference.html#:~:text=Globs%20to%20ignore%20during%20linting
