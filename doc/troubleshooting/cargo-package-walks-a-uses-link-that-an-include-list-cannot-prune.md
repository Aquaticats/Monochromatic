# `cargo package` walks every `uses/` symlink while the manifest holds an `include` list, and no pattern of that list stops it (cargo 1.102.0-nightly)

## Symptom

A crate whose source folders hold `uses/` symlinks takes an unbounded time in
`cargo package --list` while its `Cargo.toml` carries an `include` list,
whatever negations that list holds:

```text
$ cargo package --list --offline --allow-dirty --manifest-path Cargo.toml
warning: File system loop found: <root>/src/d/uses/a/uses/d points to an ancestor <root>/src/d
warning: File system loop found: <root>/src/d/uses/a/uses/c/uses/d points to an ancestor <root>/src/d
```

A bounded run ends with no answer at all:

- on a fixture of 40 source folders and 77 links,
  the query gave nothing inside 60 seconds (exit 124);
- on the wrapper crate at `package/git-policy/cli`,
  whose 305 source folders hold 2,473 links,
  the control `checking_the_source_tree_against_the_rules::packaged_uses_links_tests`
  gave nothing inside its 240 second bound.

The same crate answers in milliseconds once the manifest carries `exclude` where it carried `include`,
which is the workaround in section `Symptom`.
`cargo package` and `cargo publish` take the same list,
so a publish pays the same walk.

## Root cause

