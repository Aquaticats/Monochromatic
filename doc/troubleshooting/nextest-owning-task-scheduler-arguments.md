# cargo-nextest 0.9.148 rejects a duplicated `--no-fail-fast` scheduler argument before discovering a test body

## Symptom

Cargo-nextest 0.9.148 rejected the first current-source Windows GNU adapter with:

```text
error: the argument '--no-fail-fast' cannot be used multiple times
```

Public run `39144499822` therefore compiled and discovered no test body in its GNU context.
The other host contexts have separate actual runtime outcomes.
This rejection is a research harness failure,
not an application assertion failure.

## Root cause

The frozen `test:windows-gnu` owner in
[`package/music-player/desktop-app/mise.toml`](../../package/music-player/desktop-app/mise.toml)
already supplied `--no-fail-fast` at line 286:

```toml
runWindowsGnu(['nextest', 'run', '--target', gnuTarget, '--no-fail-fast', '--config-file', 'nextest.windows-gnu.toml'])
```

The research adapter added it again.
The [immutable GNU admission](../audit/depot-windows-gnu-owner-correction-admission-2026-10-18.evidence.json)
retains actual decoded bootstrap equality,
source hashes and the corrected argument boundary.
The GNU expanded owning task now stays byte-identical to its original frozen expansion.
Owners lacking the scheduler flag receive one copy.
Application assertions and default Cargo/Nextest concurrency are unchanged.

## Verification

Version under test:
cargo-nextest 0.9.148.
The installed Nextest 0.9.148 parser reproduced the duplicate diagnostic with exit status 2.
Its single-argument control passed argument parsing and reached a Cargo metadata attempt,
then stopped without compiling or executing a test.
That local parser control does not qualify the application toolchain or tests.

The first local parser probe assumed a Cargo executable under `mise where rust` plus `/bin/cargo`.
That file was absent in the installed Rust backend layout.
The installed `mise which --help` describes executable resolution,
and `mise which cargo --tool=rust@nightly-2026-10-17` resolved the actual Cargo wrapper.
The final parser control invokes the separately qualified installed Nextest binary directly.
No Rust compiler version or build result follows from this parser-only probe.

## Verified workarounds

The continuation runs only the GNU context,
with a 30-minute job cap.
An actual functional outcome still requires its repository-owner execution.

Tradeoff:
the continuation qualifies the corrected argument boundary and parser control only;
it does not run the application assertions under the Windows GNU target or qualify its toolchain.

## What does not work

- Passing `--no-fail-fast` again in the research adapter:
  cargo-nextest 0.9.148 rejects the duplicate argument with the diagnostic in Symptom.
- Assuming Cargo at `mise where rust` plus `/bin/cargo`:
  that file is absent in the installed Rust backend layout.

## Upstream filing decision

No upstream issue or comment was filed,
and no draft is kept.
`.out-of-scope/` holds no entry for cargo-nextest.

1.  Is it really upstream's fault?
    No.
    The command line repeated an option that the frozen owning task already passed once.
2.  Can upstream fix it?
    Not applicable;
    no defect in cargo-nextest is identified.
3.  Are they supporting this use case?
    No;
    the diagnostic rejects the duplicate option in this command line.
4.  Would the repo welcome our contribution?
    Not assessed,
    since no defect or contribution is proposed.
5.  Will they likely fix it?
    Not applicable,
    since no defect is identified.
6.  Have we prototyped a minimal fix compatible with their architecture?
    Not applicable;
    the corrected argument boundary is consumer-side.
