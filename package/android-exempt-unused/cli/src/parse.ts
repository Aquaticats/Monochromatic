/**
 Pure parsers for adb command output. No side effects, no spawning: every
 function takes captured stdout and returns structured data, so the brittle
 "what does this Android version print" logic is isolated and unit-testable.
 
 @module
 */

import {
  AUTO_REVOKE_OP,
  MODE_IGNORE,
} from './constants.ts';
import { AdbCommandError, } from './errors.ts';

//region Package-name validation

/**
 Characters permitted in an Android application id: ASCII letters, digits,
 underscore, and the dot segment separator. Used to validate names before
 they are forwarded as tokens to the on-device shell.
 */
const ALLOWED_PACKAGE_CHARS: ReadonlySet<string> = new Set(
  'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_.',
);

/**
 Report whether `name` is a non-empty string of ASCII letters, digits,
 underscores, and dots; this is a character allow-list, not the Android
 application-id grammar.
 
 Validation matters because each name is later interpolated into an
 `adb shell cmd appops ...` command string the device shell parses; rejecting
 anything outside {@link ALLOWED_PACKAGE_CHARS} keeps shell metacharacters out.
 Scans by index (not spread or `for...of`) to avoid splitting on grapheme
 boundaries; ASCII validation needs raw UTF-16 units anyway.
 
 @param name - Candidate application id to validate.
 
 @returns `true` when `name` is non-empty and every character is allowed.
 
 @example
 ```ts
 isValidPackageName({ name: 'com.example.app', },); // true
 isValidPackageName({ name: 'rm -rf', },); // false
 ```
 */
export function isValidPackageName({ name, }: { readonly name: string; },): boolean {
  if (name.length === 0) {
    return false;
  }
  for (let index = 0; index < name.length; index += 1) {
    if (!ALLOWED_PACKAGE_CHARS.has(name.charAt(index,),)) {
      return false;
    }
  }
  return true;
}

//endregion

//region Device line parsing

/**
 One entry from `adb devices`: a serial plus its connection state. State is a
 free-form string because adb's vocabulary (`device`, `offline`,
 `unauthorized`, ...) varies by version.
 */
export type Device = {
  readonly serial: string;
  readonly state: string;
};

/**
 Parse `adb devices` output into structured {@link Device} entries.
 
 Skips the `List of devices attached` header and `* daemon ...` chatter, and
 tolerates either tab or space separation between serial and state.
 
 @param stdout - Captured stdout from `adb devices`.
 
 @returns One Device per recognized line, in listed order.
 
 @example
 ```ts
 parseDevices({ stdout: 'List of devices attached\nABC123\tdevice\n', },);
 // [{ serial: 'ABC123', state: 'device' }]
 ```
 */
export function parseDevices({ stdout, }: { readonly stdout: string; },): readonly Device[] {
  return stdout.split('\n',)
    .flatMap(function lineToDevices(rawLine,): readonly Device[] {
    /**
     Trimmed line, with the device serial and state when present.
     */
      const line = rawLine.trim();
      if (
        (line.length === 0)
          || line.startsWith('List of devices attached',)
          || line.startsWith('*',)
      ) {
        return [];
      }
    /**
     Whitespace-split fields: `[serial, state, ...]` (tab or space separated).
     */
      const fields = line
        .split('\t',)
        .flatMap(function bySpace(part,): readonly string[] {
          return part.split(' ',);
        },)
        .filter(function isNonEmpty(field,): boolean {
          return field.length > 0;
        },);
    /**
     First field is the serial, second is the state.
     */
      const [serial, state,] = fields;
      if ((serial === undefined) || (state === undefined)) {
        return [];
      }
      return [{
        serial,
        state,
      },];
    },);
}

//endregion

//region Package list parsing

/**
 Parse `pm list packages -3` output into application ids.
 
 Keeps only `package:`-prefixed lines, strips the prefix, and validates each
 id with {@link isValidPackageName}. An invalid id signals output this
 parser does not understand, so it throws rather than silently dropping
 entries.
 
 @param stdout - Captured stdout from `adb shell pm list packages -3`.
 
 @returns Validated application ids, in listed order.
 
 @throws {@link AdbCommandError} when a stripped name fails validation.
 
 @example
 ```ts
 parsePackageList({ stdout: 'package:com.example.app\n', },); // ['com.example.app']
 ```
 */
