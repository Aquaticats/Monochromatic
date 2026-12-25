# Why one working day makes thousands of Cargo build folders

Status:
measured,
and the change it asks for is being built.
The first two sections are from 2026-12-23 between 22:58 and 23:10 (America/Toronto,
UTC-05:00),
the others from 2026-12-24 between 00:06 and 00:24.
The build tree under `~/.cargo/build` was being written by other sessions during every measurement,
so every count below names the moment it was taken and the command that took it.

## What the tree holds

`~/.cargo/config.toml` sets:

```toml
# ~/.cargo/config.toml
[build]
build-dir = "/home/user/.cargo/build/{workspace-path-hash}"
```

Every folder below `/home/user/.cargo/build` is one Cargo build tree for one workspace manifest path,
or one such tree under a toolchain-keyed folder that `cargo-shadow` chose.
The rest of this page names which command made each kind of folder,
why the same project gets a new folder again and again,
how much is built more than once,
and which change stops the most with the least cost.

## 1. How Cargo makes the `{workspace-path-hash}` folder name

The installed Cargo is `cargo 1.103.0-nightly (27b02cce6 2026-12-18)`.
Its source at commit `27b02cce6f8ff92dbf8656e555562a9f7af4c850` (`rust-lang/cargo`)
expands the template in `src/context/mod.rs`,
lines 753 to 758:

```rust
# rust-lang/cargo at 27b02cce6f8ff92dbf8656e555562a9f7af4c850, src/context/mod.rs
("{workspace-path-hash}", {
    let real_path = std::fs::canonicalize(workspace_manifest_path)
        .unwrap_or_else(|_err| workspace_manifest_path.to_owned());
    let hash = crate::util::hex::short_hash(&real_path);
    format!("{}{}{}", &hash[0..2], std::path::MAIN_SEPARATOR, &hash[2..])
}),
```

`short_hash` (`src/util/hex.rs`,
lines 7 and 30) formats the `u64` from `hash_u64`
as the little-endian bytes in hexadecimal,
and `hash_u64` (lines 11 to 15) hashes the value with `StableHasher`,
which `src/util/hasher.rs` line 6 names as `rustc_stable_hash::StableSipHasher128`.
The value hashed is `&real_path`,
a `Path` to the workspace root manifest (`Cargo.toml`).

Only that canonical path goes into the name.
The compiler and the toolchain version are not inputs,
and neither is the Cargo version:
`custom_build_dir` never reads a version,
and the folder-wide `{workspace-path-hash}` template in the user configuration has no other variable.
`{workspace-root}` and `{cargo-cache-home}` are other template variables of the same setting,
but the configured template uses only `{workspace-path-hash}`.
A Cargo upgrade or a toolchain change therefore keeps the same folder name for the same canonical manifest path,
unless Cargo's hash implementation or the path itself changes.
The canonicalization resolves a symbolic link in the path,
so two spellings that resolve to the same manifest path give one folder.

The positive control for this reading is a scratch workspace whose manifest path is `$scratch/hello/Cargo.toml`,
built through the installed `cargo`.
Cargo created the folder `/home/user/.cargo/build/2c/27eeb35acd8804` for it.
A small Rust probe built from `rustc-stable-hash 0.1.2` reproduces that name from the manifest path:

```sh
# doc/why-one-day-makes-thousands-of-build-folders.md
rustc --edition 2024 hashpath.rs --extern rustc_stable_hash=librustc_stable_hash.rlib -o hashpath
./hashpath "$scratch/hello/Cargo.toml"
# prints: 2c 27eeb35acd8804
```

`hashpath.rs` canonicalizes its argument as Cargo does,
hashes the path as `Path` with `StableSipHasher128`,
and prints the first two hex digits as the shard and the rest as the folder name.
It printed `2c 27eeb35acd8804`,
the shard and name of the folder Cargo made.

## 2. How `cargo-shadow` places a build

`cargo-shadow` is linked first on `PATH` as `cargo`,
so a `cargo` command in a shell runs the shadow first,
and the shadow runs the real Cargo as its child or replaces itself with it.
The arguments and the working directory reach the real Cargo unchanged.

