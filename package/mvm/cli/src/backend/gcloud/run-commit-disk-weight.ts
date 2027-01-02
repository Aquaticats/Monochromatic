/**
 The disk-weight scope a Google Cloud `run-commit` guest command runs under.

 The probe read `io.weight` inside a root-started `systemd-run --scope` on
 Ubuntu 24.04.5 in Compute Engine (`doc/what-the-google-cloud-probe-measured.md`,
 section `3. Disk weight`), with `--expand-environment=no`. The weight is the
 repository's lowest, `LOWEST_DISK_WEIGHT` of
 `@monochromatic-dev/container-limit-core` (`package/container-limit/core/src/index.ts:35`),
 which no per-command control group may exceed (rule `RXI`).
*/

//region Constants

/**
 Lowest disk weight a per-command control group carries, equal to
 `@monochromatic-dev/container-limit-core`'s `LOWEST_DISK_WEIGHT`.
 */
export const RUN_COMMIT_DISK_WEIGHT = 10;

/**
 Slice the guest command's scope runs in, named once so every scope uses it.
 */
export const RUN_COMMIT_SCOPE_SLICE = 'workload.slice';

/**
 Whether the probe found `io.weight` in a fresh Compute Engine Ubuntu guest:
 true on 2026-12-19.
 */
export const GCLOUD_GUEST_IO_WEIGHT_AVAILABLE = true;

/**
 The one line written to standard error when the guest cannot carry a disk
 weight, copied from `@monochromatic-dev/container-limit-core`'s
 `DISK_WEIGHT_UNAVAILABLE_NOTE` (`package/container-limit/core/src/index.ts:63`).
 */
const DISK_WEIGHT_UNAVAILABLE_NOTE =
  'container-limit-core: this machine\'s control groups offer no io.weight disk weight, so containers start without the disk-weight limit; the memory, CPU and process limits stay';

//endregion Constants

//region Command words

/**
 The guest words one `run-commit` command runs as: wrapped in a root-started
 `systemd-run` scope with the lowest disk weight when the guest offers
 `io.weight`, or the words alone with the helper's one stderr line when it does
 not.

 @param words - guest command words, such as `sh -c <script>`

 @param ioWeightAvailable - whether the guest's control groups offer `io.weight`

 @param stderr - sink the one absence line is written to

 @returns the guest words to run

 @example
 ```ts
 gcloudGuestCommandWords({ words: ['sh', '-c', 'true'] });
 ```
 */
export function gcloudGuestCommandWords({
  ioWeightAvailable = GCLOUD_GUEST_IO_WEIGHT_AVAILABLE,
  stderr = process.stderr,
  words,
}: {
  readonly ioWeightAvailable?: boolean;
  readonly stderr?: { readonly write: (chunk: string,) => boolean; };
  readonly words: readonly string[];
},): readonly string[] {
  if (!ioWeightAvailable) {
    stderr.write(`${DISK_WEIGHT_UNAVAILABLE_NOTE}\n`,);
    return words;
  }
  return [
    'sudo',
    '--non-interactive',
    '--',
    'systemd-run',
    '--scope',
    '--expand-environment=no',
    `--slice=${RUN_COMMIT_SCOPE_SLICE}`,
    `--property=IOWeight=${String(RUN_COMMIT_DISK_WEIGHT,)}`,
    '--',
    ...words,
  ];
}

//endregion Command words
