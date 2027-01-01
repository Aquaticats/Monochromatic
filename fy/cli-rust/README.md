# rust-cli-fy

Calls a function of a local Rust library crate from the command line,
by compiling a small Cargo script and running it.

It is the Rust counterpart of [`cli-fy`](../cli/README.md).
The plain-word call,
the `--expr` expression form,
and `--list` are built.
Both call forms await an `IntoFuture` value before printing its output.

## What it does

The recordings type `rust-cli-fy`,
the command name `cargo install --locked --path package/fy/cli-rust` puts on your `PATH`.
They run against a small sample crate with no dependencies in the recording's invented home folder,
so each compile needs no registry access and works offline with the image's nightly Cargo.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

Give a crate and a function name,
and each parameter as one word:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/call-a-function-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/call-a-function-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/call-a-function-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/call-a-function-in-zsh-still-light.svg">
<img src="asset/readme/call-a-function-in-zsh-animated-light.svg" width="714" alt="Terminal recording: rust-cli-fy shows a small crate manifest, source and lockfile, then calls greet with Ada and add with 20 and 22, printing Hello, Ada! and 42.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/call-a-function-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/call-a-function-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/call-a-function-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/call-a-function-in-bash-still-light.svg">
<img src="asset/readme/call-a-function-in-bash-animated-light.svg" width="714" alt="Terminal recording in bash: rust-cli-fy shows a small crate manifest, source and lockfile, then calls greet with Ada and add with 20 and 22, printing Hello, Ada! and 42.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/call-a-function-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/call-a-function-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/call-a-function-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/call-a-function-in-fish-still-light.svg">
<img src="asset/readme/call-a-function-in-fish-animated-light.svg" width="714" alt="Terminal recording in fish: rust-cli-fy shows a small crate manifest, source and lockfile, then calls greet with Ada and add with 20 and 22, printing Hello, Ada! and 42.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/call-a-function-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/call-a-function-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/call-a-function-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/call-a-function-in-pwsh-still-light.svg">
<img src="asset/readme/call-a-function-in-pwsh-animated-light.svg" width="714" alt="Terminal recording in PowerShell: rust-cli-fy shows a small crate manifest, source and lockfile, then calls greet with Ada and add with 20 and 22, printing Hello, Ada! and 42.">
</picture>
</a>

</details>

With `--expr`,
a Rust expression compiles with the crate's public items in scope:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/evaluate-an-expression-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/evaluate-an-expression-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/evaluate-an-expression-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/evaluate-an-expression-in-zsh-still-light.svg">
<img src="asset/readme/evaluate-an-expression-in-zsh-animated-light.svg" width="994" alt="Terminal recording: rust-cli-fy shows a small crate manifest, source and lockfile, then evaluates an --expr expression that builds a Badge and prints [ready].">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/evaluate-an-expression-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/evaluate-an-expression-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/evaluate-an-expression-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/evaluate-an-expression-in-bash-still-light.svg">
<img src="asset/readme/evaluate-an-expression-in-bash-animated-light.svg" width="994" alt="Terminal recording in bash: rust-cli-fy shows a small crate manifest, source and lockfile, then evaluates an --expr expression that builds a Badge and prints [ready].">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/evaluate-an-expression-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/evaluate-an-expression-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/evaluate-an-expression-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/evaluate-an-expression-in-fish-still-light.svg">
<img src="asset/readme/evaluate-an-expression-in-fish-animated-light.svg" width="994" alt="Terminal recording in fish: rust-cli-fy shows a small crate manifest, source and lockfile, then evaluates an --expr expression that builds a Badge and prints [ready].">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/evaluate-an-expression-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/evaluate-an-expression-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/evaluate-an-expression-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/evaluate-an-expression-in-pwsh-still-light.svg">
<img src="asset/readme/evaluate-an-expression-in-pwsh-animated-light.svg" width="994" alt="Terminal recording in PowerShell: rust-cli-fy shows a small crate manifest, source and lockfile, then evaluates an --expr expression that builds a Badge and prints [ready].">
</picture>
</a>

</details>

With `--list`,
the crate's public free function paths print one per line:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/list-public-functions-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/list-public-functions-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/list-public-functions-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/list-public-functions-in-zsh-still-light.svg">
<img src="asset/readme/list-public-functions-in-zsh-animated-light.svg" width="684" alt="Terminal recording: rust-cli-fy shows a small crate manifest, source and lockfile, then lists its public functions: add, greet and text::shout.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/list-public-functions-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/list-public-functions-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/list-public-functions-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/list-public-functions-in-bash-still-light.svg">
<img src="asset/readme/list-public-functions-in-bash-animated-light.svg" width="684" alt="Terminal recording in bash: rust-cli-fy shows a small crate manifest, source and lockfile, then lists its public functions: add, greet and text::shout.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/list-public-functions-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/list-public-functions-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/list-public-functions-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/list-public-functions-in-fish-still-light.svg">
<img src="asset/readme/list-public-functions-in-fish-animated-light.svg" width="684" alt="Terminal recording in fish: rust-cli-fy shows a small crate manifest, source and lockfile, then lists its public functions: add, greet and text::shout.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fy/cli-rust/asset/readme/list-public-functions-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/list-public-functions-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/list-public-functions-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/list-public-functions-in-pwsh-still-light.svg">
<img src="asset/readme/list-public-functions-in-pwsh-animated-light.svg" width="684" alt="Terminal recording in PowerShell: rust-cli-fy shows a small crate manifest, source and lockfile, then lists its public functions: add, greet and text::shout.">
</picture>
</a>

