/**
 Comparing two asciicast-v3 recordings with declared masks.

 The comparison reads the whole session's output text and the header fields,
 masks clock, logger file path, duration, version, process-number and
 filesystem identity, the host CPU level's CachyOS base image choice and a
 local image's content-derived tag, plus line and column positions in a staged
 command file when the caller names its paths, and replaces the wall-clock
 header timestamp. A deliberate change outside those masks is reported with
 the first differing line.
 */

import {
  parseCast,
  type CastHeader,
} from './cast.ts';
import {
  compareSessionLinesWithDeclaredLines,
} from './compare-declared-session-lines.ts';
import type {
  CastDifference,
  DefectLineAbsence,
} from './comparison-difference.ts';
import {
  applyMasks,
  COMPARISON_MASKS,
  stagedCommandPositionMask,
  type TextMask,
} from './masks.ts';
import {
  comparableSession,
  formatDifference,
} from './comparison-session.ts';
import {
  hasDeclaredSessionLines,
  type ScenarioDefectLine,
} from './scenario-defect-lines.ts';
import {
  isUnknownRecord,
  type UnknownRecord,
} from './unknown-record.ts';

/**
 Result of comparing two casts.
 */
export type CastComparison = {
  readonly equal: boolean;
  readonly masks: readonly string[];
  readonly differences: readonly CastDifference[];
  readonly absentDefectLines: readonly DefectLineAbsence[];
  readonly report: string;
};

/**
 Sentinel returned by the difference finder when both texts match.

 Its description names what the value stands for so a stray log line still
 reads clearly.
 */
const NO_DIFFERENCE: unique symbol = Symbol(
  'both texts have the same line',
);

/**
 Sorts object keys recursively so header JSON compares deterministically.

 @param value - JSON-like value to canonicalize

 @returns the same value with object keys sorted at every level
 */
function canonicalValue(value: unknown,): unknown {
  if ((value === null) || ((typeof value) !== 'object')) {
    return value;
  }
  if (Array.isArray(value,))
    return value.map(function canonicalItem(item,): unknown {
      return canonicalValue(item,);
    },);
  if (!isUnknownRecord(value,))
    return value;
  /**
   Object entries sorted by key.
   */
  const entries = Object.entries(value,)
    .toSorted(function byKey(
      left,
      right,
    ): number {
      return left[0]
        .localeCompare(right[0],);
    },);
  return Object.fromEntries(
    entries.map(function toCanonical([key, item,],): [
      string,
      unknown
    ] {
      return [
        key,
        canonicalValue(item,),
      ];
    },),
  );
}

/**
 Applies masks to every string inside a JSON-like value.

 @param value - JSON-like value to walk
 
 @param masks - masks to apply to string leaves

 @returns a value of the same shape with masked strings
 */
function maskStrings({
  value,
  masks,
}: {
  readonly value: unknown;
  readonly masks: readonly TextMask[];
},): unknown {
  if ((typeof value) === 'string') {
    return applyMasks({
      text: value,
      masks,
    },);
  }
  if (Array.isArray(value,)) {
    return value.map(function maskItem(item,): unknown {
      return maskStrings({
        value: item,
        masks,
      },);
    },);
  }
  if (isUnknownRecord(value,)) {
    /**
     Object entries with masked values.
     */
    const entries = Object.entries(value,)
      .map(function maskPair([key, item,],): [
        string,
        unknown
      ] {
        return [
          key,
          maskStrings({
            value: item,
            masks,
          },),
        ];
      },);
    return Object.fromEntries(entries,);
  }
  return value;
}

/**
 Marker prefix of a digest-qualified recording image reference.
 */
const IMAGE_DIGEST_MARKER = '@sha256:';

/**
 Hexadecimal characters in the SHA-256 image digest.
 */
const IMAGE_DIGEST_HEX_LENGTH = 64;

/**
 Replaces the image digest in a recording environment value while keeping
 the image name.

 A weekly replay on a fresh machine rebuilds the recording image, so its
 digest differs even when the recorded session is unchanged.

 @param image - `RECORDING_IMAGE` header value

 @returns the value with its digest replaced by a fixed marker
 */
