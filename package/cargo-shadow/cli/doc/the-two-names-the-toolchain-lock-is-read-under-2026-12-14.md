# The two names the toolchain lock and its environment record are read under

**Unapproved and non-final.**
This is an agent's record of what the cargo shadow reads at `2026-12-14`,
and only the owner declares the work complete.

## Why the names changed

The owner directed the move away from Meta Package Manager under the hood
and renamed the command that writes these files:
`chromapm` was approved at `2026-12-14T10:37:33+00:00`,
and `toolchain.*` became `chromapm.*`
(`doc/handover/cli-git-rust-implementation.md`,
section "Move away from Meta Package Manager").

Cargo shadow does not write either file.
It reads them,
so the rename reaches it as a reading that accepts both names while existing checkouts,
existing global folders and the installs that have not been re-run still hold the old one.

## The names, and the order they are read in

The file that pins the toolchains the repository builds with is read under:

- `chromapm.lock.json`,
  the name the renamed tool writes;
- `toolchain.lock.json`,
  the name an install older than the rename left.

The generated environment record inside a checkout's `.cache` folder is read under:

- `chromapm.env.json`;
- `toolchain.env.json`.

Both lists are the constants `TOOLCHAIN_LOCK_NAMES` and `TOOLCHAIN_ENVIRONMENT_NAMES` in `src/constants.rs`,
and every reader takes the order from the constant rather than spelling a name itself.

Two readings use them:

- `pinned_toolchain` in `src/toolchain.rs`,
  which answers the toolchain the shadow's own cargo calls run under.
  It takes the current name first and the older one only when the current one is not there,
  so a checkout that holds both is answered by `chromapm.lock.json`,
  and the warning that overrides `RUSTUP_TOOLCHAIN` names the file it actually read.
  Two files that name different toolchains are not a warning:
  the current file is the state the renamed tool wrote,
  and the older one is what an install left beside it.
- `pins_in` in `src/lean_rustup_toolchains/pins/pin_sources.rs`,
  which builds the set the nightly retirement asks about.
  It reads every name of both files and keeps every nightly any of them names,
  because a tree built under the toolchain the older file names still needs that toolchain.

## A file that cannot be read is refused

A pin file that is there and cannot be read is not a file that pins nothing,
whichever of the two names it sits at:

- the toolchain choice answers the refusal with the file's path and the reason,
  and does not fall through to the other name,
  because the file it could not read may pin the toolchain the checkout builds with;
- the retirement keeps every dated nightly and names the file,
  as it does for every pin file it could not read
  (`doc/how-rustup-reads-a-pin-file.md`,
  section "What the reader here does with that").

## What this does not rename

`rust-toolchain` and `rust-toolchain.toml` are rustup's own file names and keep both their spellings and their readings.
`toolchain.rs` keeps its name:
it reads the toolchain,
and the file it reads is not what names the module.
`Cargo.lock` is cargo's,
`toolchain.plan.jsonc` is the released tool's plan and not a pin,
and neither is read here.

## What holds it

`src/toolchain_tests.rs` holds the choice:
both names of the lock,
the current name winning when a checkout holds both,
an unreadable lock under either name,
an unreadable current lock beside a readable older one,
text that is not the lock's JSON under either name,
and a folder that holds neither name.

`src/lean_rustup_toolchains_tests.rs` holds the retirement:
a nightly only the current lock names,
a nightly only the current environment record names,
a checkout that holds both names of either file and keeps every nightly both name,
a lock nothing can read under either name,
and an environment record nothing can read under either name,
each with the control that shows the nightly goes once the file no longer stands in its way.

## What is open

The generator still writes `toolchain.lock.json` and `.cache/toolchain.env.json` at this checkpoint,
and the released tools still install them under those names.
Writing the new names is the renamed tool's work and not this package's,
so a pass that reads only the current names here would find nothing until that lands.
That is why both names are read rather than the old one being dropped.
