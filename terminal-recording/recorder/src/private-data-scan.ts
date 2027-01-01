/**
 Scanning a cast for private data before it is committed.

 The scan looks for host-private values the caller names, home-folder paths
 other than the invented recording home, and credential-shaped secrets. It
 reports the kind and line without echoing the matched value, so a finding in
 a log never repeats the secret it caught.
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';

import { createColorChangeRemover, } from './color-change-remover.ts';
import { PrivateDataError, } from './errors.ts';
import { INVENTED_IDENTITY, } from './environment-arguments.ts';

/**
 What a private-data finding names.

 `forbidden-value` is one of the caller's named host values, `home-path` is an
 absolute home-folder path outside the invented environment, and `secret` is
 a credential-shaped string.
 */
export type PrivateDataFindingKind =
  | 'forbidden-value'
    | 'home-path'
    | 'secret';

/**
 One named host-private value the scan refuses to find in a cast.
 */
export type ForbiddenValue = {
  readonly label: string;
  readonly value: string;
};

/**
 One private-data finding in a cast.
 */
export type PrivateDataFinding = {
  readonly kind: PrivateDataFindingKind;
  readonly line: number;
  readonly detail: string;
};

/**
 Options controlling the private-data scan.

 `forbiddenValues` are literal host values, `allowedHomePaths` are the
 invented home folders a recording may show (for example `/home/recorder`).
 */
export type PrivateDataScanOptions = {
  readonly forbiddenValues?: readonly ForbiddenValue[];
  readonly allowedHomePaths?: readonly string[];
};

/**
 Default allowed home folder: the recorded environment's invented home.
 */
const DEFAULT_ALLOWED_HOME_PATHS: readonly string[] = [
  INVENTED_IDENTITY.home,
];

/**
 Home-folder path pattern outside the invented environment.

 A dot joins name segments and never ends the matched path, so sentence
 punctuation after the invented home does not make it another home path.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed home-folder path shape over one cast line; linear scan.
const HOME_PATH_PATTERN = /(?:\/home\/|\/Users\/)[A-Za-z0-9_-]+(?:\.[A-Za-z0-9_-]+)*/gu;

/**
 Secret-shaped patterns, each paired with a readable description.
 */
const SECRET_PATTERNS: readonly {
  readonly description: string;
  readonly pattern: RegExp;
}[] = [
  {
    description: 'private key block',
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed PEM header over one cast line; linear, no nested quantifiers.
    pattern: /-----BEGIN [A-Z ]*PRIVATE KEY-----/gu,
  },
  {
    description: 'GitHub token',
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed token prefix and class run over one cast line; linear scan.
    pattern: /\bgh[pousr]_[A-Za-z0-9]{20,}\b/gu,
  },
  {
    description: 'API secret key',
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed sk- prefix and class run over one cast line; linear scan.
    pattern: /\bsk-[A-Za-z0-9_-]{20,}\b/gu,
  },
  {
    description: 'AWS access key',
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed AKIA prefix and sixteen-character run; linear scan.
    pattern: /\bAKIA[0-9A-Z]{16}\b/gu,
  },
  {
    description: 'Slack token',
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed xox token shape over one cast line; linear scan.
    pattern: /\bxox[baprs]-[A-Za-z0-9-]{10,}\b/gu,
  },
];

/**
 Collects findings from one line of cast text.

 @param line - one line of cast text
 
 @param lineNumber - one-based line number
 
 @param forbiddenValues - named host values to refuse
 
 @param allowedHomePaths - invented home folders the recording may show

 @returns findings found on the line
 */