</details>

## Use

Build the command from the repository root.

```bash
# Monochromatic/
pants --no-pantsd export-codegen //package/fy/cli-rust:build
```

The built binary is `package/fy/cli-rust/target/release/rust-cli-fy`.
`cargo install --locked --path package/fy/cli-rust` puts `rust-cli-fy` on `PATH`.

```sh
# run from the repository root using the built binary
./package/fy/cli-rust/target/release/rust-cli-fy package/fs-id/core-rust/Cargo.toml resolve_fs_id /
# or find the crate by its package name in this repository
./package/fy/cli-rust/target/release/rust-cli-fy monochromatic-fs-id resolve_fs_id /
```

The printed answer has the library value's own `Debug` or `Display` text;
the identity above is not quoted here.
Run the same call on this checkout to print a real identity.

`--release` builds and runs Cargo's release profile.
The default is Cargo's debug profile;
the called crate's own `[profile.*]` settings are not inherited because the generated call is its own Cargo package.

```text
rust-cli-fy [--release] <CRATE> <FUNCTION> [WORD]...
rust-cli-fy [--release] <CRATE> --expr '<Rust expression>'
rust-cli-fy <CRATE> --list
```

### Finding the crate

`<CRATE>` is one of:

- a path to a crate's `Cargo.toml`;
- a path to a crate folder holding `Cargo.toml`;
- a bare package name found by `cargo metadata` in the current folder's Cargo workspace;
- a bare package name found in this repository's `package/*/*/Cargo.toml` manifests.

A bare package name is tried in the current workspace first,
then in this repository's `package/*/*/Cargo.toml` manifests,
then as an existing folder on disk.
A workspace package therefore wins over a repository package of the same name,
and a repository package wins over a same-named folder in the current directory.
An existing folder falls back to path lookup when no package has that name.
When `cargo metadata` fails for the current workspace,
the tool shows Cargo's error and stops;
repository search runs only when Cargo ran and found no package of that name,
or when no `Cargo.toml` stands at or above the current folder.

Repository search walks up from the current folder to the nearest ancestor holding a `pnpm-workspace.yaml` file,
the same marker the TypeScript `PNPM_WORKSPACE` root discovery and the sibling `cli-fy` use,
then reads each manifest exactly two folders below its `package/` folder.
It matches the manifest's `[package] name` exactly.
Symbolic links to package folders are skipped.
A bare name from the repository root works;
the root has no `Cargo.toml`,
so the workspace lookup is skipped there.

Two repository packages with one name are refused with a message naming both manifests
and asking for one of the listed paths.
An unreadable or unparsable repository manifest never blocks a lookup;
it is skipped,
and when nothing matches the not-found message names every place searched,
the repository root or that no repository root was found,
the skipped manifests,
and that a path to the crate folder or its `Cargo.toml` always works.
The Rust path in generated code comes from the library target name in Cargo metadata,
not from the package name,
so a crate whose library name differs from its package name still works.

`<FUNCTION>` is the function path inside that library,
such as `resolve_fs_id` or `module::function`.
It must be identifier segments separated by `::`;
anything else is refused before Cargo runs.

A crate folder whose path contains `{` or `}` is refused with a message that names the character:
Cargo expands braces in the config value that carries the lockfile path,
and Cargo offers no lockfile-path option to bypass that expansion.

### Listing a crate's public functions

`--list` takes only `<CRATE>` and lists the crate's public free functions,
one function path per line in sorted order,
as a caller writes them inside that library.
A function in a public module carries its module prefix,
such as `public_module::nested`.
Re-exports inside the crate are followed,
including renamed re-exports,
module re-exports and glob re-exports,
and a function re-exported from another crate is listed under its re-export name.
A glob re-export or module re-export whose target module lies in another crate is not followed;
a warning on standard error names each such re-export.

Methods,
associated functions,
trait methods and underscore re-export names are not listed.
Functions marked `#[doc(hidden)]` are not listed;
call one directly by name if you need it,
because the compiler still resolves it.
Unsafe functions and names needing raw-identifier syntax are left out,
because the plain-word call cannot reach them.
The list still includes `async fn`,
generic and `impl Trait` functions.
A call awaits an `async fn` future;
the plain-word call still cannot call generic or `impl Trait` functions.

`--list` checks the crate's `Cargo.lock` before creating any target folder entry.
A missing or stale lock exits nonzero with the same message and fix the call path gives.
It then builds rustdoc's JSON output on demand with
`cargo rustdoc --locked --manifest-path <manifest> --lib -- -Z unstable-options --output-format json`,
so it needs a nightly toolchain with rustdoc.
It runs under the crate's entry lock and writes no generated script.
`--release`,
a function name and argument words are refused alongside `--list`.
The JSON file is read from `<target_directory>/doc/<library>.json`;
an existing JSON file there is removed before rustdoc runs,
so a failed run cannot return an older list,
and a crate configured with `[build] target` fails naming the missing JSON file.
Cargo's rustdoc run replaces any existing HTML documentation for the crate under `target/doc`;
a later `cargo doc` rebuilds it.
When standard output is a closed pipe,
the listing ends quietly with a success status.

