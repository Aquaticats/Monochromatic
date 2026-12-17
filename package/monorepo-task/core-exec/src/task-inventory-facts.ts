/**
 Builds one task's facts from its mise entry, variables, capabilities, scopes and lifetime.

 @module
 */

import { relative, } from 'node:path';

import { splitTaskName, } from './task-inventory-names.ts';
import type {
  ListedMiseTask,
  UsageSpecSummary,
} from './task-inventory-mise.ts';
import {
  ioIn,
  type IoInfo,
} from './task-inventory-needs.ts';
import { capabilitiesIn, } from './task-inventory-capabilities.ts';
import type { TaskFacts, } from './task-inventory-types.ts';
import { classifyLifetime, } from './task-inventory-text-lifetime.ts';
import { classifyStart, } from './task-inventory-text-start.ts';
import type { TomlSourceInventory, } from './task-inventory-toml.ts';
import {
  expandRun,
  expandVariables,
  type VariableExpansion,
} from './task-inventory-vars.ts';

/**
 Root config path.
 */
const ROOT_CONFIG = 'mise.toml';

/**
 Merges root and package variable strings.

 @param rootVars - root `[vars]`
 
 @param sourceVars - package `[vars]` or nothing

 @returns merged variables with package values overriding root
 */
function mergedVars({
  rootVars,
  sourceVars,
}: {
  readonly rootVars: Readonly<Record<string, string>>;
  readonly sourceVars: Readonly<Record<string, string>>;
}): Readonly<Record<string, string>> {
  return {
    ...rootVars,
    ...sourceVars,
  };
}

/**
 Expands a list of text fields and unions their variable names.

 @param fields - text fields to expand
 
 @param vars - merged variables
 
 @param configRoot - task config root spelling

 @returns joined expanded text and unioned variable sets
 */
function expandFields({
  fields,
  vars,
  configRoot,
}: {
  readonly fields: readonly string[];
  readonly vars: Readonly<Record<string, string>>;
  readonly configRoot: string;
}): VariableExpansion {
  /**
   The direct value.
   */
  const direct = new Set<string>();
  /**
   The all value.
   */
  const all = new Set<string>();
  /**
   The unresolved value.
   */
  const unresolved = new Set<string>();
  /**
   The texts value.
   */
  const texts: string[] = [];
  for (const field of fields) {
    /**
     The expanded value.
     */
    const expanded = expandVariables({
      text: field,
      vars,
      configRoot,
    },);
    texts.push(expanded.text,);
    for (const name of expanded.direct)
      direct.add(name,);
    for (const name of expanded.all)
      all.add(name,);
    for (const name of expanded.unresolved)
      unresolved.add(name,);
  }
  return {
    text: texts.join('\n',),
    direct: [...direct,].toSorted(),
    all: [...all,].toSorted(),
    unresolved: [...unresolved,].toSorted(),
  };
}

/**
 Builds one task's facts from its mise entry, variables, capabilities and scopes.

 @param task - mise task entry
 
 @param root - repository root
 
 @param rootVars - root variables
 
 @param sourceByPath - parsed config files by path
 
 @param usageSpecs - usage summaries by usage string

 @returns task facts

 @example
 ```ts
 factsOfTask({ task, root, rootVars, sourceByPath, usageSpecs });
 ```
 */
export function factsOfTask({
  task,
  root,
  rootVars,
  sourceByPath,
  usageSpecs,
}: {
  readonly task: ListedMiseTask;
  readonly root: string;
  readonly rootVars: Readonly<Record<string, string>>;
  readonly sourceByPath: ReadonlyMap<string, TomlSourceInventory>;
  readonly usageSpecs: ReadonlyMap<string, UsageSpecSummary>;
}): TaskFacts {
  /**
   The anonymous value.
   */
  const {
    localName,
    packagePath,
  } = splitTaskName({ name: task.name, },);
  /**
   The source path value.
   */
  const sourcePath = relative(
    root,
    task.source,
  )
    .replaceAll(
    '\\',
    '/',
    );
  /**
   The source value.
   */
  const source = sourcePath === ROOT_CONFIG ? sourceByPath.get(ROOT_CONFIG,) : sourceByPath.get(sourcePath,);
  /**
   The vars value.
   */
  const vars = mergedVars({
    rootVars,
    sourceVars: source?.vars ?? {},
  },);
  /**
   The config root value.
   */
  const configRoot = packagePath ?? '.';
  /**
   The expanded run value.
   */
  const expandedRun = expandRun({
    run: task.run,
    vars,
    configRoot,
  },);
  /**
   The expanded fields value.
   */
  const expandedFields = expandFields({
    fields: [
      task.description,
      ...task.env,
    ],
    vars,
    configRoot,
  },);
  /**
   The usage spec value.
   */
  const usageSpec = task.usage === '' ? undefined : usageSpecs.get(task.usage,);
  /**
   The start value.
   */
  const start = classifyStart({
    task,
    expandedText: expandedRun.text,
  },);
  /**
   The capability text value.
   */
  const capabilityText = [
    localName,
    task.description,
    task.usage,
    expandedRun.text,
    expandedFields.text,
  ].join('\n',);
  /**
   The capabilities value.
   */
  const capabilities = capabilitiesIn({ text: capabilityText, },);
  /**
   The io value.
   */
  const io: IoInfo = ioIn({
    text: [
      task.description,
      expandedRun.text,
      expandedFields.text,
    ].join('\n',),
    shellRedirection: (start.kind === 'shell-text') || (start.kind === 'words')
      || (start.kind === 'task-chain'),
    ...(packagePath === undefined ? {} : { packagePath, }),
  },);
  /**
   The spec text value.
   */
  const specText = usageSpec === undefined
    ? ''
    : `${usageSpec.usage} ${usageSpec.args
      .map(function argHelp(arg) { return arg.help; },)
      .join(' ',)} ${usageSpec.flags
        .map(function flagHelp(flag) { return `${flag.usage} ${flag.help}`; },)
        .join(' ',)}`;
  /**
   The lifetime value.
   */
  const lifetime = classifyLifetime({
    task,
    localName,
    expandedText: `${expandedRun.text}\n${specText}`,
    ...(usageSpec === undefined ? {} : { usageSpec, }),
  },);
  /**
   The vars used value.
   */
  const varsUsed = [...new Set([
    ...expandedRun.direct,
    ...expandedFields.direct,
  ]),].toSorted();
  /**
   The vars all value.
   */
  const varsAll = [...new Set([
    ...expandedRun.all,
    ...expandedFields.all,
  ]),].toSorted();
  /**
   The vars unresolved value.
   */
  const varsUnresolved = [...new Set([
    ...expandedRun.unresolved,
    ...expandedFields.unresolved,
  ]),].toSorted();
  return {
    name: task.name,
    localName,
    ...(packagePath === undefined ? {} : { packagePath, }),
    source: sourcePath,
    description: task.description,
    hidden: task.hide,
    aliases: task.aliases,
    depends: task.depends,
    dependsPost: task.depends_post,
    waitFor: task.wait_for,
    env: task.env,
    usage: task.usage,
    shell: task.shell ?? '',
    dir: task.dir,
    start,
    varsUsed,
    varsAll,
    varsUnresolved,
    ...(usageSpec === undefined ? {} : { usageSpec, }),
    capabilities,
    io,
    lifetime,
    rawRun: task.run,
  };
}
