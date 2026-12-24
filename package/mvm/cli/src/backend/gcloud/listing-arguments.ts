/**
 Words the Compute Engine listing commands share.

 @module
 */

/**
 Flag keeping the warning that names a failed zone, whatever verbosity the
 person's `gcloud` configuration asks for.
 */
export const GCLOUD_KEEP_WARNINGS = '--verbosity=warning';

/**
 The `--zones` argument naming the zones one listing command reads.

 @param zones - ordered zone names

 @returns `--zones=` followed by the comma-separated names

 @example
 ```ts
 gcloudZonesArgument(['us-central1-a', 'us-central1-b']); // '--zones=us-central1-a,us-central1-b'
 ```
 */
export function gcloudZonesArgument(zones: readonly string[],): string {
  return `--zones=${zones.join(',',)}`;
}