export function parsePackageList({ stdout, }: { readonly stdout: string; },): readonly string[] {
  /**
   Line prefix `pm list packages` puts before each application id.
   */
  const prefix = 'package:';
  /**
   Stripped application ids, before validation.
   */
  const names = stdout
    .split('\n',)
    .map(function trimLine(line,): string {
      return line.trim();
    },)
    .filter(function isPackageLine(line,): boolean {
      return line.startsWith(prefix,);
    },)
    .map(function stripPrefix(line,): string {
      return line.slice(prefix.length,);
    },);
  /**
   First name failing validation, or `undefined` when all pass.
   */
  const invalid = names.find(function isInvalid(name,): boolean {
    return !isValidPackageName({ name, },);
  },);
  if (invalid !== undefined) {
    throw new AdbCommandError(`pm list packages emitted an unparseable package name: ${JSON.stringify(invalid,)}`,);
  }
  return names;
}

//endregion

//region Exemption query parsing

/**
 Exact output line Android's AppOpsService shell `query-op` prints when no
 package matches.
 */
const NO_OPERATIONS = 'No operations.';

/**
 Prefix Android's AppOpsService shell `get` prints before a uid-mode entry.
 */
const UID_MODE_PREFIX = 'Uid mode: ';

/**
 Prefix Android's AppOpsService shell `get` prints before an operation's
 default mode when no entry exists.
 */
const DEFAULT_MODE_PREFIX = 'Default mode: ';

/**
 Prefix Android's AppOpsService shell `get` prints before the operation name.
 */
const OPERATION_PREFIX = `${AUTO_REVOKE_OP}: `;

/**
 Mode names Android's AppOpsManager.MODE_NAMES prints after an operation name.
 */
const APP_OPS_MODE_NAMES: ReadonlySet<string> = new Set([
  'allow',
  'ignore',
  'deny',
  'default',
  'foreground',
],);

/**
 One parsed line of `cmd appops get` output.
 */
type GetEntry =
  | Readonly<{ kind: 'no-operations'; }>
    | Readonly<{
      kind: 'mode';
      mode: string;
      scope: 'default' | 'uid' | 'package';
    }>;

/**
 Parse one `cmd appops get` output line into the source form it names.
 
 @param line - Trimmed non-empty output line.
 
 @param stdout - Whole captured stdout, quoted in refusal messages.
 
 @returns The parsed source form.
 
 @throws {@link AdbCommandError} when the line fits none of Android's forms.
 
 @example
 ```ts
 parseGetEntry({ line: 'Uid mode: AUTO_REVOKE_PERMISSIONS_IF_UNUSED: ignore', stdout: '' });
 ```
 */