Before starting the real Cargo,
the shadow may set `CARGO_BUILD_BUILD_DIR` for that child only.
The README section "Keeping the build folders lean",
mechanism A,
describes the rule,
and `src/lean_keyed_folder.rs` `apply_keyed_build_dir` (line 536) implements it:

```rust
# package/cargo-shadow/cli/src/lean_keyed_folder.rs
let start: PathBuf = crate::shadow_step::start_dir(arguments, working_directory);
let Some(found) = crate::workspace::find_cargo_root(&start) else {
    return;
};
let Ok(root) = fs::canonicalize(found) else {
    return;
};
let folder: PathBuf = keyed_build_dir(&base, &toolchain, &root);
leave_ledger(&folder, &root);
mark_built(&folder, arguments);
command.env(BUILD_DIR_VARIABLE, &folder);
```

- The workspace path Cargo sees is the same path the caller gave it:
  `start_dir` (`src/shadow_step.rs`,
  line 339) takes the directory of `--manifest-path` when present,
  otherwise the working directory moved by `-C`.
  `find_cargo_root` walks up from there to the workspace manifest.
  The shadow does not change the working directory or add `--manifest-path`.
- `apply_keyed_build_dir` returns early when `CARGO_BUILD_BUILD_DIR` is already set,
  when `build.build-dir` in `$CARGO_HOME/config.toml` does not end in `{workspace-path-hash}`,
  or when no toolchain is named by a leading `+toolchain` argument or `RUSTUP_TOOLCHAIN`.
  In those cases Cargo uses its own configuration and the `{workspace-path-hash}` folder from section 1,
  and no ledger is written.
