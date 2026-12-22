# Slot usage reference fixtures

## Status

Unapproved and non-final reference corpus for issue 6360.
These files freeze the behavior of the gate slot limiter and its earlier-release lock compatibility
in `package/mutation-test/cli-cargo-mutants` before the Rust port.
The Rust implementation and its nextest controls replay this corpus.
No mutation campaign,
container or real gate was started to capture it.

## Source revision and captured modules

The corpus was captured from the TypeScript sources at commit
`392d0f685a746ea3fcd5407dd1d0f78d623cc1c1` under Node `v26.15.1` and util-linux
`flock 2.42.4`.

Captured modules:

- `package/mutation-test/cli-cargo-mutants/src/gate-slot.ts`.
- `package/mutation-test/cli-cargo-mutants/src/gate-slot-taking.ts`.
- `package/mutation-test/cli-cargo-mutants/src/gate-slot-run.ts`.
- `package/mutation-test/cli-cargo-mutants/src/gate-slot-command.ts`.
- `package/mutation-test/cli-cargo-mutants/bin/gate-slot.ts`.
- `package/mutation-test/cli-cargo-mutants/src/legacy-flock.ts`.
- `package/mutation-test/cli-cargo-mutants/src/legacy-hold-or-give-back.ts`.

## Fixture groups

- `gate-slot-usage.json`:
  the exact usage text exported by `gate-slot.ts`.
- `gate-slot-arguments.json`:
  calls of `parseGateSlotArguments`,
  `splitGateSlotArguments`,
  `slotLockPath` and `slotClaimPrefix`,
  including environment fallbacks,
  repeated options,
  options after the command,
  `--`,
  and every rejected option path.
  The working directory is fixed at `/` so relative lock directories resolve predictably.
- `legacy-flock.json`:
  `probeLegacyLock` and `holdLegacyLock` over absent files,
  free files,
  live and killed old-style `flock` holders,
  directory locks,
  symlinks,
  named pipes,
  a missing `flock`,
  a fake `flock` ending with an unknown status,
  a fake `flock` killed by a signal,
  busy and missing holds,
  and kept and released holds.
- `gate-slot-ownership.json`:
  `takeAnySlot` and `runInSlot` over free slots,
  full slots,
  released generations,
  killed holders,
  foreign-namespace and earlier-boot claims,
  an earlier-release kernel lock,
  directory and named pipe slot-file refusals,
  command status and failure release,
  the first wait notice,
  and the kernel lock held while a command runs.
- `gate-slot-command.json`:
  `runNicedCommand` exit statuses,
  signal status,
  failed start,
  nice priority,
  and signal forwarding to a direct command,
  to a whole process group with workers,
  and after a command leaves a background worker on its own exit.
- `gate-slot-cli.json`:
  the real `bin/gate-slot.ts` entry point for a command status,
  its released claim artifact,
  an unknown option rejection and a missing command rejection.

Each case has an `id`,
an operation or case descriptor,
its inputs and its `expected` outcome.
A successful case records `{"ok":true,"value":...}`.
A rejected case records `{"ok":false,"kind":...,"name":...,"message":...}`.

## Reproduction

The disposable capture driver ran outside the repository with Node `v26.15.1`,
imported the TypeScript modules by file URL,
and created disposable fixture directories under `$HOME/temp/agent`.
It evaluated every case and serialized each file with `JSON.stringify(data, null, 2)` plus a newline.
The driver ran once into one output directory and once again into a second one,
and `diff -r` compared the two directories with no difference.
The driver is not committed,
because the captured rows and outcomes are the durable oracle.

## Normalization limits

Only values that vary between machines or runs were normalized:

- The disposable case root path is replaced by `<root>`.
- The capture process id is replaced by `<pid>`,
  and a separate holder child process id by `<holder-pid>`.
- The message of a JavaScript system failure inside a wrapped tooling error is replaced by `<system error>`.
- The CLI rejection rows strip the Node source frame preamble,
  stack frame lines and trailing Node version banner,
  keeping the exact `CargoMutantsToolingError` message text.

The capture did not normalize clocks,
random values or boot ids because the cases either inject time or use fixed earlier-boot text.
The live foreign-namespace claim uses the host boot id only while capturing and its result is a kind,
never the boot text.
No host process id,
host boot id,
credential or machine identifier remains in the committed files.

## Floors and limitations

- The legacy-lock and ownership cases use the real `flock` program,
  real child processes and disposable local filesystems on Linux.
  The Rust tests replay the same semantics with native test helpers where practical.
- The CLI rejection rows compare the error message text after Node's stack preamble is stripped,
  because the Rust binary does not reproduce Node's stack frame layout.
- The option rows pin the exact TypeScript tooling error sentences and usage text.
- No systemd unit,
  system service,
  real gate directory,
  mutation campaign or network request was used.