function findingsOnLine({
  line,
  lineNumber,
  forbiddenValues,
  allowedHomePaths,
}: {
  readonly line: string;
  readonly lineNumber: number;
  readonly forbiddenValues: readonly ForbiddenValue[];
  readonly allowedHomePaths: readonly string[];
},): PrivateDataFinding[] {
  /**
   Findings collected for this line.
   */
  const findings: PrivateDataFinding[] = [];
  for (const forbidden of forbiddenValues) {
    if (line.includes(forbidden.value,)) {
      findings.push({
        kind: 'forbidden-value',
        line: lineNumber,
        detail: `contains the ${forbidden.label} (value hidden)`,
      },);
    }
  }
  for (const match of line.matchAll(HOME_PATH_PATTERN,)) {
    /**
     Matched home-folder path.
     */
    const [found = '',] = match;
    /**
     Whether this path is the invented recording home.
     */
    const allowed = allowedHomePaths.some(function isAllowed(allowedPath,): boolean {
      return (found === allowedPath) || found.startsWith(`${allowedPath}/`,);
    },);
    if (!allowed) {
      findings.push({
        kind: 'home-path',
        line: lineNumber,
        detail: 'contains a home folder path other than the invented recording home',
      },);
    }
  }
  for (const secret of SECRET_PATTERNS) {
    secret.pattern
      .lastIndex = 0;
    if (secret.pattern
      .test(line,)) {
      findings.push({
        kind: 'secret',
        line: lineNumber,
        detail: `contains a credential-shaped ${secret.description} (value hidden)`,
      },);
    }
  }
  return findings;
}

/**
 Reads the output of one line of a cast.

 @param line - one line of cast text

 @returns printed text, empty for a header and for an event that prints nothing
 */
function outputOfLine(line: string,): string {
  if (!line.startsWith('[',))
    return '';
  /**
   Event on this line.
   */
  const event: unknown = JSON.parse(line,);
  if (!Array.isArray(event,))
    return '';
  /**
   Kind and text of the event.
   */
  const [, code, data,] = event as readonly unknown[];
  return (code === 'o') && ((typeof data) === 'string') ? data : '';
}

/**
 Joins the output of a cast into the rows a viewer reads, without color
 changes, because a color or the end of an output event may stand in the middle
 of a value.

 @param lines - lines of the cast text

 @returns each row with the one-based line of the event that ended it
 */
function* printedRows(lines: readonly string[],): Generator<{
  readonly text: string;
  readonly lineNumber: number;
}> {
  /**
   Removes color changes, also those that two events share.
   */
  const removeColorChanges = createColorChangeRemover();
  /**
   Pieces of the row that no line break has ended yet.
   */
  const pieces: string[] = [];
  for (const [index, line,] of lines.entries()) {
    /**
     Rows this event ends, and the start of the next one.
     */
    const parts = removeColorChanges(outputOfLine(line,),)
      .split('\n',);
    for (const [partIndex, part,] of parts.entries()) {
      if (partIndex > 0) {
        yield {
          text: pieces.splice(0,)
            .join('',),
          lineNumber: index + 1,
        };
      }
      pieces.push(part,);
    }
  }
  yield {
    text: pieces.join('',),
    lineNumber: lines.length,
  };
}

/**
 Scans cast text for private data, in its raw lines and in the rows a viewer
 reads.

 @param text - whole `.cast` file contents
 
 @param options - forbidden host values and allowed invented homes

 @returns findings in line order, empty when the cast is clean

 @example
 ```ts
 const findings = scanCastText({
   text: castText,
   options: { forbiddenValues: [{ label: 'host name', value: hostName }] },
 });
 ```
 */
export function scanCastText({
  text,
  options = {},
}: {
  readonly text: string;
  readonly options?: PrivateDataScanOptions;
},): readonly PrivateDataFinding[] {
  /**
   Host values the scan refuses to find.
   */
  const forbiddenValues = (options.forbiddenValues ?? [])
    .filter(function hasValue(entry,): boolean {
      return entry.value
        .length
        > 0;
    },);
  /**
   Home folders the invented recording may show.
   */
  const allowedHomePaths = options.allowedHomePaths ?? DEFAULT_ALLOWED_HOME_PATHS;
  /**
   Lines of the cast text.
   */
  const lines = text.split('\n',);
  /**
   All findings collected across the lines.
   */
  const findings: PrivateDataFinding[] = [];
  for (let index = 0; index < lines.length; index += 1) {
    /**
     One line of the cast text.
     */
    const line = lines[index];
    if (line === undefined)
      continue;
    findings.push(...findingsOnLine({
      line,
      lineNumber: index + 1,
      forbiddenValues,
      allowedHomePaths,
    },),);
  }
  /**
   What the raw lines already showed.
   */
  const known = new Set(findings.map(function nameOf({
    kind,
    detail,
  },): string {
    return `${kind} ${detail}`;
  },),);
  for (const row of printedRows(lines,)) {
    findings.push(...findingsOnLine({
      line: row.text,
      lineNumber: row.lineNumber,
      forbiddenValues,
      allowedHomePaths,
    },)
      .filter(function isNew({
        kind,
        detail,
      },): boolean {
        return !known.has(`${kind} ${detail}`,);
      },),);
  }
  return findings;
}