Cargo decides which key it reads before it builds either matcher,
[`src/sources/path.rs:583-587`](https://github.com/rust-lang/cargo/blob/17f7fa48a1bc3040f13acd3dcc62f335db328c70/src/sources/path.rs#L583-L587)
of cargo 1.102.0-nightly
(`17f7fa48a1bc3040f13acd3dcc62f335db328c70`,
2026-12-05):

```rust
fn _list_files(pkg: &Package, gctx: &GlobalContext) -> CargoResult<Vec<PathEntry>> {
    let root = pkg.root();
    let no_include_option = pkg.manifest().include().is_empty();
    let git_repo = if no_include_option {
        discover_gix_repo(root)?
    } else {
        None
    };
```

`no_include_option` then picks one of two readings of one path,
[`src/sources/path.rs:608-625`](https://github.com/rust-lang/cargo/blob/17f7fa48a1bc3040f13acd3dcc62f335db328c70/src/sources/path.rs#L608-L625):

```rust
    let ignore_should_package = |relative_path: &Path, is_dir: bool| {
        // "Include" and "exclude" options are mutually exclusive.
        if no_include_option {
            !ignore_exclude
                .matched_path_or_any_parents(relative_path, is_dir)
                .is_ignore()
        } else {
            if is_dir {
                // Generally, include directives don't list every
                // directory (nor should they!). Just skip all directory
                // checks, and only check files.
                return true;
            }
            ignore_include
                .matched_path_or_any_parents(relative_path, /* is_dir */ false)
                .is_ignore()
        }
    };
```

So with an `include` list,
every directory is kept before any pattern is asked:
`sources/path.rs:615` returns `true` for it.
With `exclude` and no `include`,
the matcher is asked with the entry's own `is_dir`,
so a directory a pattern excludes is refused,
and its children are never visited.

The walk is the one place that question is asked,
[`src/sources/path.rs:878-902`](https://github.com/rust-lang/cargo/blob/17f7fa48a1bc3040f13acd3dcc62f335db328c70/src/sources/path.rs#L878-L902):

```rust
    let walkdir = WalkDir::new(path)
        .follow_links(true)
        ...
        .filter_entry(|entry| {
            let path = entry.path();
            let at_root = is_root && entry.depth() == 0;
            let is_dir = entry.file_type().is_dir();

            if !at_root && !filter(path, is_dir) {
                return false;
            }
```

`follow_links(true)` makes a `uses/` link a directory to this walk,
`filter_entry` is what refuses a directory,
and the include reading of the filter never refuses one.
So the walk enters the link,
finds the `uses/` folders of the folder it names,
enters those,
and repeats.

What the walk costs is the number of paths to a folder,
not the number of links,
because every chain of links in section `Root cause` a folder enters it again:

- the wrapper crate carries 2,473 links,
  which leave 280,164,951 chains of links to the folder `worktree_clone_prune_pointer`;
- the 40-folder fixture of the verification below carries 77 links,
  which leave 535,828,591 chains of links to the folder `f00`.

The `warning: File system loop found` lines are walkdir refusing a link back to an ancestor of itself;
a link into a folder that is no ancestor is walked again,
which is what makes the walk large.

### Why a negation inside the include list cannot help

An `include` list is a whitelist in the gitignore matcher's reading,
so a file is kept because a pattern names it,
and a `!` pattern takes that back.
Cargo asks the matcher about a file with `is_dir` false (`src/sources/path.rs:640-642`),
and `matched_path_or_any_parents` returns the first match it finds for the path itself,
walking to the parent folders only when the path itself matched nothing
([`ignore-0.4.35/src/gitignore.rs:252-274`](https://github.com/BurntSushi/ripgrep/blob/669cb4c755db20b26c3af3d923c042ae224c7496/crates/ignore/src/gitignore.rs#L252-L274)):

```rust
        match self.matched_stripped(path, is_dir) {
            Match::None => (), // walk up
            a_match => return a_match,
        }
        while let Some(parent) = path.parent() {
            match self.matched_stripped(parent, /* is_dir */ true) {
```

A pattern that names the `uses/` folder therefore never reaches a file below it
that `src/**/*.rs` already matched,
and `!src/**/uses/**` reaches such a file only because `**` matches files as well as folders.
Neither shape changes what the walk does with the link,
which is the include reading of the filter above.

## Verification

The tool under test is `cargo 1.102.0-nightly (17f7fa48a 2026-12-05)`,
the commit cited in the root cause,
on Linux.

The harness is a fixture of 40 source folders in one chain-shaped graph,
each folder linking the two after it,
which is 77 links:

```sh
# a scratch folder of its own; the fixture makes itself a Git repository so cargo reads its index
mkdir --parents ~/temp/agent/cargo-uses-walk-ladder && cd ~/temp/agent/cargo-uses-walk-ladder
git init --quiet .
for i in 00 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39; do
  mkdir --parents "src/f$i/uses"
  printf 'pub fn f%s() {}\n' "$i" > "src/f$i/f$i.rs"
done
for i in 00 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39; do
  for step in 1 2; do
    j=$(printf '%02d' $((10#$i + step)))
    if [ "$j" -le 39 ]; then ln --symbolic "../../f$j" "src/f$i/uses/f$j"; fi
  done
done
printf 'pub fn root() {}\n' > src/lib.rs
printf '[package]\nname = "ladder"\nversion = "0.1.0"\nedition = "2024"\nexclude = ["**/uses"]\n' > Cargo.toml
git add -- Cargo.toml src
git commit --quiet --message fixture -- Cargo.toml src
```

Every arm below runs this command in that folder,
with a bound of its own:

```sh
cargo package --list --offline --allow-dirty --manifest-path Cargo.toml
```

Patterns that work:
the fixture answers in 106 ms over 45 paths,
which are its 41 Rust sources and the four files cargo writes or keeps beside them,
with no path under a `uses` folder.
`exclude = ["*", "!/src", "!/Cargo.toml", "!src/**/*.rs"]` answers in 86 ms over the same 45 paths.

Patterns that fail,
each of them giving no answer inside 60 seconds:

- `include = ["src/**/*.rs", "Cargo.toml"]`;
- `include = ["src/**/*.rs", "!src/**/uses/**", "Cargo.toml"]`;
- `include = ["src/**/*.rs", "!src/**/uses/", "Cargo.toml"]`;
- `include = ["src/**/*.rs", "Cargo.toml"]` beside `exclude = ["**/uses"]`,
  because cargo reads only `include`.

The same `include`-with-negation arm over five folders that each link the other four does answer,
in 156 ms,
over 10 paths where the `/**` negation and no negation at all agree:
small graphs finish,
which is why a crate of a few links never showed this.

## Verified workarounds

### Say what stays out, with `exclude`, and name the folder's development files

```toml
exclude = [
  "**/uses",
  "/bin",
  "/doc",
  "/e2e",
  # ... every other development-only entry of the package folder
]
```

Measured on the wrapper crate at `786d594ea1` on 2026-12-10:
2,837 ms over 4,543 paths,
and that list is exactly the 4,541 paths the `include` list held
plus `Cargo.toml.orig` and `.cargo_vcs_info.json`,
so no source left the package.

Tradeoffs:

- `exclude` says what stays out,
  so a file or folder added to the package folder is published unless a pattern names it,
  where an `include` list published nothing it did not name.
  The crate therefore holds a control that reads `cargo package --list`
  and fails on a path that is neither under `src/` nor a file of the crate root
  (`package/git-policy/cli/src/checking_the_source_tree_against_the_rules/packaged_uses_links_tests.rs`).
- The exclusion list must carry the development files the whitelist left out,
  and on the wrapper crate those are 1,360 tracked paths carrying 55.8 MiB,
  against the 61.2 MiB the package keeps.
- `cargo` reads `exclude` only while `include` is empty,
  so a crate cannot keep both.

### Emulate the whitelist with `exclude = ["*", "!/src", "!src/**/*.rs"]`

Measured on the fixture:
86 ms over the 45 paths,
so it keeps every source and no copy.

Tradeoff:
it holds only while the tree is a Git repository.
Cargo reads a Git repository's index when there is no `include` (`src/sources/path.rs:641-646`)
and asks the matcher about each file it emits,
so a folder pattern costs nothing there;
a tree with no repository is walked from disk,
where `*` also matches each folder
(the book says a package outside a repository takes the walk of the file system,
[`doc/book/src/reference/manifest.md:400-409`](https://github.com/rust-lang/cargo/blob/17f7fa48a1bc3040f13acd3dcc62f335db328c70/doc/book/src/reference/manifest.md#L400-L409)).
Measured on the same fixture with its `.git` removed:
4 paths instead of 45,
so the sources of every subfolder were pruned.

## What does not work

- `!src/**/uses/**` inside `include`,
  the shape `package/zfs/request-to-openzfs-kernel-device/Cargo.toml` carries since step 1 of the worktree plan:
  it keeps the copies out of the answer,
  and leaves the walk to descend every link.
- `!src/**/uses/`,
  `!src/**/uses` and `!**/uses/` inside `include`:
  they do not even keep the copies out of the answer,
  for the reason the root cause gives,
  and they leave the walk as large.
  Measured over the five-folder fixture:
  330 paths where the `/**` negation gives 10.
- `include` and `exclude` in one manifest:
  the book says setting `include` overrides an `exclude`
  ([`doc/book/src/reference/manifest.md:427-429`](https://github.com/rust-lang/cargo/blob/17f7fa48a1bc3040f13acd3dcc62f335db328c70/doc/book/src/reference/manifest.md#L427-L429)),
  and the source reads `include` alone (`src/sources/path.rs:585`).
  Measured:
  the fixture with both gives no answer inside 60 seconds.
- `cargo package --exclude`:
  the option takes a workspace member and not a path
  (`cargo package --help`,
  `--exclude <SPEC>`).
- Deleting the links,
  or writing them outside `src/`:
  the links are the layout rule `LYD` of `AGENTS.md`,
  and the crate's own linter enforces them.

## Upstream filing decision

Nothing is filed.
The decision walks the six constraints the skill names.

1. Is it upstream's fault?
   The walk through a symlinked folder is intended,
   and the code says why
   (`src/sources/path.rs:615-620`:
   an include list cannot name every directory).
   What is not intended,
   and is what a reader would call the defect,
   is that the include reading never lets a pattern stop a walk whose cost is unbounded.
2. Can upstream fix it?
   Yes:
   the include reading could refuse a directory that no positive pattern can reach,
   which is a question Cargo's own file ordering would have to answer.
   Nothing architectural stops it.
3. Is this use case supported?
   `include` is documented as the list of files a package ships,
   and the book's page for it names no symlink
   ([`doc/book/src/reference/manifest.md:372-430`](https://github.com/rust-lang/cargo/blob/17f7fa48a1bc3040f13acd3dcc62f335db328c70/doc/book/src/reference/manifest.md#L372-L430),
   searched for `symlink` on 2026-12-10:
   no hit).
   The same page says the `!` operator is how a set of `include` files takes an exclusion,
   which is the shape that does not stop the walk.
4. Would the repository welcome the report?
   Not read for this round.
   The report is not filed,
   so the templates and policies it would need were not read.
5. Will they likely fix it?
   Not read for this round,
   for the same reason.
6. Is a minimal fix prototyped?
   No.
   The fixture of the verification reproduces the failure and would prove such a fix,
   and no patch was written.

Duplicate search,
run on 2026-12-10 with `gh search issues --repo rust-lang/cargo`:
`symlink include package`,
`include pattern directory not excluded`,
`cargo package symlink`,
`symlinks in package` and `package --list symlink directory` each returned no match.
`cargo package` and `cargo publish` through a link turn up in two open issues:
[rust-lang/cargo#11203](https://github.com/rust-lang/cargo/issues/11203),
which asks for broken symlinks in the archive,
and [rust-lang/cargo#5664](https://github.com/rust-lang/cargo/issues/5664),
which is about symlinks on Windows.
Neither reports the cost of the walk.
`.out-of-scope/` holds no entry for cargo packaging:
the only cargo file is `.out-of-scope/cargo-workspace.md`,
which is about ESM and workspace layout.

Filing is the owner's decision,
and it puts the owner's account in front of strangers:
the risk of a filing is the owner's to weigh,
not this record's.
Should the owner file,
constraints 4 to 6 are the work that remains.
