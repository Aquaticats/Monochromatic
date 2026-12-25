# A copy of a uutils program under another name ends with `unknown program`, as uutils 0.10.0 picks it by name

## Symptom

A test copies `/usr/bin/sleep` to a file named `rg` to have a compiled program that waits,
and on `ubuntu-26.04` the copy ends at once:

```text
# what the copy prints
coreutils: unknown program 'rg'
```

The test that waited for that process saw no process.
On a machine with GNU coreutils the same copy waits,
because each GNU program is its own file.

## Root cause

Ubuntu 26.04 ships the Rust programs of uutils in place of most of GNU coreutils,
as one multi-call binary.
It takes the program to run from the name it was started under
([`src/bin/coreutils.rs`](https://github.com/uutils/coreutils/blob/b51998326f467539a6e9a37fb0e054c3171b95c2/src/bin/coreutils.rs#L53-L80)):

```rust
// src/bin/coreutils.rs
let binary = validation::binary_path(&mut args);
let binary_as_util = validation::name(&binary).unwrap_or_else(|| {
```

When that name ends with no program it holds,
and ends with neither `utils` nor `box`,
it calls `validation::not_found`,
which prints the message and exits with status 1
([`src/common/validation.rs`](https://github.com/uutils/coreutils/blob/b51998326f467539a6e9a37fb0e054c3171b95c2/src/common/validation.rs#L27-L35)):

```rust
// src/common/validation.rs
pub fn not_found(util: &OsStr) -> ! {
    let _ = writeln!(
        stderr(),
        "coreutils: unknown program '{}'",
        util.maybe_quote()
    );
    process::exit(1);
}
```

## Verification

Versions:
`coreutils` 0.10.0 from crates.io (commit `b51998326f467539a6e9a37fb0e054c3171b95c2`),
built here with only `du`;
the GitHub image `ubuntu-26.04` 20261214.36.1,
where [run 51717164375](https://github.com/Aquaticats/Monochromatic/actions/runs/51717164375) failed on it.

Harness,
run with the multi-call binary as its argument:

```bash
# uutils_copy_under_another_name.sh: $1 is a uutils multi-call binary
folder=$(mktemp --directory "$HOME/temp/agent/uutils-copy.XXXXXXXX")
cp "$1" "$folder/du"
cp "$1" "$folder/rg"
"$folder/du" --version; echo "du: $?"
"$folder/rg" --version; echo "rg: $?"
echo "$folder"
```

Clean:
the copy named `du` prints `du (uutils coreutils) 0.10.0` and `du: 0`.

Failing:
the copy named `rg` prints `coreutils: unknown program 'rg'` and `rg: 1`.

## Verified workarounds

A test that needs a compiled program under a name of its choosing compiles one:
`package/search-shadow/cli/tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs`
writes a program that sleeps and compiles it with the `rustc` beside the `cargo` that built the tests.
Its six tests passed with GNU coreutils and with uutils `du` bound over `/usr/bin/du`,
and on the GitHub image in [run 51723623954](https://github.com/Aquaticats/Monochromatic/actions/runs/51723623954).

Tradeoff:
the test compiles one more program on each run.

## What does not work

Copying another program of the multi-call binary under the wanted name:
the name decides,
so every copy of that binary behaves the same.

## Upstream filing decision

Nothing to file.
No file of `.out-of-scope/` covers it.

1.  Upstream's fault:
    no.
    The dispatch by name is what `src/bin/coreutils.rs` is written to do.

Constraint 1 fails,
so the other five were not examined and no draft is kept.
