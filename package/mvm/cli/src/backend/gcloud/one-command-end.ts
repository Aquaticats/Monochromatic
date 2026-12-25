/**
 The end Google Cloud holds over a machine made for one command: `run` and
 `run-commit` destroy their machine when the command ends, and a maker that dies
 without doing so (SIGKILL, the out-of-memory killer, a power loss) would leave a
 machine that bills until a person finds it.

 Compute Engine cannot move the end of a running machine: `gcloud compute
 instances set-scheduling`, the command that changes `--max-run-duration`, is
 for a stopped machine only (its `--help`, Google Cloud SDK 596.0.1). So the end
 is set once, at the create, far enough away that only a forgotten machine meets
 it.

 @module
 */

//region The end

/**
 How long Google Cloud lets a machine made for one command run before it
 deletes it.

 One day. A command here is cut off by mvm itself after one hour
 (`GCLOUD_EXEC_TIMEOUT_MS`), and jobs of two hours are ordinary in this
 repository, so twelve such jobs fit before the end. A forgotten machine of the
 default size, `n4-highcpu-4` in Montreal, then costs at most about 0.71 USD on
 spot and 4.05 USD on standard (0.02964 and 0.168556392 USD per hour, Google's
 price pages read on 2026-12-19,
 `doc/what-the-google-cloud-probe-measured.md`), where an end met by a command
 that still works loses everything that command made.
 */
export const GCLOUD_ONE_COMMAND_DELETE_AFTER = '24h';

/**
 Environment variable naming another end for the machines of `run` and
 `run-commit`, as the duration `--max-run-duration` takes, such as `3d` for a
 job longer than the default or `30m` for one its caller bounds.
 */
export const GCLOUD_ONE_COMMAND_DELETE_AFTER_ENV = 'MVM_GCLOUD_ONE_COMMAND_DELETE_AFTER';

/**
 The end a machine made for one command gets.

 @returns what {@link GCLOUD_ONE_COMMAND_DELETE_AFTER_ENV} names, or
 {@link GCLOUD_ONE_COMMAND_DELETE_AFTER} when it is unset or blank

 @example
 ```ts
 gcloudOneCommandDeleteAfter(); // '24h'
 ```
 */
export function gcloudOneCommandDeleteAfter(): string {
  /**
   Value of the variable without surrounding space, empty text when unset.
   */
  const named = (process.env[GCLOUD_ONE_COMMAND_DELETE_AFTER_ENV] ?? '').trim();
  return (named === '') ? GCLOUD_ONE_COMMAND_DELETE_AFTER : named;
}

//endregion The end
