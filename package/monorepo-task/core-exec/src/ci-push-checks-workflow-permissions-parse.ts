/**
 Reading the top-level and job-level `permissions` declarations out of a GitHub Actions workflow text.

 The workflow is parsed with the workspace's `yaml` library, which resolves anchors and aliases the way GitHub Actions
 does. GitHub Actions documents anchors and aliases
 ([Reusing workflow configurations](https://docs.github.com/en/actions/reference/workflows-and-actions/reusing-workflow-configurations#yaml-anchors-and-aliases))
 and does not support YAML merge keys (`<<`), so a merge key and any other form the walk cannot read become a
 {@link PermissionsSpec} of kind `unreadable`, and the check fails closed instead of passing a workflow that might ask
 for write access.

 @module
 */

import {
  parseDocument,
} from 'yaml';

//region Permission values

/**
 One `permissions` value as the workflow declares it.
 */
export type PermissionsSpec =
  | {
    readonly kind: 'empty';
  }
    | {
      readonly kind: 'read-all';
    }
    | {
      readonly kind: 'write-all';
    }
    | {
      readonly kind: 'mapping';
    /**
     Each scope and the access its line declares.
     */
      readonly entries: ReadonlyMap<string, string>;
    }
    | {
      readonly kind: 'unreadable';
    /**
     The text the walker could not read.
     */
      readonly text: string;
    };

/**
 One job a workflow declares, with the `permissions` key its own fields hold.
 */
export type WorkflowJob = {
  /**
   The job's id, as `jobs.<id>` spells it.
   */
  readonly id: string;
  /**
   The job's own `permissions`, when the job declares one.
   */
  readonly permissions?: PermissionsSpec;
};

/**
 What the permission walk reads from one workflow text.
 */
export type WorkflowPermissions = {
  /**
   The workflow's top-level `permissions`, when it declares one.
   */
  readonly topLevel?: PermissionsSpec;
  /**
   The jobs the workflow declares, in file order.
   */
  readonly jobs: readonly WorkflowJob[];
  /**
   Why the whole workflow could not be read, when parsing failed or a merge key made it unsupported by GitHub Actions.
   */
  readonly unreadable?: string;
};

//endregion Permission values

//region Reading YAML values

/**
 The shorthand permission that grants no write scope.
 */
const READ_ALL = 'read-all';

/**
 The shorthand permission that grants every write scope.
 */
const WRITE_ALL = 'write-all';

/**
 The YAML merge key GitHub Actions does not support.
 */
const MERGE_KEY = '<<';

/**
 The access values a permission mapping may name in a GitHub Actions workflow.
 */
const PERMISSION_ACCESS_VALUES: ReadonlySet<string> = new Set([
  'none',
  'read',
  'write',
],);

/**
 Whether a parsed YAML value is a mapping.

 @param value - a value the `yaml` library parsed

 @returns whether the value is a non-array object

 @example
 ```ts
 isMapping({}); // true
 ```
 */