Before deserializing the whole document,
the command reads the JSON's top-level `format_version`
and compares it with `rustdoc_types::FORMAT_VERSION` from the `rustdoc-types` crate it was built with.
On a mismatch it exits nonzero without printing a partial list,
naming both versions and both fixes:
raise the `rustdoc-types` floor in `rust-catalog.toml` to a matching release,
then run `file-enforcer write` and update `package/fy/cli-rust/Cargo.lock`,
or select a nightly whose rustdoc writes the expected format version,
checking a candidate dated nightly with `rustup toolchain install` and its rustdoc JSON output,
then selecting it for `rust-cli-fy` with `RUSTUP_TOOLCHAIN`.
One pair of neighbors is read alike:
version 62 changed only how rustdoc writes statics and extern types,
which the listing never reads,
so a build that reads 61 or 62 also lists a crate from a document of the other.
When the versions match but parsing still fails,
the serde error is reported instead.
A rustdoc build failure,
such as invalid crate source,
exits nonzero with Cargo's diagnostics and no list output.

### Argument words

In the positional form,
unlike `cli-fy`,
words are not parsed as JSON.
Each word is converted to the type the called function's parameter declares,
and the compiler infers that type from the function signature.
A word beginning with `-`,
including a negative number,
is taken as a word without needing a `--` separator.

Supported word types are `&str`,
`&Path`,
`String`,
`PathBuf`,
`bool`,
`char`,
`i8`,
`i16`,
`i32`,
`i64`,
`i128`,
`isize`,
`u8`,
`u16`,
`u32`,
`u64`,
`u128`,
`usize`,
`f32` and `f64`.
A word that does not parse prints an error on standard error and exits nonzero.
An unsupported parameter type or a wrong argument count is a compiler error,
printed on standard error with a failing status and a plain explanation of the supported word types
when the compiler reports the generated converter.

### Expressions

`--expr '<Rust expression>'` compiles the expression in the generated program with the called crate in scope.
Its public items are imported unqualified,
and the crate root is reachable through `::<library>::...`;
that leading `::` also avoids ambiguity when the crate has a public item named like its library.
The expression can therefore use structs,
generics,
methods and closures that the word form cannot express.
For example,
from the repository root:

```sh
./package/fy/cli-rust/target/release/rust-cli-fy package/fs-id/core-rust/Cargo.toml --expr 'resolve_fs_id(std::path::Path::new("/"))'
```

The expression is Rust source the caller chose to run.
It is not escaped or sandboxed:
the generated program compiles it as source and runs whatever it does,
the same as writing a test or calling the crate directly.
Shell quoting applies as usual when passing it on the command line.
An expression with no Rust tokens,
including one with only Rust whitespace or comments,
is refused before building,
and an unterminated block comment is refused with a message naming it.
A trailing `//` comment after code is allowed because the generated program puts the expression on its own lines.

The expression's value is printed with the same `Display`-else-`Debug` rule as a word call,
and a returned `Result::Err` prints on standard error and exits nonzero in the same way.

#### Sharp edges

- `return` and `?` belong to the generated `run() -> Result<(), String>` function.
  A `return` inside a braced block such as `{ return Ok(()); 5 }` exits without printing a value,
  and `?` works only when the error converts to `String`,
  not for every `Result` error or an `Option`.
- A diverging expression such as `panic!("boom")`,
  `std::process::exit(3)` or a bare `return Ok(())` fails to compile with type inference E0282,
  because the generated value has no type to print;
  give it a printable result or call a function returning one.
- Attributes,
  doc comments,
  items and statements followed by a value work as in a block,
  as does a trailing `;` such as `1;`,
  which prints `()`.
  A control-flow statement followed by a value without braces,
  such as `if cond { ... } 5`,
  is not a single expression;
  wrap it in a braced block expression such as `{ if cond { ... } 5 }`.
- The called crate's own dependencies are not nameable unless the crate re-exports them;
  the generated program depends only on the called crate and `std`,
  plus Tokio at the resolved crates.io 1.x version when the crate's host graph contains one.
- The generated Cargo script uses Rust edition 2024.
- A returned value needs `Display` or `Debug`;
  a type with neither gives a compiler error about a missing printing method,
  as it does for the word form.
- The expression text is kept in the generated script under
  `<target_directory>/rust-cli-fy/<hash>/rust_cli_fy_call_<hash>.rs`.
  Each new expression rewrites that single per-crate program and relinks its binary;
  a repeated expression reuses the build only when it was the last call on that crate.

### Async functions

Both the plain-word call and `--expr` await an `IntoFuture` value before printing its result:
a value implementing `std::future::IntoFuture` is converted to its future and polled to completion,
and every `Future` implements `IntoFuture`.
Its output goes to the same `Display`/`Debug` and `Result` handling.
A value that is not an `IntoFuture` prints directly.

