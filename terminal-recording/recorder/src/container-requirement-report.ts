/**
 The missing-requirement report the recording container writes beside the
 cast when a scenario's requested container facility is absent, and its
 host-side reader.
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type ContainerRequirementKind,
  RecordingEnvironmentError,
} from './errors.ts';
import { isUnknownRecord, } from './unknown-record.ts';

/**
 File written inside the container's output folder when a required container
 facility is missing.
 */
export const MISSING_CONTAINER_REQUIREMENT_FILE =
  'missing-container-requirement.json';

/**
 Sentinel returned when the container wrote no missing-requirement report.
 */
export const NO_MISSING_CONTAINER_REQUIREMENT: unique symbol = Symbol(
  'the recording container wrote no missing-requirement report',
);

/**
 Report written by the container when a requirement is missing.
 */
export type MissingContainerRequirementReport = {
  readonly kind: ContainerRequirementKind;
  readonly name: string;
  readonly detail: string;
};

/**
 Report read result, either a report or the absence sentinel.
 */
export type MissingContainerRequirementRead = MissingContainerRequirementReport
  | typeof NO_MISSING_CONTAINER_REQUIREMENT;

/**
 Whether a parsed value is one of the known requirement kinds.

 @param value - candidate kind string

 @returns whether the value is a requirement kind

 @example
 ```ts
 isRequirementKind('kernel-module'); // true
 ```
 */
function isRequirementKind(
  value: string,
): value is ContainerRequirementKind {
  return (value === 'capability')
    || (value === 'sysctl')
    || (value === 'package')
    || (value === 'kernel-module');
}

/**
 Parses a missing-requirement report JSON value.

 @param value - parsed JSON value

 @returns checked report, or the absence sentinel when malformed

 @example
 ```ts
 reportFrom({ kind: 'package', name: 'wireguard-tools', detail: 'wg failed' });
 ```
 */
function reportFrom(
  value: unknown,
): MissingContainerRequirementReport | typeof NO_MISSING_CONTAINER_REQUIREMENT {
  if (!isUnknownRecord(value,))
    return NO_MISSING_CONTAINER_REQUIREMENT;
  /**
   Raw requirement kind from the report.
   */
  const { kind, } = value;
  /**
   Raw requirement name from the report.
   */
  const { name, } = value;
  /**
   Raw requirement detail from the report.
   */
  const { detail, } = value;
  if (((typeof kind) !== 'string')
    || (!isRequirementKind(kind,))
    || ((typeof name) !== 'string')
    || ((typeof detail) !== 'string')) {
    return NO_MISSING_CONTAINER_REQUIREMENT;
  }
  return {
    kind,
    name,
    detail,
  };
}

/**
 Writes the missing-requirement report beside the cast file.

 @param directory - container output directory

 @param kind - requirement kind that is missing

 @param name - requirement name that is missing

 @param detail - diagnostic from the requirement check

 @throws RecordingEnvironmentError when the report cannot be written

 @example
 ```ts
 await writeMissingContainerRequirementReport({
   directory: outputDirectory,
   kind: 'kernel-module',
   name: 'wireguard',
   detail: 'Operation not supported',
 });
 ```
 */
export async function writeMissingContainerRequirementReport({
  directory,
  kind,
  name,
  detail,
}: {
  readonly directory: string;
  readonly kind: ContainerRequirementKind;
  readonly name: string;
  readonly detail: string;
},): Promise<void> {
  try {
    await writeFile(
      join(
        directory,
        MISSING_CONTAINER_REQUIREMENT_FILE,
      ),
      JSON.stringify({
        kind,
        name,
        detail,
      },),
      'utf8',
    );
  }
  catch (error) {
    throw new RecordingEnvironmentError(
      `cannot write missing-requirement report in ${directory}: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Reads the report text, treating an absent file as the absence sentinel.

 @param path - report file path

 @returns report text or the absence sentinel

 @throws RecordingEnvironmentError when the report file cannot be read

 @example
 ```ts
 await readReportText('/output/missing-container-requirement.json');
 ```
 */
async function readReportText(
  path: string,
): Promise<string | typeof NO_MISSING_CONTAINER_REQUIREMENT> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (isUnknownRecord(error,) && (error.code === 'ENOENT'))
      return NO_MISSING_CONTAINER_REQUIREMENT;
    throw new RecordingEnvironmentError(
      `cannot read missing-requirement report ${path}: ${caughtValueText(error,)}`,
    );
  }
}

/**
 Reads the missing-requirement report the container wrote, when present.

 @param directory - host staging output folder mounted into the container

 @returns checked report, or the absence sentinel when no report exists

 @throws RecordingEnvironmentError when the report exists but cannot be read
   or is not valid JSON

 @example
 ```ts
 const report = await readMissingContainerRequirementReport(outputDirectory);
 ```
 */
export async function readMissingContainerRequirementReport(
  directory: string,
): Promise<MissingContainerRequirementRead> {
  /**
   Path of the report inside the output folder.
   */
  const path = join(
    directory,
    MISSING_CONTAINER_REQUIREMENT_FILE,
  );
  /**
   Report text or the absence sentinel.
   */
  const text = await readReportText(path,);
  if ((typeof text) === 'symbol')
    return NO_MISSING_CONTAINER_REQUIREMENT;
  try {
    return reportFrom(JSON.parse(text,),);
  }
  catch (error) {
    throw new RecordingEnvironmentError(
      `missing-requirement report ${path} is not valid JSON: ${caughtValueText(error,)}`,
    );
  }
}
