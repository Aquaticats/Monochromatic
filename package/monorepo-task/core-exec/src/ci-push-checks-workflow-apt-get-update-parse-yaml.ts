/**
 Reading the run scripts of one workflow or composite action text, or why its YAML could not be read.

 The workflow is parsed with the workspace's `yaml` library, which resolves anchors and aliases the way GitHub Actions
 does. A workflow or action that cannot be read fails closed, as the workflow permission check beside this check does.

 @module
 */

import {
  parseDocument,
} from 'yaml';

//region Reading YAML values

/**
 What one workflow or action text holds: its run scripts, or why its YAML could not be read.
 */
export type RunScriptsRead =
  | {
    readonly readable: true;
    readonly scripts: readonly string[];
  }
  | {
    readonly readable: false;
    readonly reason: string;
  };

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
 The run scripts of one steps sequence, when the parsed value is an array of step mappings.

 @param steps - the parsed `steps` value

 @returns every string `run` value in order

 @example
 ```ts
 runScriptsOfSteps([{ run: 'echo hi' }]); // ['echo hi']
 ```
 */
function runScriptsOfSteps(steps: unknown,): readonly string[] {
  if (!Array.isArray(steps,)) return [];
  /**
   The run scripts found so far.
   */
  const scripts: string[] = [];
  for (const step of steps) {
    if (!isMapping(step,)) continue;
    if ((typeof step.run) === 'string') scripts.push(step.run,);
  }
  return scripts;
}

/**
 The run scripts of one workflow or composite action value.

 @param value - the parsed YAML value

 @returns every run script a job's or action's steps declare

 @example
 ```ts
 runScriptsOfWorkflow({
   jobs: { build: { steps: [{ run: 'echo hi' }] } },
 }); // ['echo hi']
 ```
 */
function runScriptsOfWorkflow(value: unknown,): readonly string[] {
  if (!isMapping(value,)) return [];
  /**
   The run scripts found so far.
   */
  const scripts: string[] = [];
  if (isMapping(value.jobs,)) {
    for (const job of Object.values(value.jobs,)) {
      if (!isMapping(job,)) continue;
      scripts.push(...runScriptsOfSteps(job.steps,),);
    }
  }
  if (isMapping(value.runs,)) scripts.push(...runScriptsOfSteps(value.runs.steps,),);
  return scripts;
}

/**
 The run scripts one workflow or action text declares, or why its YAML could not be read.

 @param text - the workflow's or action's whole text

 @returns the run scripts or the reason reading failed

 @example
 ```ts
 const read = runScriptsOfWorkflowText({ text: 'jobs:\n  build:\n    steps:\n      - run: echo hi\n' });
 ```
 */
export function runScriptsOfWorkflowText({ text, }: { readonly text: string; },): RunScriptsRead {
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
  if (document.errors.length > 0) {
    /**
     Every message the YAML library gave.
     */
    const messages: string[] = [];
    for (const parseError of document.errors) messages.push(parseError.message,);
    return {
      readable: false,
      reason: `the workflow could not be read as YAML: ${messages.join('; ',)}`,
    };
  }
  /**
   The parsed workflow value, when it can be converted to JavaScript values.
   */
  let value: unknown;
  try {
    value = document.toJS();
  }
  catch (error) {
    return {
      readable: false,
      reason: `the workflow could not be read as YAML: ${String(error,)}`,
    };
  }
  if (!isMapping(value,)) return {
    readable: false,
    reason: 'the workflow could not be read as a YAML mapping',
  };
  return {
    readable: true,
    scripts: runScriptsOfWorkflow(value,),
  };
}

//endregion Reading YAML values