The runtime is chosen from the called package's normal dependency graph for the toolchain's host platform,
read with `cargo tree --manifest-path <called> --package <called name> --locked --edges normal,no-proc-macro`:
`--package` selects the called package even when the workspace's `default-members` hides it,
so a sibling workspace member contributes neither its package nor its features.
Normal edges count,
transitive dependencies count,
optional dependencies count only when enabled,
dependencies for other target platforms stay out,
and dev,
build and proc-macro dependencies stay out.
Proc-macro dependencies are excluded because they run while compiling,
not in the call.
The tree lines carry the called build's own enabled features,
so a sibling workspace member,
a dev dependency,
a build dependency or a proc-macro enabling `rt-multi-thread` does not select the multi-thread runtime.
When that graph contains a Tokio 1.x package from crates.io,
the generated program adds `tokio` with `default-features = false`,
the exact resolved version,
and the runtime features it needs:
`rt`,
plus `rt-multi-thread` when it builds the multi-thread runtime.
The runtime is multi-thread when the called crate's own normal Tokio features include `rt-multi-thread`,
and current-thread otherwise.
Adding a runtime feature can add dependency entries in older Tokio versions:
Tokio 1.20 `rt` adds `once_cell` and `rt-multi-thread` adds `num_cpus`,
while Tokio 1.47.1 and later declare `rt = []` and `rt-multi-thread = ["rt"]`.
The command verifies the generated lock before building.
When the Tokio attempt fails for any reason,
including a missing runtime feature whose added package the called crate's lock lacks
or a generated lock Cargo cannot resolve,
the command retries once with the standard-library executor.
When the retry works it prints one standard-error line naming the crate,
Tokio version,
failure,
standard-executor outcome and repair paths.
The call is refused only when the standard-executor retry also fails.
A fallback is kept with the entry under the same key only when the lock decides its cause:
that is an unpinned runtime-feature package (`UnpinnedPackage`) that a manifest or lock change invalidates.
A repeat call on that kept fallback prints the line without rewriting the script or rebuilding the program.
Any other failure caches nothing,
so the next call tries Tokio again.
Such failures include a package missing from an offline registry or index.
A crate whose graph has no crates.io Tokio 1.x gets a small standard-library `block_on` and no new dependency.
That includes a path,
git,
alternative-registry or patched Tokio and Tokio 0.2;
its executor keeps a notified flag so a wake consumed by a nested park is not lost.
An async function in such a crate that calls `tokio::time::sleep` or another Tokio timer or task
panics with `there is no reactor running` because it runs on that standard executor;
use a crates.io Tokio 1.x dependency whose lock can enable the runtime features so the call uses its runtime.

When the graph cannot be read,
the command prints one line on standard error naming the crate and what failed,
and states what the call actually does:
async calls run on the standard executor when the standard-executor attempt works,
or the call is refused when that attempt fails.
The line suggests `cargo tree` with `--locked`,
and the failure caches nothing.
For a stale lock the line says async calls run on the standard executor until the lock is updated when the standard attempt works;
when the lock needs new packages the call is refused,
and the suggested `cargo tree` command carries `--locked` so it cannot rewrite that lock.

The resolved runtime decision is kept with the entry in `tokio-decision.json`.
Its key covers the source lockfile bytes,
the called manifest and its workspace root,
every local package manifest in the normal tree and in the unfiltered package tree,
including proc-macro path dependencies,
and each manifest's workspace root,
`RUSTFLAGS`,
`CARGO_ENCODED_RUSTFLAGS`,
`CARGO_BUILD_RUSTFLAGS`,
`CARGO_TARGET_<triple>_RUSTFLAGS` for the host target,
the host target,
the cache schema number and the tool's own version.
A changed key input,
a missing or corrupt cache file,
or an old schema or tool version reruns the resolution and rewrites the cache.
The filtered graph read and the unfiltered manifest tree read run at the same time,
so fresh calls wait for one graph read rather than two.
The unfiltered manifest tree is read offline with `--edges normal,build,dev`,
falling back to `--edges normal,build` when dev-only registry crates are not downloaded;
local manifests reachable only through such unreadable dev dependencies are left out of the key.
Also left out are Cargo config file settings such as `build.rustflags`,
`target.<triple>.rustflags`,
`[env]`,
`build.target` and target config,
`CARGO_BUILD_TARGET`,
rustflags variables for other target triples,
`RUSTC` and `RUSTC_WRAPPER`,
and Cargo or rustc versions beyond the host target;
delete `tokio-decision.json` after changing Cargo config settings.
The host target in the key comes from the tool's compile-time build target on common platforms,
with `rustc -vV` as the fallback for other targets.
`cargo tree` reads the graph for the toolchain's host;
a toolchain whose host differs from the tool's build target therefore reads the graph for its own host
but uses the tool's build target in the cache key,
so delete `tokio-decision.json` after changing the toolchain's host.

A function that is not async runs outside any runtime:
in a crate that uses Tokio,
`tokio::runtime::Handle::try_current()` fails inside a plain function,
while an async function sees the runtime that awaits it.
A plain function that returns a runtime-bound future such as `tokio::spawn` or `tokio::time::sleep`
still runs outside the runtime and panics when that future needs the runtime;
wrapping the call in `async { ... }` in `--expr` runs it on the runtime,
for example `--expr 'async { job().await.unwrap() }'`.
An async function returning `Result::Err` prints that error on standard error and exits nonzero,
as a plain `Result::Err` does.

