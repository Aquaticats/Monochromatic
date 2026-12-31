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
 Clock-shaped text: ISO 8601 calendar dates and date-times, or a time of day
 with seconds.

 Two replays made at different moments differ here and nowhere else. A date
 followed by a slash or `T` stays for the log-file mask, whose generated path
 carries its own day folder and timestamp.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed clock syntax over one recorded session; no nested quantifiers, linear scan.
const CLOCK_PATTERN = /(?:\d{4}-\d{2}-\d{2}T\d{2}-\d{2}-\d{2}Z|\d{4}-\d{2}-\d{2}[T ](?:\d{2}:\d{2}:\d{2}|\d{6})(?:\.\d+)?(?:Z|[+-]\d{2}:?\d{2})?|\d{4}-\d{2}-\d{2}(?![T/\d-])|(?<!\d)\d{2}:\d{2}:\d{2}(?:\.\d+)?(?!\d))/gu;

/**
 Start of a masked word: a word boundary outside a terminal control sequence,
 or the place right after a color change.

 Without the first half, the `?2004h` that turns bracketed paste on reads as
 2004 hours when a colored prompt follows it. Without the second, the `m`
 that ends a color change glues itself to the number behind it, and a colored
 run time counts as a changed recording.
 */
const MASKED_WORD_START = String.raw`(?:(?<=\u001B\[[\d;:]{0,32}m)|\b(?<!\u001B\[[?\d;:]{0,32}))`;

/**
 Duration-shaped text: a number followed by a time unit.

 Measured run times vary between replays and are not a change in the CLI.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed number-and-unit syntax; bounded lookbehind, no nested quantifiers, linear scan.
const DURATION_PATTERN = new RegExp(
  String.raw`${MASKED_WORD_START}\d+(?:\.\d+)?\s?(?:ns|µs|us|ms|s|sec|secs|second|seconds|min|mins|minute|minutes|h|hr|hrs|hour|hours)\b`,
  'gu',
);

/**
 Version-shaped text: a dotted three-part version with an optional leading
 `v` and suffix.

 The installed toolchain and package versions can differ between replay
 hosts without the recorded session changing.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed three-part version syntax; no nested quantifiers, linear scan.
const VERSION_PATTERN = new RegExp(
  String.raw`${MASKED_WORD_START}v?\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?\b`,
  'gu',
);

/**
 Process-number-shaped text: `pid` or `process` followed by a number.

 Process numbers differ on every run.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed pid label and digits; the blanks before a sign belong to the sign, so no two runs of blanks stand side by side and the scan is linear.
const PROCESS_PATTERN = new RegExp(
  String.raw`${MASKED_WORD_START}(?:pid|PID|process)(?:\s*[:=#])?\s*\d+\b`,
  'gu',
);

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
    'ISO 8601 calendar dates and date-times, including colon-stripped basic times and hyphen-separated times, and times of day with seconds, including after ANSI style sequences',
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
 where. The blanks behind the value fill its column, so their number follows its
 length, and one of them stands for all.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed identity syntax with a bounded value length; linear scan.
const FS_ID_PATTERN = /(?<![a-z0-9-])(?<mechanism>fs-uuid|volume-uuid|volume-serial|zfs-fsid|f-fsid|device-number)_[a-z0-9.-]{1,512}(?:(?<gap>[ \t])[ \t]{0,512})?/gu;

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
      '$<mechanism>_<fs-id>$<gap>',
    );
  },
};

/**
 Spawn identifier text: a UUID after a `spawnId` field, a `SPAWN_ID` setting
 or the spawns folder.

 `spawn-claude` and `spawn-pi` generate a fresh random identifier for every
 launch and print it beside its state record path. The label stays visible and
 only the generated identifier is masked, so a changed message or a UUID
 outside those contexts is still reported.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed spawn identifier context and UUID shape; linear scan.
const SPAWN_ID_PATTERN = /(?<context>spawnId["']?\s*[:=]\s*["']?|SPAWN_ID=|spawns\/)(?<id>[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})/gu;

/**
 Declared mask for generated spawn identifiers.
 */
export const SPAWN_ID_MASK: TextMask = {
  name: 'spawn-id',
  description:
    'generated spawn identifiers after a spawnId field, a SPAWN_ID setting or the spawns folder',
  apply: function applySpawnIdMask(text,): string {
    return text.replaceAll(
      SPAWN_ID_PATTERN,
      '$<context><spawn-id>',
    );
  },
};