- When it does apply,
  the folder is `<base>/toolchain/<toolchain>/<xx>/<14 hex>`,
  where `base` is the part of `build.build-dir` before `{workspace-path-hash}`,
  `toolchain` is the string from `+toolchain` or `RUSTUP_TOOLCHAIN` (not the compiler's version),
  and the key is the first 16 hex digits of `SHA-256` of the canonical workspace root
  (`workspace_key`,
  line 197).
  The key is over the workspace root directory here,
  where Cargo's own hash is over the manifest path.
- `leave_ledger` writes `.cargo-shadow-workspace` in the folder,
  naming that workspace root.

### Two builds of one scratch workspace

The scratch workspace is a single binary crate named `hello`,
at the canonical root `$scratch/hello`.
Its manifest was built through the installed `cargo` (the shadow) three times:

```sh
# doc/why-one-day-makes-thousands-of-build-folders.md
env -u CARGO_BUILD_BUILD_DIR -u CARGO_HOME -u RUSTUP_TOOLCHAIN \
  cargo build --manifest-path "$scratch/hello/Cargo.toml"
env -u CARGO_BUILD_BUILD_DIR -u CARGO_HOME -u RUSTUP_TOOLCHAIN \
  RUSTUP_TOOLCHAIN=nightly-2026-12-23 \
  cargo build --manifest-path "$scratch/hello/Cargo.toml"
env -u CARGO_BUILD_BUILD_DIR -u CARGO_HOME -u RUSTUP_TOOLCHAIN \
  RUSTUP_TOOLCHAIN=nightly-2026-12-23-x86_64-unknown-linux-gnu \
  cargo build --manifest-path "$scratch/hello/Cargo.toml"
```

The builds made three folders for the same workspace and the same compiler:

- `/home/user/.cargo/build/2c/27eeb35acd8804`,
  from the build with no `RUSTUP_TOOLCHAIN`:
  the shadow set nothing,
  so Cargo used its own template.
  A second build with the same environment reported `Fresh` and reused that folder.
- `/home/user/.cargo/build/toolchain/nightly-2026-12-23/2f/0e06d2eabf6848`,
  whose `.cargo-shadow-workspace` names `$scratch/hello`,
  and whose key `0e06d2eabf6848` is the first 16 hex digits of
  `sha256sum` of the canonical root text.
- `/home/user/.cargo/build/toolchain/nightly-2026-12-23-x86_64-unknown-linux-gnu/2f/0e06d2eabf6848`,
  the same key under a second toolchain string for the same installed compiler.
  The two toolchain strings are spellings the machine uses:
  `chromapm.plan.jsonc` sets `RUSTUP_TOOLCHAIN` to the dated name,
  while directory names under `~/.rustup/toolchains/` carry the full triple.

So the path Cargo sees does not change between builds,
and the key is stable for the same canonical workspace root,
but the folder changes when the toolchain string changes,
even when the compiler binary is the same.
The first two folders are about 4.6 MB each.
All three are build folders this measurement created under the real `~/.cargo/build`.

## 3. Whose the folders are

Measured on 2026-12-24 with `du --max-depth=2` between 00:06 and 00:21:
the tree held 1,189 GB,
of it 44 GB in the folders the shadow names (`toolchain/<name>/`)
and 1,145 GB in 2,497 folders Cargo names.

The name of a folder says which manifest it was built for,
but only to somebody who has the path already.
So the paths of 80 manifests were tried in the main checkout
and in each of 4,337 worktree names found in branches,
merge messages and the state files,
about 347,000 paths,
and hashed as section 1 describes:

- **Worktrees that are gone:**
  600 folders,
  657 GB,
  from 110 worktrees.
- **Worktrees that stand:**
  94 folders,
  82 GB.
- **The main checkout:**
  4 folders,
  20 GB.
  Most of its builds go to the folders the shadow names.
- **No owner found:**
  1,799 folders,
  386 GB.
  1,062 of them are below 100 MB.
  The compiled programs in 16 of 110 sampled folders still said where they were built:
  worktrees whose names were missing from the list,
  containers with their own `/cargo`,
  and folders that tests make under a temporary folder.

Of the 657 GB,
451 GB in 108 folders belong to `package/git-policy/cli.container-tests`,
about 4 GB for each build of it in a new worktree.

## 4. Why so many in one day

Each worktree has a path of its own,
so each package built in it gets a folder of its own (section 1),
and a removed worktree's folder can never be used again.
Agents make and remove about a hundred worktrees a day here.
The cleanup takes a folder a day after its last build,
and it cannot do better:
Cargo's own folders carry no record of their workspace,
because the shadow writes its ledger only where it names the folder itself (section 2).

## 5. What stops the most

1.  **Take the folder of a gone workspace at the next pass.**
    This frees 657 GB of 1,189 GB measured here,
    and costs a build nothing,
    because no build can use such a folder.
    It needs a ledger in the folders Cargo names too.
2.  **Name the owner of the rest.**
    The same ledger answers this for every later folder.
3.  **Fewer or smaller folders for one worktree,**
    first those of `cli.container-tests`.
    What a build there needs was not measured yet.

## What went wrong in the first counts

- The first list of sizes took each size from an older list by line number.
  Folders had been added in between,
  so sizes stood beside the wrong folders:
  one listed with 15 GB held 188 KB.
  The sum was near the truth and hid it.
  The numbers on this page are from one `du` over the whole tree.
- Paths in a folder's dependency files name the sources and not the workspace:
  a build in a worktree that uses a package of the main checkout names the main checkout.

## Positive controls

- The hash program names the folder Cargo made for a new scratch workspace (section 1).
- The same program found 698 of the folders above,
  which a wrong hash would not find once.

## After the first pass

- A folder goes with its worktree from release `0.1.5-alpha.64` of `cargo-shadow` on,
  installed 2026-12-24T03:59-05:00.
  Its first pass removed 474 folders of worktrees that were gone,
  87.80 GiB,
  and kept 2,740.
  It names only the folders of worktrees that stood while a pass looked,
  so those 657 GB went by the bar of a day:
  1,312 folders went between 07:36 and 13:59 on 2026-12-24,
  and issue 7254 is closed.
- The home drive filled up at 2026-12-23T12:47-05:00.
  94,862 build folders were removed by hand that afternoon,
  and 2,453 GiB were free at its end.
  A `git worktree add` took 143 to 273 seconds while that ran and 33 afterwards,
  with the load near 50 both times:
  the drive was the reason,
  not the wrapper.