/**
 Formats findings into an error message without repeating matched values.

 @param findings - findings from one cast
 
 @param sourceName - name of the cast shown in the message

 @returns one line per finding

 @example
 ```ts
 const text = describePrivateDataFindings({ findings, sourceName: 'demo.cast' });
 ```
 */
export function describePrivateDataFindings({
  findings,
  sourceName,
}: {
  readonly findings: readonly PrivateDataFinding[];
  readonly sourceName: string;
},): string {
  /**
   Formatted line for each finding.
   */
  const lines = findings.map(function describeOne(finding,): string {
    return `${sourceName}: line ${String(finding.line,)}: ${finding.kind}: ${finding.detail}`;
  },);
  return `private data found in ${sourceName}:\n${lines.join('\n',)}`;
}

/**
 Throws when the scan finds anything.

 @param text - cast text to scan
 
 @param options - forbidden host values and allowed invented homes
 
 @param sourceName - name of the cast shown in the error

 @throws PrivateDataError when a finding is present

 @example
 ```ts
 assertNoPrivateData({ text: castText, sourceName: 'demo.cast' });
 ```
 */
export function assertNoPrivateData({
  text,
  options,
  sourceName,
}: {
  readonly text: string;
  readonly options?: PrivateDataScanOptions;
  readonly sourceName: string;
},): void {
  /**
   Findings found in the cast text.
   */
  const findings = scanCastText({
    text,
    ...options === undefined ? {} : { options, },
  },);
  if (findings.length > 0) {
    throw new PrivateDataError(
      describePrivateDataFindings({
        findings,
        sourceName,
      },),
    );
  }
}

/**
 Reads a cast file and reports its private-data findings.

 @param path - `.cast` file path
 
 @param options - forbidden host values and allowed invented homes

 @returns findings, empty when clean

 @example
 ```ts
 const findings = await scanCastFile({ path: 'demo.cast' });
 ```
 */
export async function scanCastFile({
  path,
  options = {},
}: {
  readonly path: string;
  readonly options?: PrivateDataScanOptions;
},): Promise<readonly PrivateDataFinding[]> {
  /**
   Cast file contents.
   */
  const text = await readFile(
    path,
    'utf8',
  );
  return scanCastText({
    text,
    options,
  },);
}

/**
 Scans cast text and writes it to a destination only when clean.

 @param text - cast text to scan and write
 
 @param destinationPath - path written only when the scan is clean
 
 @param options - forbidden host values and allowed invented homes
 
 @param sourceName - name of the cast shown in the error

 @returns the number of bytes written

 @throws PrivateDataError when the scan finds private data; the destination is
   left untouched

 @example
 ```ts
 await writeScannedCast({ text: castText, destinationPath, sourceName: 'demo.cast' });
 ```
 */
export async function writeScannedCast({
  text,
  destinationPath,
  options,
  sourceName,
}: {
  readonly text: string;
  readonly destinationPath: string;
  readonly options?: PrivateDataScanOptions;
  readonly sourceName: string;
},): Promise<number> {
  assertNoPrivateData({
    text,
    ...options === undefined ? {} : { options, },
    sourceName,
  },);
  await writeFile(
    destinationPath,
    text,
    'utf8',
  );
  return Buffer.byteLength(
    text,
    'utf8',
  );
}