function isMapping(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 A short text for a value the permission walk could not read.

 @param value - a parsed YAML value

 @returns the value as text for the failure line

 @example
 ```ts
 unreadableTextOf({ value: 'write' }); // 'write'
 ```
 */
function unreadableTextOf({ value, }: { readonly value: unknown; },): string {
  if ((typeof value) === 'string') return value;
  if ((typeof value) === 'number') return String(value,);
  if ((typeof value) === 'boolean') return String(value,);
  if ((typeof value) === 'bigint') return String(value,);
  if (value === null) return 'null';
  if (Array.isArray(value,)) return '[...]';
  return '{...}';
}

/**
 Whether a mapping carries a merge key, which GitHub Actions does not support.

 @param value - a parsed YAML value

 @returns whether the value is a mapping holding a `<<` key

 @example
 ```ts
 hasMergeKey({ value: { '<<': { contents: 'read' } } }); // true
 ```
 */
function hasMergeKey({ value, }: { readonly value: unknown; },): boolean {
  return isMapping(value,)
    && Object.hasOwn(
      value,
      MERGE_KEY,
    );
}

/**
 The permission value one parsed YAML node declares.

 @param value - the parsed `permissions` node

 @returns the permission value the node declares

 @example
 ```ts
 permissionsSpecOfValue({ value: { contents: 'read' } });
 ```
 */
function permissionsSpecOfValue({ value, }: { readonly value: unknown; },): PermissionsSpec {
  if (value === null) return {
    kind: 'unreadable',
    text: 'permissions: with no value',
  };
  if ((typeof value) === 'string') {
    if (value === READ_ALL) return { kind: 'read-all', };
    if (value === WRITE_ALL) return { kind: 'write-all', };
    return {
      kind: 'unreadable',
      text: value,
    };
  }
  if (!isMapping(value,)) return {
    kind: 'unreadable',
    text: unreadableTextOf({ value, },),
  };
  if (hasMergeKey({ value, },)) return {
    kind: 'unreadable',
    text: `the YAML merge key ${MERGE_KEY} is not supported by GitHub Actions`,
  };
  /**
   The scopes the mapping names, in file order.
   */
  const scopes = Object.keys(value,);
  if (scopes.length === 0) return { kind: 'empty', };
  /**
   Each scope and the access its entry declares.
   */
  const entries = new Map<string, string>();
  for (const scope of scopes) {
    /**
     The access the scope's entry declares.
     */
    const access = value[scope];
    if ((typeof access) !== 'string') {
      return {
        kind: 'unreadable',
        text: `${scope}: ${unreadableTextOf({ value: access, },)}`,
      };
    }
    if (!PERMISSION_ACCESS_VALUES.has(access,)) {
      return {
        kind: 'unreadable',
        text: `${scope}: ${access}`,
      };
    }
    entries.set(
      scope,
      access,
    );
  }
  return {
    kind: 'mapping',
    entries,
  };
}

/**
 The jobs a parsed workflow declares, each with its own `permissions` value.

 @param workflow - the parsed workflow mapping

 @returns each job in file order

 @example
 ```ts
 jobsOfValue({ workflow: { jobs: { build: { permissions: {} } } } });
 ```
 */
function jobsOfValue({ workflow, }: { readonly workflow: Record<string, unknown>; },): readonly WorkflowJob[] {
  /**
   The parsed jobs mapping, when the workflow declares one.
   */
  const jobsValue = workflow.jobs;
  if (!isMapping(jobsValue,)) return [];
  /**
   The jobs read so far.
   */
  const jobs: WorkflowJob[] = [];
  for (const [id, jobValue,] of Object.entries(jobsValue,)) {
    if (!isMapping(jobValue,)) {
      jobs.push({ id, },);
      continue;
    }
    if (hasMergeKey({ value: jobValue, },)) {
      jobs.push({
        id,
        permissions: {
          kind: 'unreadable',
          text: `the YAML merge key ${MERGE_KEY} is not supported by GitHub Actions`,
        },
      },);
      continue;
    }
    if (Object.hasOwn(
      jobValue,
      'permissions',
    )) {
      jobs.push({
        id,
        permissions: permissionsSpecOfValue({ value: jobValue.permissions, },),
      },);
      continue;
    }
    jobs.push({ id, },);
  }
  return jobs;
}

//endregion Reading YAML values

//region Reading one workflow

/**
 The top-level and job-level permissions of one workflow text.

 @param text - the workflow file's whole text

 @returns the top-level permissions, every job's permissions, or why the workflow could not be read

 @example
 ```ts
 const permissions = workflowPermissionsOf({ text: 'jobs:\n  build:\n    permissions: {}\n' });
 ```
 */
export function workflowPermissionsOf({ text, }: { readonly text: string; },): WorkflowPermissions {
  /**
   The parsed YAML document, with YAML 1.2 semantics so a merge key stays visible instead of being expanded.
   */
  const document = parseDocument(
    text,
    {
      merge: false,
      version: '1.2',
    },
  );
  /**
   The errors the YAML parser reported for this document.
   */
  const { errors, } = document;
  if (errors.length > 0) {
    /**
     Every message the YAML library gave for the document.
     */
    const messages: string[] = [];
    for (const parseError of errors)
      messages.push(parseError.message,);
    return {
      jobs: [],
      unreadable: `the workflow could not be read as YAML: ${messages.join('; ',)}`,
    };
  }
  /**
   The parsed workflow value, when it can be converted to JavaScript values.
   */
  const read = workflowValueOf({ document, },);
  if (!read.readable) return {
    jobs: [],
    unreadable: `the workflow could not be read as YAML: ${read.error}`,
  };
  /**
   The parsed workflow value.
   */
  const { value: workflow, } = read;
  if (!isMapping(workflow,)) return {
    jobs: [],
    unreadable: 'the workflow could not be read as a YAML mapping',
  };
  if (hasMergeKey({ value: workflow, },)) return {
    jobs: [],
    unreadable: `the workflow could not be read: the YAML merge key ${MERGE_KEY} is not supported by GitHub Actions`,
  };
  /**
   The parsed jobs mapping, when the workflow declares one.
   */
  const jobsValue = workflow.jobs;
  if (hasMergeKey({ value: jobsValue, },)) return {
    jobs: [],
    unreadable: `the workflow could not be read: the YAML merge key ${MERGE_KEY} is not supported by GitHub Actions`,
  };
  /**
   Every job the workflow declares.
   */
  const jobs = jobsOfValue({ workflow, },);
  if (!Object.hasOwn(
    workflow,
    'permissions',
  )) return { jobs, };
  return {
    topLevel: permissionsSpecOfValue({ value: workflow.permissions, },),
    jobs,
  };
}

/**
 One workflow document converted to JavaScript values, or the failure of that conversion.
 */
type WorkflowValueRead =
  | {
    readonly readable: true;
    /**
     The parsed workflow value.
     */
    readonly value: unknown;
  }
    | {
      readonly readable: false;
      /**
       The failure conversion reported.
       */
      readonly error: string;
    };

/**
 Converts one parsed YAML document to JavaScript values.

 @param document - the parsed YAML document

 @returns the value, or why the conversion failed

 @example
 ```ts
 workflowValueOf({ document });
 ```
 */
function workflowValueOf({
  document,
}: {
  readonly document: ReturnType<typeof parseDocument>;
},): WorkflowValueRead {
  try {
    return {
      readable: true,
      value: document.toJS(),
    };
  }
  catch (error) {
    return {
      readable: false,
      error: String(error,),
    };
  }
}

//endregion Reading one workflow
