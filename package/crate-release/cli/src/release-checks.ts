/**
 The release checks of a crate: the workflows whose last finished run at GitHub must meet whoever prepares its next
 release. The list is data of the crate's registry entry, so every other crate sees no check of its own.

 @module
 */

import { usesOnly, } from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';

import {
  workflowNameCharacters,
} from './constants.ts';
import { CrateReleaseError, } from './error.ts';
import { isRecord, } from './json-value.ts';

/**
 Where a red check's test and stage names are kept on GitHub.

 An artifact log is downloaded by its name and read relative to the artifact's root; a job log is read through the
 jobs endpoint of the run.
 */
export type ReleaseCheckSource =
  | {
    readonly kind: 'nextestLog' | 'gateLog';
    readonly artifact: string;
    readonly file: string;
  }
    | {
      readonly kind: 'jobLog';
      readonly job: string;
    };

/**
 One check that belongs to a crate: its workflow, the jobs a called run shows of it, and where its red names are kept.
 */
export type ReleaseCheckSpec = {
  /**
   Name a release preparation prints for this check.
   */
  readonly name: string;
  /**
   Workflow file whose runs are this check's standalone runs.
   */
  readonly workflow: string;
  /**
   Job names as the workflow gives them; a name starting with an entry matches every matrix job that starts with it.
   */
  readonly calledJobNames: readonly string[];
  /**
   Job whose conclusion is the check's verdict, or one of the check's matrix job prefixes.
   */
  readonly verdictJob: string;
  /**
   Sources of the test and stage names a red run keeps.
   */
  readonly sources: readonly ReleaseCheckSource[];
};

/**
 Keys a check entry may hold.
 */
const checkKeys: readonly string[] = [
  'name',
  'workflow',
  'calledJobNames',
  'verdictJob',
  'sources',
];

/**
 Kinds of a source entry.
 */
const sourceKinds: readonly string[] = [
  'nextestLog',
  'gateLog',
  'jobLog',
];

/**
 Refuse a value that is not non-empty text, naming its field.

 @param value - value as written

 @param label - field's place for the message

 @returns the text

 @throws CrateReleaseError when the value is not non-empty text
 */
function requiredText({
  value,
  label,
}: {
  readonly value: unknown;
  readonly label: string;
}): string {
  if (((typeof value) !== 'string') || (value.trim() === ''))
    throw new CrateReleaseError(`${label} must be non-empty text.`);
  return value as string;
}

/**
 Read a list of non-empty job names.

 @param value - field as written

 @param label - field's place for the message

 @returns the job names

 @throws CrateReleaseError when the field is not a list of non-empty text
 */
function jobNames({
  value,
  label,
}: {
  readonly value: unknown;
  readonly label: string;
}): readonly string[] {
  if ((!Array.isArray(value)) || (value.length === 0))
    throw new CrateReleaseError(`${label} must be a non-empty list of job names.`);
  return (value as readonly unknown[]).map(function parseName(
    entry,
    index
  ) {
    return requiredText({
      value: entry,
      label: `${label}[${String(index)}]`,
    });
  });
}

/**
 Read one source of red names.

 @param value - source as written

 @param label - source's place for the message

 @returns the source

 @throws CrateReleaseError when its kind or fields are missing, unknown or unsafe
 */