Some future shapes are not awaited directly:
`Result<impl Future, _>` is a `Result`,
not an `IntoFuture`,
an `async fn` returning a future resolves to that inner future rather than awaiting it,
and a non-`Unpin` `Box<dyn Future>` does not implement `Future`.
Write an `async { ... }` expression that unwraps and awaits the result,
such as `--expr 'async { Ok::<_, String>(result_future()?.await) }'`,
or await the nested future twice with `--expr 'async { nested().await.await }'`,
or pin the box with `--expr 'Box::into_pin(boxed_future)'` (or await it inside `async { ... }`).
A `Pin<Box<dyn Future>>` and a `Box<dyn Future + Unpin>` are awaited directly.
An expression that returns a future is awaited automatically;
to use `.await` syntax inside the expression itself,
write an async block such as `--expr 'async { fetch().await }'`.
These statements rest on the package's real-call tests and the generated template source.

### Output and errors

A returned value prints with `Display` when its type implements it,
otherwise with `Debug`.
A returned `Result::Ok` prints its payload the same way.
A returned `Result::Err` prints the error on standard error,
with `Display` when the error implements it and `Debug` otherwise,
and the command exits nonzero.
The launched program's exit status is passed back to the shell:
a chosen code such as `exit(7)` or a panic's 101 stays that code,
and on Unix a signal death becomes 128 plus the signal number.

A tool failure prints a message starting `rust-cli-fy:` on standard error and exits 1;
a build failure can be several lines because it includes Cargo's compiler diagnostics.
Compiler diagnostics are read from Cargo's JSON message format and each rendered diagnostic is shown,
with compiler errors first,
then failure notes,
then any remaining warnings.
The generated program allows its own unused-parentheses,
unused-import and unreachable-code lints,
so failed word and expression builds show no warnings about the generated program,
and Cargo commands run with colour off.
The lockfile and nightly-Cargo explanations are chosen only from Cargo's own plain `error:` lines on standard error;
the word-converter explanation follows a compiler diagnostic whose headline mentions `FromCliArgument` for a word call only.
Caller expression text,
including text quoted or printed by the compiler,
never chooses any explanation.
A command-line usage error is reported by `clap` and exits 2.

### Builds and the crate's lockfile

The command runs the `cargo` on `PATH` with `-Zscript` and `-Zunstable-options`;
these options require nightly Cargo.
With a stable Cargo on `PATH`,
the failure message says nightly Cargo is needed and how to select it.

It reads the called crate's workspace `Cargo.lock` before creating entry files;
a missing lock is refused with a message naming `cargo generate-lockfile` as the fix.
It copies the lock into the generated call's entry
and lets `cargo metadata` resolve the generated script,
which may add the generated root package `rust_cli_fy_call_<entry hash>`.
It then checks that every resolved package is pinned in the called crate's lock
and refuses any mismatch,
removing the entry lock and snapshot so a later call cannot trust a refused resolution.
If the called crate's manifest changed without its lock being updated,
the graph diagnostic says whether async calls run on the standard executor until the lock is updated or the call is refused,
and suggests `cargo tree ... --locked` to see the Cargo error;
a lock-policy refusal tells the caller to update the called crate's lockfile
with `cargo generate-lockfile` or `cargo update`.
Later builds use the copied lock without updating it,
and a matching snapshot with the script's root record takes the fast path without running metadata.

All generated files and build output stay under the called crate's Cargo target directory,
the `target_directory` from `cargo metadata`:

- the entry sits at `<target_directory>/rust-cli-fy/<sha256 of the canonical manifest path>/`;
- the generated script is `rust_cli_fy_call_<sha256>.rs`,
  and its binary is `<target_directory>/<profile>/rust_cli_fy_call_<sha256><EXE_SUFFIX>`,
  so different crates and workspace members keep different program paths;
- the entry lock is held from entry setup through the build and until the generated program has started,
  so a second call cannot replace the program before its first exec;
- the target and build directories come from Cargo metadata's `target_directory` and `build_directory`,
  overriding the called crate's own `build.build-dir` config;
  on this machine those two metadata directories can differ;
- the build runs from the called crate's folder so its `.cargo/config.toml` applies;
- `cargo clean` in the called crate removes the generated entries with its own build output.

The called crate's source is never modified.

The generated entry folder and script name depend only on the crate's manifest path,
not the called function or expression:
changing the function,
argument count or expression rewrites the generated script and relinks the binary,
so the repeated-call measurements below are for an identical call.

## Measurements on this machine

Measured on 2026-12-19 on this machine with the release binary of this package.
The called crate was a copy of `package/fs-id/core-rust` without its `target/` folder.
The prebuilt arm ran `cargo build --lib --offline` in the copy before its first `rust-cli-fy` call.
Each arm ran interleaved first-call trials,
alternating which arm ran first,
and each trial made repeated calls of `resolve_fs_id /`.
The elapsed time covers the whole `rust-cli-fy` process,
including its Cargo child.

Both locations were measured with the same fixtures and binary:

- inside this repository,
  under `package/fy/cli-rust/target/`,
  where `cargo-shadow` runs every build;
- outside the repository,
  under the home temporary folder,
  where `cargo-shadow` passes builds through.

