/**
 Validation of scenario sample file declarations and outside-the-terminal
 write steps.
 */

import { ScenarioError, } from './errors.ts';
import {
  normalizedHomeFilePath,
  UNSAFE_PATH,
} from './relative-file-path.ts';
import {
  ABSENT,
  optionalString,
  requiredString,
} from './scenario-fields.ts';
import type {
  ScenarioSampleFile,
  WriteFileStep,
} from './scenario.ts';
import {
  isUnknownRecord,
  type UnknownRecord,
} from './unknown-record.ts';

/**
 Sentinel returned when a scenario declares no sample files.
 */
export const NO_SAMPLE_FILES: unique symbol = Symbol('sampleFiles field was absent',);

/**
 Validates one declared sample file and returns a normalized copy.

 @param value - unknown sample file entry

 @param index - zero-based entry position

 @returns checked sample file declaration

 @throws ScenarioError when the path leaves home or the source is malformed
 */
function validateSampleFile({
  value,
  index,
}: {
  readonly value: unknown;
  readonly index: number;
},): ScenarioSampleFile {
  /**
   Sample file description used in validation errors.
   */
  const where = `sampleFiles[${String(index,)}]`;
  if (!isUnknownRecord(value,))
    throw new ScenarioError(`${where}: must be an object`,);
  /**
   Raw path declared by the sample file.
   */
  const rawPath = requiredString({
    record: value,
    field: 'path',
    where,
  },);
  /**
   Normalized path inside the invented home folder.
   */
  const path = normalizedHomeFilePath(rawPath,);
  if (path === UNSAFE_PATH) {
    throw new ScenarioError(
      `${where}: "path" leaves the home folder: ${rawPath}`,
    );
  }
  /**
   Optional timestamp assigned to the file and its parent folder.
   */
  const modifiedAtField = optionalString({
    record: value,
    field: 'modifiedAt',
    where,
  },);
  if (
    (modifiedAtField !== ABSENT)
      && Number.isNaN(Date.parse(modifiedAtField,),)
  ) {
    throw new ScenarioError(
      `${where}: "modifiedAt" must be an ISO 8601 date time`,
    );
  }
  /**
   Whether the entry carries inline text.
   */
  const hasContent = value.content !== undefined;
  /**
   Whether the entry names a file beside the scenario.
   */
  const hasFrom = value.from !== undefined;
  if (hasContent === hasFrom) {
    throw new ScenarioError(
      `${where}: must declare exactly one of "content" or "from"`,
    );
  }
  if (hasContent) {
    if ((typeof value.content) !== 'string')
      throw new ScenarioError(`${where}: "content" must be a string`,);
    return {
      path,
      content: value.content,
      ...modifiedAtField === ABSENT ? {} : { modifiedAt: modifiedAtField, },
    };
  }
  /**
   Raw path of the text file beside the scenario.
   */
  const rawFrom = requiredString({
    record: value,
    field: 'from',
    where,
  },);
  /**
   Normalized source path beside the scenario.
   */
  const from = normalizedHomeFilePath(rawFrom,);
  if (from === UNSAFE_PATH) {
    throw new ScenarioError(
      `${where}: "from" leaves the scenario folder: ${rawFrom}`,
    );
  }
  return {
    path,
    from,
    ...modifiedAtField === ABSENT ? {} : { modifiedAt: modifiedAtField, },
  };
}

/**
 Validates a scenario's optional sample file list.

 @param value - raw `sampleFiles` field from a scenario object

 @returns checked sample files, or {@link NO_SAMPLE_FILES} when absent

 @throws ScenarioError when the field is malformed or duplicates a path

 @example
 ```ts
 const sampleFiles = validateSampleFiles(raw.sampleFiles);
 ```
 */
export function validateSampleFiles(
  value: unknown,
): readonly ScenarioSampleFile[] | typeof NO_SAMPLE_FILES {
  if (value === undefined)
    return NO_SAMPLE_FILES;
  if (!Array.isArray(value)) {
    throw new ScenarioError(
      'scenario: "sampleFiles" must be an array',
    );
  }
  /**
   Paths already declared by earlier sample files.
   */
  const seenPaths = new Set<string>();
  /**
   Checked sample file entries.
   */
  const checked: ScenarioSampleFile[] = [];
  for (const [sampleIndex, entry,] of value.entries()) {
    /**
     Checked sample file entry.
     */
    const file = validateSampleFile({
      value: entry,
      index: sampleIndex,
    },);
    if (seenPaths.has(file.path,)) {
      throw new ScenarioError(
        `scenario: duplicate sample file path "${file.path}"`,
      );
    }
    seenPaths.add(file.path,);
    checked.push(file,);
  }
  return checked;
}

/**
 Validates an outside-the-terminal sample file write step.

 @param value - raw step record

 @param where - step description used in errors

 @param label - optional validated label

 @returns checked write file step

 @throws ScenarioError when the path leaves home or the content is malformed

 @example
 ```ts
 const step = validateWriteFileStep({ value, where, label });
 ```
 */
export function validateWriteFileStep({
  value,
  where,
  label,
}: {
  readonly value: UnknownRecord;
  readonly where: string;
  readonly label?: string;
},): WriteFileStep {
  /**
   Relative path of the sample file changed from outside the terminal.
   */
  const rawPath = requiredString({
    record: value,
    field: 'path',
    where,
  },);
  /**
   Normalized path inside the invented home folder.
   */
  const path = normalizedHomeFilePath(rawPath,);
  if (path === UNSAFE_PATH) {
    throw new ScenarioError(
      `${where}: "path" leaves the home folder: ${rawPath}`,
    );
  }
  /**
   New text written to the sample file.
   */
  const { content, } = value;
  if ((typeof content) !== 'string')
    throw new ScenarioError(`${where}: "content" must be a string`,);
  /**
   Optional caption line explaining the outside change.
   */
  const caption = optionalString({
    record: value,
    field: 'caption',
    where,
  },);
  return {
    kind: 'writeFile',
    path,
    content,
    ...label === undefined ? {} : { label, },
    ...caption === ABSENT ? {} : { caption, },
  };
}
