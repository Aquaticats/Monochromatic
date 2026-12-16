# Cargo 1.102.0-nightly reads a parent configuration with a different Cargo home

## Symptom

A frozen install in a disposable checkout used a workstation build directory.
The sandbox supplied fresh `HOME` and `CARGO_HOME` folders with no configuration.
A trace of `openat` showed reads of `.rustc_info.json` under the workstation build path.
The first compiler comparison therefore included an explicit setting in the workstation control.

## Root cause

The checkout itself was under the workstation account's home.
Changing the environment left its ancestor path visible through the sandbox's read-only parent mount.
Codex checked the installed Cargo revision `17f7fa48a1bc3040f13acd3dcc62f335db328c70` in the Cargo repository.
The loader walks directories starting at the command's working directory.
It checks the configured Cargo home as an additional source if needed.

```rust
// crates/cargo-util-config/src/loader.rs, walk_tree, lines 249 to 253
for current in paths::ancestors(pwd, self.search_stop_path) {
    let config_root = current.join(".cargo");
    if let Some(path) = self.get_file_path(&config_root, "config", true)? {
        walk(&path)?;
    }
```

The same function checks the Cargo home at lines 264 to 267.
This matches the hierarchical lookup in `doc/book/src/reference/config.md` at that revision.

## Verification

Codex kept the checkout,
Cargo home,
Git inputs and registry files in place.
Inside the same sandbox this command named the file in the workstation account's `.cargo` directory.

```sh
# doc/troubleshooting/cargo-reads-a-configuration-above-the-checkout-despite-a-different-cargo-home.md
cargo config get build.build-dir --show-origin -Zunstable-options
```

After an empty directory covered that ancestor's `.cargo` inside the sandbox,
the same command printed the following message.

```text
# Cargo on the isolated comparison arm at 2026-12-13T15:46:28+00:00
error: config value `build.build-dir` is not set
```

The [compiler traces][counts] now showed reads inside the checkout.
The original observation about repeated compiler probes held in both configurations.

## Verified workarounds

When testing defaults,
give the child a view of the checkout with no inherited configuration.
Keep the registry and Git input mounts available beneath its disposable Cargo home.
Check the effective setting and its origin in that exact view before timing anything.

## What does not work

Changing the home variables alone left the ancestor file visible.
A read-only mount still allowed Cargo to read it.

## Upstream filing artifact

No filing is planned for this documented behavior.
This is a working record by Codex,
pending owner review.

[counts]:
  ../../package/cargo-shadow/cli/doc/the-cost-of-asking-rustc-for-its-version-in-a-frozen-install-2026-12-13.md
