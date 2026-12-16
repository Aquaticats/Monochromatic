# How rustup decides a directory's toolchain, and what `lean` therefore treats as a pin

**Unapproved and non-final.**
This is what the reader in `src/lean_rustup_toolchains/pins.rs` rests on,
checked against rustup's own source and user guide at one commit,
fetched on 2026-11-29.
The forms below are quoted from that source and not from memory,
and every line number is that commit's.

## The source

`rust-lang/rustup`,
commit `c2a1d19eb11d8738f0891b9b5e378000dfeb4132`,
`src/config.rs`,
`src/settings.rs` and `doc/user-guide/src/overrides.md`,
read on 2026-11-29:

- `:661-692` `find_override_config` is the whole order,
  and it is asked once per build:
  1. a `+toolchain` argument of the proxy invocation
     (`:665-669`,
     `ActiveSource::CommandLine`);
  2. `RUSTUP_TOOLCHAIN` in the environment
     (`:670-678`,
     `ActiveSource::Environment`);
  3. the directory walk of `:694-809`;
  4. nothing,
     which leaves the default of `:972-1000` to decide.
- `doc/user-guide/src/overrides.md:1-22` states the same five ways in the same order
  (the shorthand,
  the variable,
  a directory override,
  `rust-toolchain.toml`,
  the default),
  and adds that the two directory ways are preferred by their proximity to the current directory.