/**
 Name of the mask for positions inside the staged command file.
 */
const STAGED_COMMAND_POSITION_MASK_NAME = 'staged-command-position';

/**
 Description of the mask for positions inside the staged command file.
 */
const STAGED_COMMAND_POSITION_MASK_DESCRIPTION =
  'line and column positions inside the staged command file only';

/**
 Regular-expression syntax characters escaped in a literal file path.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- character class of regex syntax; linear scan.
const REGEX_SYNTAX_PATTERN = /[.*+?^${}()|[\]\\]/gu;

/**
 Escapes regular-expression syntax in a literal file path.

 @param text - literal path text

 @returns the path with syntax characters escaped
 */
function escapeRegexText(text: string,): string {
  return text.replaceAll(
    REGEX_SYNTAX_PATTERN,
    String.raw`\$&`,
  );
}

/**
 Returns text unchanged when no staged command path is named.

 @param text - text to leave unchanged

 @returns the same text
 */
function applyWithoutStagedCommand(text: string,): string {
  return text;
}

/**
 Declared mask for line and column positions inside a staged command file.

 Only positions in the given staged command files are masked; the file path,
 the source excerpt and its caret line stay unmasked, and a changed message,
 file name or number elsewhere still counts as a difference.

 @param stagedCommandFiles - absolute container paths of the staged command files

 @returns mask replacing line and column positions after those paths

 @example
 ```ts
 const mask = stagedCommandPositionMask({
   stagedCommandFiles: ['/recording/input/bin/deps-update'],
 });
 mask.apply('file:///recording/input/bin/deps-update:12288:8');
 // 'file:///recording/input/bin/deps-update:<line>:<column>'
 ```
 */
export function stagedCommandPositionMask({
  stagedCommandFiles,
}: {
  readonly stagedCommandFiles: readonly string[];
},): TextMask {
  /**
   Non-empty staged command paths whose positions are masked.
   */
  const files = stagedCommandFiles.filter(function nonEmpty(file,): boolean {
    return file.length > 0;
  },);
  /**
   Alternation of escaped staged command paths, longest first.
   */
  const filePattern = files
    .toSorted(function longestFirst(
      left,
      right,
    ): number {
      return right.length - left.length;
    },)
    .map(function escapePath(file,): string {
      return escapeRegexText(file,);
    },)
    .join('|',);
  if (filePattern.length === 0) {
    return {
      name: STAGED_COMMAND_POSITION_MASK_NAME,
      description: STAGED_COMMAND_POSITION_MASK_DESCRIPTION,
      apply: applyWithoutStagedCommand,
    };
  }
  /**
   Pattern matching a staged command path followed by a line and a column.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- exact staged command paths and one line/column pair; linear scan.
  const withColumnPattern = new RegExp(
    `(?<![A-Za-z0-9._/-])(?<file>(?:file://)?(?:${filePattern})):\\d+:\\d+`,
    'gu',
  );
  /**
   Pattern matching a staged command path followed by a line only.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- exact staged command paths and one line number; linear scan.
  const withLinePattern = new RegExp(
    `(?<![A-Za-z0-9._/-])(?<file>(?:file://)?(?:${filePattern})):\\d+`,
    'gu',
  );
  return {
    name: STAGED_COMMAND_POSITION_MASK_NAME,
    description: STAGED_COMMAND_POSITION_MASK_DESCRIPTION,
    apply: function applyStagedCommandPositionMask(text,): string {
      return text
        .replaceAll(
        withColumnPattern,
        '$<file>:<line>:<column>',
        )
        .replaceAll(
        withLinePattern,
        '$<file>:<line>',
        );
    },
  };
}

/**
 Every declared mask, in the order the comparison applies them.

 @example
 ```ts
 COMPARISON_MASKS.map(mask => mask.name);
 // ['clock', 'log-file', 'duration', 'version', 'process', 'fs-id', 'spawn-id']
 ```
 */
export const COMPARISON_MASKS: readonly TextMask[] = [
  CLOCK_MASK,
  LOG_FILE_MASK,
  DURATION_MASK,
  VERSION_MASK,
  PROCESS_MASK,
  FS_ID_MASK,
  SPAWN_ID_MASK,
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