function parseSource({
  value,
  label,
}: {
  readonly value: unknown;
  readonly label: string;
}): ReleaseCheckSource {
  if (!isRecord(value))
    throw new CrateReleaseError(`${label} must be an object.`);
  /**
   Kind of the source.
   */
  const kind = requiredText({
    value: value.kind,
    label: `${label} "kind"`,
  });
  if (!sourceKinds.includes(kind))
    throw new CrateReleaseError(`${label} "kind" must be one of ${JSON.stringify(sourceKinds)}, got ${JSON.stringify(kind)}.`);
  /**
   Keys the chosen kind uses.
   */
  const allowed = kind === 'jobLog' ? [
    'kind',
    'job'
  ] : [
    'kind',
    'artifact',
    'file'
  ];
  /**
   Keys the source does not define.
   */
  const unknown = Object.keys(value)
    .filter(function isUnknown(key) {
      return !allowed.includes(key);
    });
  if (unknown.length > 0)
    throw new CrateReleaseError(`${label} has fields ${JSON.stringify(unknown)} that its kind does not use.`);
  if (kind === 'jobLog')
    return {
      kind: 'jobLog',
      job: requiredText({
        value: value.job,
        label: `${label} "job"`,
      }),
    };
  /**
   Artifact name.
   */
  const artifact = requiredText({
    value: value.artifact,
    label: `${label} "artifact"`,
  });
  /**
   File inside the artifact.
   */
  const file = requiredText({
    value: value.file,
    label: `${label} "file"`,
  });
  if (file.startsWith('/')
    || file.split('/')
      .includes('..')
    || file.includes('\0'))
    throw new CrateReleaseError(`${label} "file" must be a relative path inside its artifact, got ${JSON.stringify(file)}.`);
  return {
    kind: kind === 'gateLog' ? 'gateLog' : 'nextestLog',
    artifact,
    file,
  };
}

/**
 Read one check of a registry entry.

 @param value - check as written

 @param label - check's place for the message

 @returns the check

 @throws CrateReleaseError when anything is missing, unknown or unsafe
 */
function parseCheck({
  value,
  label,
}: {
  readonly value: unknown;
  readonly label: string;
}): ReleaseCheckSpec {
  if (!isRecord(value))
    throw new CrateReleaseError(`${label} must be an object.`);
  /**
   Keys the check does not define.
   */
  const unknown = Object.keys(value)
    .filter(function isUnknown(key) {
      return !checkKeys.includes(key);
    });
  if (unknown.length > 0)
    throw new CrateReleaseError(`${label} has unknown fields ${JSON.stringify(unknown)}; the fields are ${JSON.stringify(checkKeys)}.`);
  /**
   Workflow file name.
   */
  const workflow = requiredText({
    value: value.workflow,
    label: `${label} "workflow"`,
  });
  if ((!usesOnly({
    text: workflow,
    allowed: workflowNameCharacters,
  })) || ((!workflow.endsWith('.yml')) && (!workflow.endsWith('.yaml'))))
    throw new CrateReleaseError(`${label} "workflow" must be a workflow file name, got ${JSON.stringify(workflow)}.`);
  /**
   Sources of red names.
   */
  const writtenSources = value.sources;
  if ((!Array.isArray(writtenSources)) || (writtenSources.length === 0))
    throw new CrateReleaseError(`${label} "sources" must be a non-empty list.`);
  return {
    name: requiredText({
      value: value.name,
      label: `${label} "name"`,
    }),
    workflow,
    calledJobNames: jobNames({
      value: value.calledJobNames,
      label: `${label} "calledJobNames"`,
    }),
    verdictJob: requiredText({
      value: value.verdictJob,
      label: `${label} "verdictJob"`,
    }),
    sources: (writtenSources as readonly unknown[]).map(function parseAt(
      source,
      index
    ) {
      return parseSource({
        value: source,
        label: `${label} "sources"[${String(index)}]`,
      });
    }),
  };
}

/**
 Read the release checks a crate's registry entry names.

 @param value - `releaseChecks` field as written

 @param label - entry's place for the message, such as `crate "a"`

 @returns the checks in written order

 @throws CrateReleaseError when the field is present and is not a non-empty list of valid checks

 @example
 ```ts
 parseReleaseChecks();
 ```
 */
export function parseReleaseChecks({
  value,
  label,
}: {
  readonly value: unknown;
  readonly label: string;
}): readonly ReleaseCheckSpec[] {
  if ((!Array.isArray(value)) || (value.length === 0))
    throw new CrateReleaseError(`${label} "releaseChecks" must be a non-empty list.`);
  return (value as readonly unknown[]).map(function parseAt(
    check,
    index
  ) {
    return parseCheck({
      value: check,
      label: `${label} "releaseChecks"[${String(index)}]`,
    });
  });
}
