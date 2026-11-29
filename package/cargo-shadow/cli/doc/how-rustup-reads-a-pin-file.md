# How rustup reads a `rust-toolchain` file, and what `lean` therefore treats as a pin

**Unapproved and non-final.**
This is what the reader in `src/lean_rustup_toolchains.rs` rests on,
checked against rustup's own source at one commit.
The forms below are quoted from that source and not from memory.

## The source

`rust-lang/rustup`,
commit `03b443ad7504c455b276ba7234c8d256cb775082`,
`src/config.rs`,
read on 2026-11-29:

- `:713-745` chooses the file.
  It looks for `rust-toolchain` and `rust-toolchain.toml` in the directory and in each parent.
  When only `rust-toolchain` is readable,
  that file is read as `ParseMode::Both`
  (`:723`).
  When only `rust-toolchain.toml` is readable,
  that file is read as `ParseMode::OnlyToml`
  (`:727`).
  When both are readable,
  `rust-toolchain` is the one used and a warning names the other
  (`:729-744`).
  When neither is readable,
  no toolchain file selects a toolchain at all,
  since the `if let Ok(contents)` arm is not taken
  (`:748`).
- `:811-833` `parse_override_file` decides the form:
  `match (contents.lines().count(), parse_mode)`:
  a file of no lines is the `Empty` error,
  a file of exactly one line under `ParseMode::Both` is that whole trimmed line as the channel,
  and every other case is `toml::from_str::<OverrideFile>` (`:829`).
- `:1302-1315` `enum ParseMode`:
  `OnlyToml` for `rust-toolchain.toml`,
  `Both` for a `rust-toolchain` file,
  so a `rust-toolchain.toml` of one line is TOML and is not the legacy form.
- `:47-86` the TOML shape:
  `OverrideFile { toolchain: ToolchainSection }`,
  and `ToolchainSection` holds `channel: Option<String>`,
  `path: Option<PathBuf>`,
  `components`,
  `targets` and `profile`.
  A document without a `toolchain` key is a deserialization error,
  and so is a `channel` that is not a string.
- `:89-105` `From<T> for OverrideFile`:
  a legacy one-line file whose text is an absolute path becomes `path` and not `channel`.

## What the reader here does with that

`reading_of_rust_toolchain` in `src/lean_rustup_toolchains.rs` follows those forms:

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

Both file names are read,
and the names from both are kept.
rustup uses `rust-toolchain` alone when both are there,
so reading both keeps a toolchain rustup would not select.
That errs toward keeping.
