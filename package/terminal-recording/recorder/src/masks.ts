/**
 Declared masks over machine-changing text in a terminal recording.

 The comparison applies every mask to both casts before it compares them.
 Each mask states what it covers so a reader can tell which differences a
 match ignores: clocks, generated logger file paths, durations, versions,
 process numbers and filesystem identities. The cast header's wall-clock
 timestamp is handled beside the header comparison in `compare.ts`.
 */

/**
 One declared mask with the text it replaces.

 @example
 ```ts
 const masked = DURATION_MASK.apply('done in 12 ms');
 // 'done in <duration>'
 ```
 */
export type TextMask = {
  readonly name: string;
  readonly description: string;
  readonly apply: (text: string) => string;
};

/**
 Clock-shaped text: ISO 8601 date and time, or a time of day with seconds.

 Two replays made at different moments differ here and nowhere else.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed clock syntax over one recorded session; no nested quantifiers, linear scan.
const CLOCK_PATTERN = /(?:\d{4}-\d{2}-\d{2}T\d{2}-\d{2}-\d{2}Z|\d{4}-\d{2}-\d{2}[T ](?:\d{2}:\d{2}:\d{2}|\d{6})(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})?|(?<!\d)\d{2}:\d{2}:\d{2}(?:\.\d+)?(?!\d))/gu;

/**
 Duration-shaped text: a number followed by a time unit.

 Measured run times vary between replays and are not a change in the CLI.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed number-and-unit syntax; no nested quantifiers, linear scan.
const DURATION_PATTERN = /\b\d+(?:\.\d+)?\s?(?:ns|µs|us|ms|s|sec|secs|second|seconds|min|mins|minute|minutes|h|hr|hrs|hour|hours)\b/gu;

/**
 Version-shaped text: a dotted three-part version with an optional leading
 `v` and suffix.

 The installed toolchain and package versions can differ between replay
 hosts without the recorded session changing.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed three-part version syntax; no nested quantifiers, linear scan.
const VERSION_PATTERN = /\bv?\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?\b/gu;

/**
 Process-number-shaped text: `pid` or `process` followed by a number.

 Process numbers differ on every run.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed pid label and digits; no nested quantifiers, linear scan.
const PROCESS_PATTERN = /\b(?:pid|PID|process)\s*[:=#]?\s*\d+\b/gu;

/**
 Generated logger file paths: the day folder, timestamp and UUID in each
 logger-owned JSONL file name.

 Two replays of a program that reports a failed log file open name a fresh
 file, so the path differs although the session did not change.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed logger file name shape over one recorded session; linear scan.
const LOG_FILE_PATTERN = /\d{4}-\d{2}-\d{2}\/\d{4}-\d{2}-\d{2}T\d{2}-\d{2}-\d{2}(?:\.\d+)?Z\.[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\.log\.jsonl/gu;

/**
 Declared mask for clocks.
 */
export const CLOCK_MASK: TextMask = {
  name: 'clock',
  description:
    'ISO 8601 date-times, including colon-stripped basic times and hyphen-separated times, and times of day with seconds, including after ANSI style sequences',
  apply: function applyClockMask(text,): string {
    return text.replaceAll(
      CLOCK_PATTERN,
      '<clock>',
    );
  },
};

/**
 Declared mask for generated logger file paths.
 */
export const LOG_FILE_MASK: TextMask = {
  name: 'log-file',
  description: 'generated logger file paths with their day, timestamp and UUID',
  apply: function applyLogFileMask(text,): string {
    return text.replaceAll(
      LOG_FILE_PATTERN,
      '<log-file>',
    );
  },
};

/**
 Declared mask for durations.
 */
export const DURATION_MASK: TextMask = {
  name: 'duration',
  description: 'numbers followed by a time unit (ns to hours)',
  apply: function applyDurationMask(text,): string {
    return text.replaceAll(
      DURATION_PATTERN,
      '<duration>',
    );
  },
};

/**
 Declared mask for versions.
 */
export const VERSION_MASK: TextMask = {
  name: 'version',
  description: 'three-part dotted versions with an optional v prefix and suffix',
  apply: function applyVersionMask(text,): string {
    return text.replaceAll(
      VERSION_PATTERN,
      '<version>',
    );
  },
};

/**
 Declared mask for process numbers.
 */
export const PROCESS_MASK: TextMask = {
  name: 'process',
  description: 'pid or process followed by a number',
  apply: function applyProcessMask(text,): string {
    return text.replaceAll(
      PROCESS_PATTERN,
      '<process>',
    );
  },
};

/**
 Filesystem identity text: a mechanism name from `monochromatic-fs-id`, an
 underscore and the value it read.

 Two replays in throwaway containers see different `f_fsid` and device numbers,
 while the mechanism name and the rest of the line stay the same. The
 mechanism stays visible so a recording still shows which answer came from
 where.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed identity syntax with a bounded value length; linear scan.
const FS_ID_PATTERN = /(?<![a-z0-9-])(?<mechanism>fs-uuid|volume-uuid|volume-serial|zfs-fsid|f-fsid|device-number)_[a-z0-9.-]{1,512}/gu;

/**
 Declared mask for filesystem identities.
 */
export const FS_ID_MASK: TextMask = {
  name: 'fs-id',
  description:
    'filesystem identity values, keeping the mechanism name before the underscore',
  apply: function applyFsIdMask(text,): string {
    return text.replaceAll(
      FS_ID_PATTERN,
      '$<mechanism>_<fs-id>',
    );
  },
};

/**
 Every declared mask, in the order the comparison applies them.

 @example
 ```ts
 COMPARISON_MASKS.map(mask => mask.name);
 // ['clock', 'log-file', 'duration', 'version', 'process', 'fs-id']
 ```
 */
export const COMPARISON_MASKS: readonly TextMask[] = [
  CLOCK_MASK,
  LOG_FILE_MASK,
  DURATION_MASK,
  VERSION_MASK,
  PROCESS_MASK,
  FS_ID_MASK,
];

/**
 Applies masks in order to one text.

 @param text - text to mask
 
 @param masks - masks to apply

 @returns the masked text

 @example
 ```ts
 applyMasks({ text: 'v1.2.3 in 4 ms', masks: COMPARISON_MASKS });
 // '<version> in <duration>'
 ```
 */
export function applyMasks({
  text,
  masks,
}: {
  readonly text: string;
  readonly masks: readonly TextMask[];
},): string {
  return masks.reduce(
    function applyOne(
      current,
      mask,
    ): string {
      return mask.apply(current,);
    },
    text,
  );
}