function parseGetEntry({
  line,
  stdout,
}: Readonly<{
  line: string;
  stdout: string;
}>,): GetEntry {
  if (line === NO_OPERATIONS)
    return { kind: 'no-operations', };
  if (line.startsWith(DEFAULT_MODE_PREFIX,)) {
    /**
     Text after the default-mode prefix.
     */
    const modeText = line.slice(DEFAULT_MODE_PREFIX.length,);
    /**
     Mode name after the default-mode prefix, trimmed.
     */
    const mode = modeText.trim();
    if (!APP_OPS_MODE_NAMES.has(mode)) {
      throw new AdbCommandError(
        `cmd appops get printed an unrecognised default mode ${JSON.stringify(mode)} in ${JSON.stringify(stdout)}`,
      );
    }
    return {
      kind: 'mode',
      mode,
      scope: 'default',
    };
  }
  /**
   Whether the line carries the uid-mode prefix.
   */
  const isUidMode = line.startsWith(UID_MODE_PREFIX,);
  /**
   Line with the optional uid-mode prefix removed.
   */
  const entry = isUidMode
    ? line.slice(UID_MODE_PREFIX.length,)
    : line;
  if (!entry.startsWith(OPERATION_PREFIX,)) {
    throw new AdbCommandError(
      `cmd appops get printed an unrecognised line ${JSON.stringify(line)} in ${JSON.stringify(stdout)}; `
        + `expected ${JSON.stringify(NO_OPERATIONS)}, ${JSON.stringify(DEFAULT_MODE_PREFIX.trim())}, or an ${AUTO_REVOKE_OP} entry`,
    );
  }
  /**
   Text after the operation prefix, starting with the mode name.
   */
  const afterOperation = entry.slice(OPERATION_PREFIX.length,);
  /**
   Offset of a semicolon introducing Android's optional time fields, or -1.
   */
  const semicolonIndex = afterOperation.indexOf(';',);
  /**
   Offset of a space introducing Android's optional running marker, or -1.
   */
  const spaceIndex = afterOperation.indexOf(' ',);
  /**
   Present suffix offsets, in ascending order.
   */
  const presentOffsets = [
    semicolonIndex,
    spaceIndex,
  ]
    .filter(function isPresent(index,): boolean {
      return index !== (-1);
    },);
  /**
   Offset where the mode name ends: before the first suffix or at the line end.
   */
  const modeEnd = presentOffsets.length === 0
    ? afterOperation.length
    : Math.min(...presentOffsets,);
  /**
   Mode name text before the first suffix.
   */
  const modeText = afterOperation.slice(
    0,
    modeEnd,
  );
  /**
   Mode name Android printed for this entry.
   */
  const mode = modeText.trim();
  if (!APP_OPS_MODE_NAMES.has(mode)) {
    throw new AdbCommandError(
      `cmd appops get printed an unrecognised ${AUTO_REVOKE_OP} mode ${JSON.stringify(mode)} in ${JSON.stringify(stdout)}`,
    );
  }
  return {
    kind: 'mode',
    mode,
    scope: isUidMode
      ? 'uid'
      : 'package',
  };
}

/**
 Reports whether a parsed get entry carries a mode value.
 
 @param entry - Parsed get line.
 
 @returns Whether the entry is a mode entry.
 
 @example
 ```ts
 isModeEntry({ kind: 'no-operations' }); // false
 ```
 */
function isModeEntry(entry: GetEntry,): entry is Extract<GetEntry, { readonly kind: 'mode'; }> {
  return entry.kind === 'mode';
}

/**
 Parse `cmd appops query-op AUTO_REVOKE_PERMISSIONS_IF_UNUSED ignore` output
 into the application ids currently exempted.
 
 The accepted forms come from AOSP `AppOpsService.java` `Shell.onShellCommand`
 case `query-op` at commit `1cdfff555f4a21f71ccc978290e2e212e2f8b168`:
 it prints `No operations.` when no package has an entry for the op, and
 otherwise prints each matching package id on its own line.
 Any other output is refused so the caller falls back instead of treating
 unreadable output as an empty exempt set.
 
 @param stdout - Captured stdout from the `query-op` invocation.
 
 @returns Application ids named on bare package-name lines, or an empty list
  for the exact `No operations.` output.
 
 @throws {@link AdbCommandError} when the output fits neither form.
 
 @example
 ```ts
 parseExemptedQuery({ stdout: 'com.a\ncom.b\n', },);
 // ['com.a', 'com.b']
 parseExemptedQuery({ stdout: 'No operations.\n', },);
 // []
 ```
 */
export function parseExemptedQuery({ stdout, }: { readonly stdout: string; },): readonly string[] {
  /**
   Non-empty trimmed lines of the invocation's stdout.
   */
  const lines = stdout
    .split('\n',)
    .map(function trimLine(line,): string {
      return line.trim();
    },)
    .filter(function isNonEmpty(line,): boolean {
      return line.length > 0;
    },);
  if (lines.length === 0) {
    throw new AdbCommandError(
      `cmd appops query-op printed no output; expected package names or ${JSON.stringify(NO_OPERATIONS)}`,
    );
  }
  if (lines.includes(NO_OPERATIONS,)) {
    if (lines.length === 1)
      return [];
    throw new AdbCommandError(
      `cmd appops query-op printed ${JSON.stringify(NO_OPERATIONS)} together with other output: ${JSON.stringify(stdout)}`,
    );
  }
  /**
   First line that is not a valid bare package id.
   */
  const invalid = lines.find(function isInvalidPackageName(line,): boolean {
    return !isValidPackageName({ name: line, },);
  },);
  if (invalid !== undefined) {
    throw new AdbCommandError(
      `cmd appops query-op printed an unrecognised line ${JSON.stringify(invalid)}; `
        + `expected bare package names or ${JSON.stringify(NO_OPERATIONS)}`,
    );
  }
  return lines;
}