No `cargo-shadow` setting was changed or bypassed;
its per-build cost is a separate task.

Inside the repository:

- First call,
  crate not prebuilt:
  median 3762.8 ms,
  range 3477.0 to 4396.7 ms.
- First call,
  crate prebuilt:
  median 1189.3 ms,
  range 1125.1 to 1385.9 ms.
- Repeated call,
  crate not prebuilt:
  median 218.8 ms,
  range 184.1 to 379.1 ms.
- Repeated call,
  crate prebuilt:
  median 277.5 ms,
  range 216.6 to 692.6 ms.
- Preparation build in the prebuilt arm:
  median 3361.7 ms,
  range 3264.5 to 3497.6 ms.
- The README example `package/fs-id/core-rust/Cargo.toml resolve_fs_id /` from the repository root:
  repeated-call median 267.3 ms,
  range 257.2 to 268.4 ms.

Outside the repository:

- First call,
  crate not prebuilt:
  median 3396.9 ms,
  range 3112.4 to 3531.5 ms.
- First call,
  crate prebuilt:
  median 521.0 ms,
  range 385.6 to 720.8 ms.
- Repeated call,
  crate not prebuilt:
  median 70.2 ms,
  range 62.8 to 165.2 ms.
- Repeated call,
  crate prebuilt:
  median 73.4 ms,
  range 54.9 to 102.1 ms.
- Preparation build in the prebuilt arm:
  median 2918.9 ms,
  range 2644.3 to 3257.6 ms.

The prebuilt crate's shared target and build directories lowered its first call in both locations.
Repeated calls inside the repository are slower because `cargo-shadow` runs on each build;
outside the repository they are about 70 ms.

### Repository name search

Measured on 2026-12-19 on this machine with three rounds of 25 interleaved trials of the release binary.
The control was a path-shaped missing manifest (`missing/Cargo.toml`),
which stops at canonicalization before any workspace or repository lookup.

- From the repository root:
  - path-shaped miss control:
    median of round medians 1.97 ms,
    round medians 1.91 to 1.99 ms,
    range 1.15 to 4.67 ms;
  - bare-name miss (`monochromatic-fs-idd`):
    median of round medians 6.18 ms,
    round medians 6.11 to 6.63 ms,
    range 4.84 to 21.09 ms;
  - the difference over the control,
    about 4.2 ms,
    is the root walk,
    manifest scan and not-found message.
- From `package/fy/cli-rust`:
  - path-shaped miss control:
    median of round medians 1.91 ms,
    round medians 1.81 to 1.94 ms,
    range 1.12 to 4.53 ms;
  - bare-name miss:
    median of round medians 24.47 ms,
    round medians 24.10 to 24.96 ms,
    range 20.11 to 38.76 ms;
  - that includes the successful `cargo metadata` lookup of the current workspace,
    which runs before the repository scan.

The scan reads `package/*/*/Cargo.toml` directly without a Git file listing or a cache,
about 4 ms at the root,
far below the 160.8 ms the design proposal measured for a search without an index.

### What awaiting async calls costs

Measured on 2026-12-19 on this machine in one session with the release binary that awaits async calls against one built from the commit before that support.
Both binaries called the same plain function `value() -> String` on three fixture crates:
a crate without Tokio,
a crate with a direct normal Tokio dependency (features `rt` and `time`),
and a crate whose dependency graph reaches Tokio transitively through a path dependency.
Every trial ran both binaries interleaved,
alternating which binary ran first for each crate pair and rotating the crate order.
Fresh calls used a fresh fixture copy and build directory.
Repeat calls used a separate fixture copy warmed by one call of the same binary,
so the measured repeat call reused an already-built entry.
Seven trials ran for each of fresh and repeat calls.

- Fresh call,
  crate without Tokio:
  - branch median 284.6 ms,
    range 269.7 to 291.9 ms;
  - main median 231.2 ms,
    range 219.0 to 275.8 ms;
  - branch/main ratio median 1.22,
    range 1.06 to 1.30.
- Fresh call,
  crate with direct Tokio:
  - branch median 796.3 ms,
    range 747.9 to 870.4 ms;
  - main median 734.4 ms,
    range 699.2 to 829.6 ms;
  - branch/main ratio median 1.05,
    range 0.99 to 1.20.
- Fresh call,
  crate with transitive Tokio:
  - branch median 783.5 ms,
    range 772.7 to 1068.0 ms;
  - main median 735.3 ms,
    range 694.9 to 989.3 ms;
  - branch/main ratio median 1.08,
    range 1.03 to 1.14.
- Repeat call,
  crate without Tokio:
  - branch median 40.4 ms,
    range 38.8 to 56.4 ms;
  - main median 41.8 ms,
    range 38.9 to 64.8 ms;
  - branch/main ratio median 0.96,
    range 0.87 to 1.04.
- Repeat call,
  crate with direct Tokio:
  - branch median 42.3 ms,
    range 38.5 to 75.2 ms;
  - main median 42.6 ms,
    range 40.7 to 46.6 ms;
  - branch/main ratio median 0.99,
    range 0.86 to 1.61.
