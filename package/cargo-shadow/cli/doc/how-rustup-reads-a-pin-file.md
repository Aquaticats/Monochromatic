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

## Which directories the pass reads a pin from, and which it cannot

`pinned_by` builds one pin set for both mechanisms that use it,
and it reads the pin files of five kinds of directory:

- the root of every registered checkout,
  which the pass has always read;
- every folder above every registered checkout,
  which is the part of rustup's walk a build at the checkout root makes (`pins_in_ancestors_of`);
- the workspace every keyed folder of the base records,
  read with the same four pin files a registered checkout has
  (`src/lean_rustup_toolchains/pins/pin_sources.rs`,
  `pins_in`):
  its `toolchain.lock.json`,
  its `.cache/toolchain.env.json`,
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
  while the copy's `toolchain.lock.json` and `.cache/toolchain.env.json` sit at `<copy>`:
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
  with `*`,
  `?` and `**` expanded as cargo expands them
  (`pin_sources/workspace_members.rs`):
  a build of a member runs in the member's directory,
  which is where rustup reads the pin for that build,
  and a pin placed there was retired before
  (Medium 1 of the same read).
  A member directory the manifest does not name is not read,
  and a manifest that cannot be read or is not TOML keeps every dated nightly with its path in the line,
  because it may name one that would have been read;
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