function comparableRecordingImage(image: string,): string {
  /**
   Position of the digest marker at the end of the image reference.
   */
  const markerAt = image.lastIndexOf(IMAGE_DIGEST_MARKER,);
  if (markerAt === (-1))
    return image;
  /**
   Digest text following the marker.
   */
  const digest = image.slice(markerAt + IMAGE_DIGEST_MARKER.length,);
  if (digest.length !== IMAGE_DIGEST_HEX_LENGTH)
    return image;
  for (const character of digest) {
    /**
     Whether this character belongs to a lowercase SHA-256 hex digest.
     */
    const isHex = ((character >= '0') && (character <= '9'))
      || ((character >= 'a') && (character <= 'f'));
    if (!isHex)
      return image;
  }
  return `${image.slice(
    0,
    markerAt,
  )}${IMAGE_DIGEST_MARKER}<image-digest>`;
}

/**
 Builds the comparable header object with its timestamp and image digest
 replaced and masks applied to every string.

 @param header - parsed cast header
 
 @param masks - masks to apply

 @returns a canonical object safe to compare
 */
function comparableHeader({
  header,
  masks,
}: {
  readonly header: CastHeader;
  readonly masks: readonly TextMask[];
},): unknown {
  /**
   Environment object with a rebuilt image's digest normalized.
   */
  const env = header.env === undefined
    ? undefined
    : {
      ...header.env,
      ...header.env
        .RECORDING_IMAGE
        === undefined
        ? {}
        : {
          RECORDING_IMAGE: comparableRecordingImage(
            header.env
              .RECORDING_IMAGE,
          ),
        },
    };
  /**
   Header fields with the clock timestamp replaced by a fixed marker.
   */
  const raw: UnknownRecord = {
    ...header,
    timestamp: '<timestamp>',
    ...env === undefined ? {} : { env, },
  };
  /**
   Canonical header with keys sorted at every level.
   */
  const canonical = canonicalValue(raw,);
  return maskStrings({
    value: canonical,
    masks,
  },);
}

/**
 Finds the first differing line between two texts.

 @param leftText - first text
 
 @param rightText - second text
 
 @param region - region name reported with the difference

 @returns the first difference, or {@link NO_DIFFERENCE} when both texts match
 */
function firstDifference({
  leftText,
  rightText,
  region,
}: {
  readonly leftText: string;
  readonly rightText: string;
  readonly region: 'header' | 'session';
},): CastDifference | typeof NO_DIFFERENCE {
  /**
   Lines of the first text.
   */
  const leftLines = leftText.split('\n',);
  /**
   Lines of the second text.
   */
  const rightLines = rightText.split('\n',);
  /**
   Number of lines to compare, the longer text's line count.
   */
  const lineCount = Math.max(
    leftLines.length,
    rightLines.length,
  );
  for (let index = 0; index < lineCount; index += 1) {
    /**
     Line of the first text at this position.
     */
    const leftLine = leftLines[index] ?? '';
    /**
     Line of the second text at this position.
     */
    const rightLine = rightLines[index] ?? '';
    if (leftLine !== rightLine) {
      return {
        region,
        line: index + 1,
        left: leftLine,
        right: rightLine,
      };
    }
  }
  return NO_DIFFERENCE;
}

/**
 Compares two casts with the declared masks.

 @param left - first cast text
 
 @param right - second cast text
 
 @param masks - masks to apply; defaults to every declared mask

 @param stagedCommandFiles - absolute container paths of staged command files
   whose line and column positions are masked
 
 @param leftName - name of the left cast in the report
 
 @param rightName - name of the right cast in the report

 @param unorderedLines - session lines a scenario allows in any order

 @param knownDefectLines - lines a scenario declares belong to a known defect

 @returns comparison result with equality, differences and report text

 @example
 ```ts
 const result = compareCasts({ left: castA, right: castB });
 if (!result.equal) console.error(result.report);
 ```
 */