- Repeat call,
  crate with transitive Tokio:
  - branch median 46.5 ms,
    range 40.2 to 62.1 ms;
  - main median 41.6 ms,
    range 38.4 to 53.4 ms;
  - branch/main ratio median 1.05,
    range 0.88 to 1.49.

Strace step split on the repeat calls shows no graph-read process on either binary;
the branch's locate metadata,
Cargo freshness build and generated binary steps stay within main's range,
and the cache check is inside tool overhead.
On fresh calls the filtered graph read and the offline unfiltered-manifest `cargo tree` read run concurrently,
and the filtered tree step measured 103 to 114 ms under strace in this session.

The repeat fallback call was measured in one interleaved session on the old Tokio 1.20.0 fixture whose `rt` feature needs `once_cell` and falls back to the standard executor,
seven trials per binary with the cached fallback decision:
branch median 24.9 ms (range 24.0 to 48.1 ms),
main median 25.7 ms (24.3 to 29.1 ms),
branch/main ratio median 0.97 (0.93 to 1.65).

The graph-read commands were compared in one session on the 297-package `package/git-policy/cli`:
seven rotating trials measured a median of 130.6 ms (range 129.1 to 772.1 ms) for the filtered `cargo tree --edges normal,no-proc-macro`,
131.3 ms (range 128.7 to 144.0 ms) for the unfiltered `cargo tree --edges normal,build,dev`,
147.9 ms (range 145.3 to 149.1 ms) for `cargo metadata --filter-platform`,
and 19.5 ms (range 17.7 to 20.5 ms) for `cargo metadata --no-deps`.
The filtered tree and filtered metadata therefore cost about the same,
and the cache-miss cost grows with graph size.

Keeping the decision with the entry gives up avoiding the graph read on a cache miss,
so fresh calls still pay the tree reads,
and adds a cache file whose key must cover every input the decision reads.
The key includes the lock,
every local manifest in the normal and unfiltered trees and each workspace root,
all four rustflags variables for the host target,
the host target,
schema and tool version,
but leaves out Cargo config file settings,
`CARGO_BUILD_TARGET`,
other target triples' rustflags,
`RUSTC`,
`RUSTC_WRAPPER`,
Cargo and rustc versions,
and local dev-only manifests when an undownloaded dev registry crate blocks the unfiltered tree;
delete `tokio-decision.json` after changing Cargo config settings.
A toolchain whose host differs from the tool's build target reads the graph for the toolchain host
but keys the cache with the tool's build target,
so delete `tokio-decision.json` after changing the toolchain's host.
Reading the graph on every call would make repeat calls pay the tree processes,
resolve dev-only crates that may not be downloaded,
and use workspace-union features instead of the called build's own features.

The absolute times include each command's Cargo metadata lookup and build overhead on this machine;
each ratio is the paired comparison against main on the same crate and trial (rule `TVC`).
These figures rest on the measured trials described here.

## Checks

```text
pants --no-pantsd export-codegen //package/fy/cli-rust:lint.types
pants --no-pantsd export-codegen //package/fy/cli-rust:test
pants --no-pantsd run //:lint.monochromatic-lint -- package/fy/cli-rust
```

Timeout cleanup under an early test-runner kill is described in [tests/README.md](tests/README.md).