- `:694-809` `find_override_from_dir_walk` walks from the current directory up to the root,
  and at each directory:
  - first the override database,
    matched by directory identity
    (`settings.override_for_dir`,
    `src/settings.rs:133-146`,
    which compares the entry's path with the queried directory through `Handle::from_path`);
  - then the two file names
    (`:713-744`):
    when only `rust-toolchain` is readable,
    that file is read as `ParseMode::Both`
    (`:723`);
    when only `rust-toolchain.toml` is readable,
    that file is read as `ParseMode::OnlyToml`
    (`:727`);
    when both are readable,
    `rust-toolchain` is the one used and a warning names the other
    (`:729-744`);
    when neither is readable,
    no toolchain file selects anything and the walk goes on to the next directory above.
- `:811-839` `parse_override_file` decides the form:
  `match (contents.lines().count(), parse_mode)`:
  a file of no lines is the `Empty` error,
  a file of exactly one line under `ParseMode::Both` is that whole trimmed line as the channel,
  and every other case is `toml::from_str::<OverrideFile>` (`:829`).
- `:1302-1315` `enum ParseMode`:
  `OnlyToml` for `rust-toolchain.toml`,
  `Both` for a `rust-toolchain` file,
  so a `rust-toolchain.toml` of one line is TOML and is not the legacy form.
- `:46-69` the TOML shape:
  `OverrideFile { toolchain: ToolchainSection }`,
  and `ToolchainSection` holds `channel: Option<String>`,
  `path: Option<PathBuf>`,
  `components`,
  `targets` and `profile`.
  A document without a `toolchain` key is a deserialization error,
  and so is a `channel` that is not a string.
- `:89-108` `From<T> for OverrideFile`:
  a legacy one-line file whose text is an absolute path becomes `path` and not `channel`.
- `:972-1000` `get_default_resolvable`:
  the `default_toolchain` of rustup's settings file,
  and when that names nothing,
  the fallback settings file's.
- `:322` `UNIX_FALLBACK_SETTINGS` is `/etc/rustup/settings.toml`,
  and `:376-386` reads `RUSTUP_OVERRIDE_UNIX_FALLBACK_SETTINGS` for that name when the variable is set.
- `src/settings.rs:85-96` `Settings` holds `default_toolchain` and `overrides`,
  a map of directory path to toolchain name.

## What the reader here does with that

`reading_of_rust_toolchain` in `src/lean_rustup_toolchains/pins.rs` follows those forms:

- `rust-toolchain` of one line is that line as the channel,
  with a trailing comment cut away.
  rustup keeps the comment as part of the name and then refuses the name,
  so this reading keeps a toolchain nothing pins rather than retiring one a checkout meant to pin.
- Any other file is TOML,
  and its `[toolchain] channel` is the pin.
  That covers the extension-less file of more than one line,
  which is the form the `0.1.5-alpha.22` release stopped reading,
  and the `rust-toolchain.toml` in either length.
- A TOML file that is valid and names no channel pins nothing:
  its channel is commented out,
  or its toolchain is a directory.
- An absolute path in the legacy form pins no nightly.
- A pin file that is there and cannot be read as above keeps every dated nightly,
  and the line that keeps them names the file and says why.
  A syntax error,
  a `toolchain` key that is not a table,
  a `channel` that is not a string,
  a file that is not text,
  and a directory at the file's name all reach this arm.
  rustup itself treats an unreadable file as no override and refuses a file it cannot parse,
  so no toolchain is selected through such a file;
  this reader keeps what it cannot prove unwanted instead of reading that refusal as "pins nothing".

Both file names are read in every directory the reader reaches,
and the names from both are kept.
rustup uses `rust-toolchain` alone when both are there,
so reading both keeps a toolchain rustup would not select.
That errs toward keeping.

The two pin files this repository's own tooling writes have two names each while the tool is renamed:
the owner approved `chromapm` as the name of that tool on 2026-12-14
(`doc/handover/cli-git-rust-implementation.md`,
section "Move away from Meta Package Manager"),
and an install older than the rename left files named after `toolchain`.
The toolchain lock is `chromapm.lock.json`,
and `toolchain.lock.json` is the older name;
the environment record is `.cache/chromapm.env.json`,
and `.cache/toolchain.env.json` is the older name.
The reader and the toolchain choice read both,
the current name first,
so a checkout that holds both keeps every nightly either file names,
and the ordinary operation answers from the current file.
A file that is there and cannot be read is refused rather than passed over,
whichever name it sits at,
and the line names the file and its path,
because falling through to the other name would answer from a state the pass could not see.

## Which directories the pass reads a pin from, and which it cannot

`pinned_by` builds one pin set for both mechanisms that use it,
and it reads the pin files of five kinds of directory:

- the root of every registered checkout,
  which the pass has always read;
- every folder above every registered checkout,
  which is the part of rustup's walk a build at the checkout root makes (`pins_in_ancestors_of`);
- the workspace every keyed folder of the base records,
  read with the same four kinds of pin file a registered checkout has
  (`src/lean_rustup_toolchains/pins/pin_sources.rs`,
  `pins_in`):
  its toolchain lock,
  which is read under `chromapm.lock.json` and under `toolchain.lock.json`,
  its `.cache` environment record,
  which is read under `chromapm.env.json` and under `toolchain.env.json`,
  and the two `rust-toolchain` names.
  The ledger names the workspace root the build's start directory resolved to
  (`find_cargo_root`,
  `src/workspace.rs`),
  not that start directory itself,
  so a workspace below a checkout root,
  another repository and an unregistered clone are all known this way when someone has built in
  them through this Cargo home,
  and no checkout list is asked.
  Those four files are the pins of an unregistered clone of this repository,
  whose lock or environment record is the only pin it has
  (High 2 of the second-pass read of `0.1.5-alpha.24`);
  a past release read only the two `rust-toolchain` names here;
- every folder above that workspace,
  up to and including the folder that holds the project's `.git`,
  read with the same four pin files (`pins_in_folders_above`).
  This repository has no `Cargo.toml` at its root and every Rust package is its own workspace,
  so the ledger of a build in a copy names `<copy>/package/<category>/<name>`
  while the copy's toolchain lock and `.cache` environment record sit at `<copy>`:
  this repository's tooling sets `RUSTUP_TOOLCHAIN` from that lock,
  which is the toolchain the build took,
  and a pass that read only the two `rust-toolchain` names above the workspace retired the copy's nightly and removed
  its trees on a line that said the workspace exists
  (High 1 of the second-pass read of `0.1.5-alpha.25`).
  The walk stops at the folder that holds the `.git`,
  which is the root of the project a build belongs to,
  so a lock or a record of another project above a copy is read neither as a pin nor as a file that keeps every dated
  nightly;
  a copy whose `.git` was left behind by whatever copied it has none,
  and the walk then reaches `/`,
  which reads one or two more files a folder and can keep a nightly for a record of an unrelated project above,
  in the direction that keeps rather than the one that retires;
- the member directories that workspace's `Cargo.toml` names,
  under `[workspace] members` and `default-members`,
  and the directories its path dependencies put in the workspace without naming them,
  with the pattern language the `glob` crate reads
  (`pin_sources/workspace_members.rs`):
  a build of a member runs in the member's directory,
  which is where rustup reads the pin for that build,
  and a pin placed there was retired before
  (Medium 1 of the second-pass read of `0.1.5-alpha.24`).
  Each of those directories is read with the same four kinds of pin file a registered checkout has,
  so a member's own toolchain lock (under either of its names) and its `.cache` environment record (under either of its
  names) are pins too
  (Medium 1 of the same read's alpha.25 successor).
  The members of a registered checkout are read as well,
  not only those of a workspace a ledger names.
  A manifest that cannot be read,
  is not TOML,
  names a member entry that is not a path,
  or holds a pattern the `glob` crate refuses.
  Any of those keeps every dated nightly,
  and the line names the manifest's path,
  because it may name a directory that would have been read;
- rustup's own settings file,
  read as TOML so that an override whose key holds `=` keeps its value,
  and the fallback settings file named by `RUSTUP_OVERRIDE_UNIX_FALLBACK_SETTINGS` or `/etc/rustup/settings.toml`.

A keyed folder whose ledger is there and could not be read hides the pin files of its workspace,
so every dated nightly is kept for it,
and the line names the ledger and says it is one
(Medium 2 of the same read).
A toolchain folder or a shard folder of the base that is there and cannot be listed is the same freeze one folder up:
the ledgers behind it are never read,
so the pin of a live workspace vanishes with no line,
and the pass now keeps every dated nightly for such a folder and names it
(Medium 3 of the second-pass read of `0.1.5-alpha.25`).
What ends either keep is a person making the folder listable or removing it,
as with a ledger that can be made readable,
so neither has an age limit.
A symbolic link at the ledger's name that names nothing is that state and not an absent record
(Medium 3 of the same read),
and a folder the pass may not search is the same freeze through the pin files inside it
(Medium 4 of the same read).
Each workspace root is read once for the whole base,
so a checkout with many keyed folders pays for its lock once.

The ways it cannot are these,
and each is a nightly the retirement rule treats as unpinned:

- **`+toolchain` and `RUSTUP_TOOLCHAIN` given to a build.**
  They are not records:
  a future invocation is not on disk,
  and the only trace of a running one is the process table,
  which the toolchains pass reads (`named_in_environments`) and the trees pass does not.
  A build that names a retired nightly by hand would find its tree gone,
  which the owner's page for the tree rule already states as that rule's cost
  (`doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md`,
  option A).
- **A pin in a directory no record names.**
  No ledger names it,
  it is no registered checkout,
  and the pin set is built before any tree's dependency information is read,
  so nothing tells the pass of the directory.
  The nightly it names may still be retired,
  and the cost is a cold build the first time that directory builds here.
- **A pin only a build that left no ledger knows.**
  A build with neither `RUSTUP_TOOLCHAIN` nor a `+toolchain` argument is Cargo's own build folder,
  and the shadow leaves no ledger in it
  (`apply_keyed_build_dir`,
  `src/lean_keyed_folder.rs`).
  A workspace that only such a tree knows has built here through this Cargo home and its pin is never read:
  no ledger names the workspace,
  it is no registered checkout,
  and the folder above it is read only for a workspace a ledger names.
  The nightly that pin names may be retired,
  and the cost is the toolchain's download while the tree itself stays,
  because the tree's own live source is a lead the trees pass weighs
  (Low 6 of the second-pass read of `0.1.5-alpha.25`).
  Reading it would mean reading every such tree's dependency information before any mechanism runs,
  which is the trees pass's most expensive walk done twice,
  so this round names the state instead.
- **A pin a `lean run` cannot read at all:**
  an unreadable file,
  a file past its kind's bound,
  a file that is no TOML or no channel string.
  Every dated nightly is then kept,
  and the line that keeps them names the file and why.
- **A pin changed while the pass runs.**
  The set is read once,
  before any mechanism runs,
  so a pin written after that read is not in it;
  a nightly retired in that window comes back on the next build,
  which downloads it.

## What the member reading cannot see

The member reading expands a member pattern the way cargo's own reader does:
`*`,
`?`,
`**`,
`[...]` and `[!...]` with ranges,
`?` as one character and not one byte,
and an absolute pattern read from the root of the file system,
not joined under the workspace.
cargo hands each pattern to the `glob` crate
(`rust-lang/cargo`,
`src/workspace/workspace.rs`,
`members_paths` and `expand_member_path`,
commit `dbaabd2d3c`),
keeps each match `is_dir()` calls a directory,
which follows a symbolic link,
and adds the path dependencies of the root and of every member that stay inside the workspace.
Each of those directories is read for its four pin files,
so what remains outside this reading is the following,
and each entry is a nightly the retirement rule may treat as unpinned:

- **A member reachable only through a symbolic link below a `**` component.**
  The `**` walk descends only into a folder that is itself one,
  because a link back to a folder above would make the walk endless.
  A wildcard component other than `**` does count a link to a folder as a member,
  so `crates/*` over `crates/linked` is read.
  The cost of a pin behind such a link:
  that nightly may be retired,
  and its trees go at the seven-day bar with a line that says the toolchain is retired.
- **A build whose start directory is inside a member's own directory.**
  rustup reads a pin in the directory the build runs in and in every folder above it,
  and this reading stops at the member's directory.
  A pin in a folder below a member,
  such as `crates/m/inner`,
  is not read,
  though a build started there would read it.
  The cost is that nightly,
  and the same removal line as above.
- **A workspace nested inside a member's directory.**
  Its own root is read only when a ledger names it,
  which happens when something has built in it through this Cargo home.
  cargo refuses a member that holds its own `[workspace]`
  (`src/workspace/workspace.rs`,
  `validate_members`,
  whose refusal says "is a member of the wrong workspace"),
  so no cargo build of the outer workspace runs there;
  a nested workspace that people build in has a ledger of its own,
  which is read.
- **A path dependency outside the workspace root.**
  cargo adds one outside the root only when its own workspace root is this one,
  which is a directory the `members` list already names,
  so this reading follows only the dependencies that stay inside the root.
  A pin in a path dependency that lives outside the workspace is not read.
- **A workspace whose member patterns pass the cap of 4,096 folders.**
  The reading stops,
  keeps every dated nightly,
  and the line names the manifest and says what a person does to end it.
  The cap counts the folders the patterns visit or match,
  not the entries of one folder.
- **A folder under a member pattern that cannot be listed.**
  The reading stops,
  keeps every dated nightly,
  and the line names the folder that could not be listed and why.

The following two are the other direction,
and they read more than cargo builds rather than less,
which keeps a nightly rather than retiring one:

- **A directory `exclude` names.**
  cargo drops an excluded path from the workspace,
  and this reading takes the `members` and `default-members` patterns as they are,
  so a pin in an excluded directory keeps its nightly.
  That is deliberate:
  a person can build in such a directory anyway,
  and rustup then reads the pin there,
  while reading it costs one more pair of file opens.
- **The directories `[workspace.dependencies]` names without a member using them.**
  This reading takes every `path` value of a dependency table in a manifest it reaches,
  so a dependency declared there and inherited by nobody still counts as a member.
  cargo makes no member of it,
  and the cost of the difference is one manifest read and four file opens.