/**
 Parse `cmd appops get AUTO_REVOKE_PERMISSIONS_IF_UNUSED` output into whether
 the package is exempted.
 
 The accepted forms come from AOSP `AppOpsService.java` `Shell.onShellCommand`
 case `get` at commit `1cdfff555f4a21f71ccc978290e2e212e2f8b168`: it prints
 `No operations.` plus `Default mode: <mode>`, or one or more entries of
 `[Uid mode: ]<OP>: <mode>` optionally followed by time or running fields.
 Any other output is refused instead of being read as not exempted.
 
 @param stdout - Captured stdout from the `get` invocation.
 
 @returns Whether the effective mode Android printed is `ignore`.
 
 @throws {@link AdbCommandError} when the output fits none of the source forms.
 
 @example
 ```ts
 parseExemptedGet({ stdout: 'AUTO_REVOKE_PERMISSIONS_IF_UNUSED: ignore\n', },);
 // true
 ```
 */
export function parseExemptedGet({ stdout, }: { readonly stdout: string; },): boolean {
  /**
   Non-empty trimmed lines of the invocation's stdout.
   */
  const lines = stdout
    .split('\n',)
    .map(function trimLine(line,): string {
      return line.trim();
    },)
    .filter(function isNonEmpty(line,): boolean {
      return line.length > 0;
    },);
  if (lines.length === 0) {
    throw new AdbCommandError(
      `cmd appops get printed no output; expected ${JSON.stringify(NO_OPERATIONS)} or an ${AUTO_REVOKE_OP} entry`,
    );
  }
  /**
   Parsed lines of the invocation's stdout.
   */
  const entries = lines.map(function parseLine(line,): GetEntry {
    return parseGetEntry({
      line,
      stdout,
    },);
  },);
  /**
   Entries that carry a mode value.
   */
  const modeEntries = entries.filter(isModeEntry,);
  /**
   Entries naming an explicit default mode.
   */
  const defaultEntries = modeEntries.filter(function isDefault(entry,): boolean {
    return entry.scope === 'default';
  },);
  /**
   Whether Android printed its no-operations line.
   */
  const hasNoOperations = modeEntries.length < entries.length;
  /**
   First explicit uid-mode entry, when present.
   */
  const [uidEntry,] = modeEntries.filter(function isUid(entry,): boolean {
    return entry.scope === 'uid';
  },);
  /**
   First package entry, when present.
   */
  const [packageEntry,] = modeEntries.filter(function isPackage(entry,): boolean {
    return entry.scope === 'package';
  },);
  if (hasNoOperations) {
    if ((uidEntry !== undefined) || (packageEntry !== undefined)) {
      throw new AdbCommandError(
        `cmd appops get printed ${JSON.stringify(NO_OPERATIONS)} together with operation entries: ${JSON.stringify(stdout)}`,
      );
    }
    /**
     Default mode Android printed, or the ordinary default when the line was absent.
     */
    const [defaultEntry,] = defaultEntries;
    /**
     Effective mode when no explicit entry exists.
     */
    const effectiveMode = defaultEntry === undefined
      ? 'default'
      : defaultEntry.mode;
    return effectiveMode === MODE_IGNORE;
  }
  if (defaultEntries.length > 0) {
    throw new AdbCommandError(
      `cmd appops get printed ${JSON.stringify(DEFAULT_MODE_PREFIX.trim())} without ${JSON.stringify(NO_OPERATIONS)}: ${JSON.stringify(stdout)}`,
    );
  }
  if (uidEntry !== undefined)
    return uidEntry.mode === MODE_IGNORE;
  if (packageEntry === undefined) {
    throw new AdbCommandError(
      `cmd appops get printed no ${AUTO_REVOKE_OP} entry: ${JSON.stringify(stdout)}`,
    );
  }
  return packageEntry.mode === MODE_IGNORE;
}

//endregion