The Rust tests push check runs `//package/fy/cli-rust:test` on Linux when a push changes this package
or `package/fs-id/core-rust`.
Before its suite starts,
the runner fetches the two crate sets the fixtures and fs-id calls need
([Fixture target folders](tests/README.md#fixture-target-folders)).
The hand-owned `BUILD` file's `test` target runs the suite with `--success-output=final`,
so a skipped control's reason appears in the log,
and forwards `RUSTUP_TOOLCHAIN`,
so the tool's child Cargo calls use the nightly toolchain the job installed.
The fixtures keep their generated entry and binary under their own `target` folder
and stand alone inside this package's workspace.

The tests skip and print their reason on a runner that lacks what they need:
`the_nightly_explanation_fires_against_real_stable_cargo` in `tests/nightly_cargo_refusal.rs`
when `rustup toolchain list` reports no installed stable toolchain beside the pinned nightly;
`a_timed_out_call_leaves_no_generated_program` in `tests/timeout_cleanup.rs`
when `ps -ww -eo pid=,pgid=,args=` cannot list processes;
and `two_concurrent_calls_on_one_crate_cannot_swap_programs` in `tests/program_swap.rs`
when `strace` cannot be started.
Nextest reports a returning control as passed,
with the reason in the replayed output.

The tests run the built command against `package/fs-id/core-rust` and disposable fixture crates,
covering every listed word type,
negative and hyphen-led words,
every `Display`/`Debug` and `Result` printer combination,
exit codes and signals,
a renamed library target and an `rlib` target,
workspace package lookup and a same-named folder,
repository package-name lookup from the root and its precedence,
duplicate names,
malformed and unreadable manifests,
symbolic links,
and a removed current directory,
opposing concurrent calls,
lock cleanup and stale-lock messages,
the snapshot fast path,
`cargo-shadow`-free and in-repository paths,
crate Cargo config and build directories,
release builds and refusal paths,
and the expression form:
structs,
generics,
methods,
closures,
borrowed temporaries,
qualified and in-scope crate names,
a module named like the library,
template-name collisions,
shared `Display`/`Debug` and `Result` printing,
hostile source text at the expression boundary,
empty,
comment-only and unterminated-comment refusal,
compiler errors whose caller text looks like a tool explanation,
release builds,
switching expressions on one crate,
forced Cargo colour,
JSON compiler diagnostics,
block-body expression syntax,
Unicode whitespace,
and the nightly-Cargo explanation against real stable Cargo,
and `--list` over direct functions,
module paths,
aliases,
glob re-exports,
external re-exports and their warnings,
excluded methods and traits,
unsafe,
raw-identifier and `#[doc(hidden)]` functions,
a module's glob of its parent,
a renamed library,
an empty library,
a broken rustdoc build,
a closed output pipe,
missing and stale locks,
a stale JSON removed before rustdoc,
format-version mismatch at the unit and binary boundaries,
and the async controls:
an awaited future without Tokio,
a Tokio timer and runtime check through the resolved Tokio,
current-thread and multi-thread runtime selection with `block_in_place`,
a time-only crate getting the generated `rt` feature without lock changes,
a plain function running outside a runtime,
a plain function returning a runtime-bound future panicking until wrapped in `async { ... }`,
an awaited `Result` keeping its exit status,
a transitive Tokio dependency,
optional Tokio off and on,
a Tokio dependency for another target,
a Tokio dev dependency,
a Tokio build dependency,
a renamed Tokio dependency,
a workspace-inherited Tokio dependency,
a Tokio dev dependency enabling `rt-multi-thread` and staying current-thread,
a sibling workspace member enabling `rt-multi-thread` and staying current-thread,
a build dependency enabling `rt-multi-thread` and staying current-thread,
proc-macro Tokio dependencies staying out of the generated call,
a path Tokio dependency and Tokio 0.2 staying on the standard executor,
`IntoFuture` values and values that also implement `Display`,
the documented workarounds for `Result<impl Future, _>`,
an `async fn` returning a future and non-`Unpin` boxed futures,
libraries exporting `Some` or a `std` module,
a park inside `poll` not losing the standard executor wakeup,
a workspace root excluded by `default-members` and a selected sibling feature keeping the root current-thread,
an old-shaped Tokio whose `rt` feature adds an unpinned package,
falling back to the standard executor with one line,
and keeping the cached fallback across a repeat call without rewriting the script or rebuilding the program,
an old-shaped Tokio whose fallback came from a package missing in the offline registry,
caching nothing and retrying,
and an old Tokio whose lock pins `once_cell`,
first falling back while the offline registry lacks it,
then running on Tokio once it is present,
a stale lock that only lost entries running on the standard executor,
a stale lock that needs new packages refusing the call,
a timeout control that sees the hung generated program before the kill and leaves no process after it,
the unfiltered tree falling back to `normal,build` and staying offline,
the unfiltered tree command staying offline and locked,
the workspace-boundary test under the build directory,
a failed manifest tree thread start becoming the graph diagnostic,
and the Tokio decision cache:
its key covering host,
lock,
manifest paths and hashes,
all four rustflags variables,
and non-UTF-8 rustflags bytes staying distinct,
a repeat call reusing the cache file without rewriting it,
a manifest edit invalidating the cached runtime decision,
a path dependency's other workspace root edit invalidating the cache,
a proc-macro path dependency manifest edit invalidating the cache,
a tab in a path dependency manifest invalidating the cache,
a lock edit changing the cache key,
a RUSTFLAGS edit invalidating the cache,
a CARGO_BUILD_RUSTFLAGS edit invalidating the cache,
a CARGO_TARGET_<triple>_RUSTFLAGS edit invalidating the cache,
a failed graph read printing one diagnostic line and caching nothing,
schema,
tool version,
semver and required-manifest validation,
the tree parser and explicit `package.workspace` override,
the first-package root-name guard,
a cached standard-executor reason round-tripping,
and a corrupt cache file being rebuilt.

## Status

Unapproved and non-final (rule `SGO`).
Written by Pi on 2026-12-19;
revised after a Claude Sonnet gate review on 2026-12-19;
`--list` added by Pi on 2026-12-19;
revised by Pi on 2026-12-19 to add repository name search;
revised by Pi on 2026-12-19 to answer the gate review of that search;
revised by Pi on 2026-12-19 to answer the gate review of `--list`;
the `--expr` form was added by Pi on 2026-12-19,
revised by Pi on 2026-12-19 to answer its first gate review,
revised by Pi on 2026-12-19 to answer its second gate review,
revised by Pi on 2026-12-19 to await async functions on the standard executor
or the called crate's locked Tokio,
revised by Pi on 2026-12-19 to answer the gate review of async calls,
revised by Pi on 2026-12-19 to cache the Tokio decision in the entry
so repeat calls pay no extra metadata or `rustc` lookup,
revised by Pi on 2026-12-19 to answer the second gate review of async calls,
revised by Pi on 2026-12-19 to answer the third gate review of async calls,
revised by Pi on 2026-12-19 to answer the fourth gate review of async calls,
and revised by Pi on 2026-12-19 to cache only fallbacks the lock decides;
terminal recordings added by Pi on 2026-12-22.
No cross-vendor reviewer has read this revision.
Built,
linted and tested on Linux;
macOS and Windows were not run here.
