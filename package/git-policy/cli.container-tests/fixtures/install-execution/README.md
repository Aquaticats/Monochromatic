# Install execution reference fixtures

Status: unapproved and non-final.
Captured from the live TypeScript install command and step runner;
open: the Rust port and its binding.

## Boundary and source revision

These fixtures freeze the behavior of
`package/git-policy/cli/bin/native-install.ts` and
`package/git-policy/cli/bin/native-install-step-runner.ts`
at commit `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.

They cover the command line,
the install plan and its release checks,
the machine-global lock repair,
the lock commit and its refusals,
the sample commit timing record and service journal,
the dry-run plan,
the step runner's printed lines and failures,
and the rejected inputs of both modules.

The captured command and step runs use only disposable checkouts,
explicit temporary `HOME`, `XDG_CONFIG_HOME`, `XDG_RUNTIME_DIR` and `TMPDIR`,
and inert stand-in programs for `pants`, `git`, `journalctl` and `chromapm`.
The stand-in `pants` updates the lockfile as a fake tool registry,
and the stand-in `chromapm` updates only the fixture machine-global lock.
No real installation,
package manager,
systemd manager,
network,
credential or host change was used.

## Fixture files

- `install-command.json`:
  runs of `native-install.ts` over disposable checkouts,
  recording status,
  both streams,
  commit subjects,
  lockfile text,
  committed lockfile text,
  staged path names,
  machine-global lock text,
  and the recorded stand-in calls.
  Cases cover the accepted install and dry run,
  the older global lock row and its absence or newer value,
  an unchanged lock,
  a staged lock,
  a concurrent lock write and a concurrent commit,
  a command and release mismatch,
  the root-modes floor and an older release,
  failed,
  timed-out and signal-interrupted steps,
  a linked worktree timing record,
  and rejected command lines and deadlines.
- `step-runner.json`:
  runs of `runStep` with inert step programs,
  recording printed lines,
  returned combined output or `NativeGateError` name and message.
  Cases cover summary lines from both streams,
  a quiet step,
  nonzero exit,
  timeout,
  signal interruption and a missing program.

## Normalizations

- The disposable fixture directory in inputs,
  outputs,
  recorded calls and rejection messages is written `<root>`.
- The installer working directory in recorded `git` calls is written
  `<installer-working-directory>`.
- The sample commit duration in `== the sample commit took N ms` is written
  `<milliseconds>`.
- The `--since` argument of `journalctl` is written `--since=<journal-since>`.
  The Rust test checks the timestamp format and that its distance from the run
  is within one minute.
- Git's abbreviated blob names in `index` lines are written
  `<before-blob>..<after-blob>`,
  and a short commit name in `[main ...]` is written `<commit>`.
- The runtime detail after `could not be run: ` is written `<start-error>`.
- The custom timeout and signal stand-in bodies are recorded as
  `<pants-stand-in>`,
  because they are not part of the input contract.
- The step runner's script argument is written `<script>` in inputs.

No timing value is compared.
The timeout case stops a sleeping stand-in after one second,
and the signal case ends its stand-in with `SIGKILL`.

## Capture and stability

The capture used Node `v26.15.1` and imported the TypeScript modules directly.
Every case ran twice under separate disposable `HOME`,
`XDG_RUNTIME_DIR`,
`TMPDIR` and scratch roots with `DBUS_SESSION_BUS_ADDRESS` unset.
`diff -r` of the two output directories reported no difference,
including every rejection path.
The TypeScript capture generator is not committed.

## Reproduce

From the repository root,
recheck the committed corpus with the Rust nextest target:

```sh
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- --test install_execution
```

To recapture from the live TypeScript,
run a scratch Node program outside the worktree that imports
`package/git-policy/cli/bin/stand-in-install-programs-for-tests.ts`,
`package/git-policy/cli/bin/install-fixture-checkout-reads-for-tests.ts`,
`package/git-policy/cli/bin/native-gate-run.ts` and
`package/git-policy/cli/bin/native-install-step-runner.ts`.
Create each fixture with `createInstallFixture`,
run `native-install.ts` through `runGateCommand`,
apply the normalizations listed here,
and compare two runs with `diff -r`.

## Limitations and gaps

- The journal read uses a stand-in that prints one fixed entry,
  so the corpus checks the arguments and printed heading rather than a real
  journal.
- The service journal timeout branch is not captured,
  because the stand-in answers at once.
- The root-mode mismatch cases use the stand-in's release line rather than a
  real wrapper build.
- Process creation failure details are normalized because Node and Rust word
  operating system errors differently.