export function compareCasts({
  left,
  right,
  masks = COMPARISON_MASKS,
  stagedCommandFiles,
  leftName = 'left',
  rightName = 'right',
  unorderedLines,
  knownDefectLines,
}: {
  readonly left: string;
  readonly right: string;
  readonly masks?: readonly TextMask[];
  readonly stagedCommandFiles?: readonly string[];
  readonly leftName?: string;
  readonly rightName?: string;
  readonly unorderedLines?: readonly string[];
  readonly knownDefectLines?: readonly ScenarioDefectLine[];
},): CastComparison {
  /**
   Masks applied to both casts, including staged command positions when given.
   */
  const activeMasks = stagedCommandFiles === undefined
    ? masks
    : [
      ...masks,
      stagedCommandPositionMask({ stagedCommandFiles, }),
    ];
  /**
   Parsed left recording.
   */
  const leftCast = parseCast(left,);
  /**
   Parsed right recording.
   */
  const rightCast = parseCast(right,);
  /**
   Differences found, header first then session.
   */
  const differences: CastDifference[] = [];
  /**
   Comparable header text of the left cast.
   */
  const headerLeft = JSON.stringify(
    comparableHeader({
      header: leftCast.header,
      masks: activeMasks,
    },),
    null,
    2,
  ) ?? '';
  /**
   Comparable header text of the right cast.
   */
  const headerRight = JSON.stringify(
    comparableHeader({
      header: rightCast.header,
      masks: activeMasks,
    },),
    null,
    2,
  ) ?? '';
  /**
   First differing header line, when the headers differ.
   */
  const headerDifference = firstDifference({
    leftText: headerLeft,
    rightText: headerRight,
    region: 'header',
  },);
  if (headerDifference !== NO_DIFFERENCE)
    differences.push(headerDifference,);
  /**
   Comparable session text of the left cast.
   */
  const sessionLeft = comparableSession({
    cast: leftCast,
    masks: activeMasks,
  },);
  /**
   Comparable session text of the right cast.
   */
  const sessionRight = comparableSession({
    cast: rightCast,
    masks: activeMasks,
  },);
  /**
   Session comparison result, using declared lines when the scenario declared any.
   */
  const sessionComparison = hasDeclaredSessionLines({
    ...unorderedLines === undefined ? {} : { unorderedLines, },
    ...knownDefectLines === undefined ? {} : { knownDefectLines, },
  },)
    ? compareSessionLinesWithDeclaredLines({
      leftText: sessionLeft,
      rightText: sessionRight,
      ...unorderedLines === undefined ? {} : { unorderedLines, },
      ...knownDefectLines === undefined ? {} : { knownDefectLines, },
    },)
    : {
      differences: (function orderedSessionDifferences(): readonly CastDifference[] {
        /**
         First differing session line, when the sessions differ.
         */
        const sessionDifference = firstDifference({
          leftText: sessionLeft,
          rightText: sessionRight,
          region: 'session',
        },);
        return sessionDifference === NO_DIFFERENCE ? [] : [sessionDifference,];
      })(),
      absentDefectLines: [],
    };
  differences.push(...sessionComparison.differences,);
  /**
   Known-defect lines absent in the right side, when the session rule allowed them.
   */
  const { absentDefectLines, } = sessionComparison;
  /**
   Names of the masks applied in this comparison.
   */
  const maskNames = activeMasks.map(function nameOf(mask,): string {
    return mask.name;
  },);
  if (differences.length === 0) {
    return {
      equal: true,
      masks: maskNames,
      differences,
      absentDefectLines,
      report: `${leftName} and ${rightName} match with masks: ${maskNames.join(', ',) || '(none)'}`,
    };
  }
  /**
   Formatted difference blocks for the report.
   */
  const blocks = differences.map(function formatOne(difference,): string {
    return formatDifference(difference,);
  },);
  return {
    equal: false,
    masks: maskNames,
    differences,
    absentDefectLines,
    report: [
      `${leftName} and ${rightName} differ`,
      ...blocks,
    ].join('\n',),
  };
}
