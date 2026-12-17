#!/usr/bin/env node

/**
 Pants BUILD-file generator for the task-slice pilot.

 Reads the root `mise.toml` and one package `mise.toml`, resolves `extends`
 templates, expands `{{vars.*}}`, renames task separators from `:` to `.`,
 and writes the root and package `BUILD` files. The proposed home is a new
 `package/monorepo-task/pants-build` package; this pilot keeps the generator
 as a plainly runnable TypeScript file because this branch changes no
 `package.json` or `mise.toml`.

 Usage:
   node package/monorepo-task/pants-build/generate.ts --package package/pi-shared/model-pool --write
   node package/monorepo-task/pants-build/generate.ts --all --write
   node package/monorepo-task/pants-build/generate.ts --report
 */

import {
  readFileSync,
  readdirSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  getStaticTOMLValue,
  parseTOML,
} from '../../toml-edit/core/src/index.ts';

//region Types

type TomlTable = Record<string, unknown>;

interface TaskDefinition {
  readonly name: string;
  readonly raw: TomlTable;
  readonly merged: TomlTable;
}

interface TaskPlan {
  readonly kind:
    | 'node-inline'
    | 'argv'
    | 'fanout'
    | 'sequence'
    | 'unsupported';
  readonly reason?: string;
  readonly args?: readonly string[];
  readonly argv?: readonly string[];
  readonly body?: string;
  readonly children?: readonly string[];
  readonly steps?: readonly string[];
}

//endregion Types

//region TOML and variable expansion

/**
 Parse one TOML file with the repository's TOML parser wrapper.

 @param path - file to read

 @returns decoded top-level table
 */
function readToml(path: string): TomlTable {
  const source = readFileSync(path, 'utf8');
  const ast = parseTOML(source);
  return getStaticTOMLValue(ast) as TomlTable;
}

/**
 Expand `{{vars.name}}` placeholders recursively from the root `[vars]` table.

 @param text - source text to expand
 @param vars - root `[vars]` values
 @param seen - recursion guard for cyclic vars

 @returns expanded text, or null when a placeholder cannot be resolved
 */
function expandVariables(
  text: string,
  vars: TomlTable,
  seen: ReadonlySet<string> = new Set(),
): string | null {
  let result = text;
  for (let round = 0; round < 64; round += 1) {
    const next = result.replaceAll(/\{\{\s*vars\.([A-Za-z0-9_-]+)\s*\}\}/gu, (_match, key: string) => {
      if (seen.has(key)) {
        return '{{UNRESOLVED_CYCLE}}';
      }
      const value = vars[key];
      if (typeof value !== 'string') {
        return '{{UNRESOLVED_VAR}}';
      }
      const expanded = expandVariables(value, vars, new Set([...seen, key]));
      return expanded ?? '{{UNRESOLVED_VAR}}';
    });
    if (next === result) {
      return result;
    }
    result = next;
  }
  return result;
}

/**
 Merge one task entry over its `extends` template chain.

 @param name - task name in the package config
 @param raw - package task table
 @param templates - root `[task_templates]` table
 @param localTasks - package `[tasks]` table for local extends

 @returns merged task table
 */
function resolveTask(
  name: string,
  raw: TomlTable,
  templates: TomlTable,
  localTasks: TomlTable,
): TomlTable {
  const chain: TomlTable[] = [];
  const visit = (entry: TomlTable, seen: Set<string>): void => {
    const parentName = entry.extends;
    if (typeof parentName === 'string') {
      const localParent = parentName === name ? undefined : localTasks[parentName];
      if (typeof localParent === 'object' && localParent !== null && !seen.has(`local:${parentName}`)) {
        seen.add(`local:${parentName}`);
        visit(localParent as TomlTable, seen);
      }
      else if (!seen.has(`template:${parentName}`)) {
        const template = templates[parentName];
        if (typeof template === 'object' && template !== null) {
          seen.add(`template:${parentName}`);
          visit(template as TomlTable, seen);
        }
      }
    }
    chain.push(entry);
  };
  visit(raw, new Set());
  const merged: TomlTable = {};
  for (const entry of chain) {
    for (const [key, value] of Object.entries(entry)) {
      if (key !== 'extends') {
        merged[key] = value;
      }
    }
  }
  return merged;
}

//endregion TOML and variable expansion

//region Task classification

/**
 Split a simple command line into argv words, rejecting shell syntax.

 @param command - command string from a mise task

 @returns argv words, or null when the command needs a shell
 */
function simpleArgv(command: string): string[] | null {
  if (/[\n\r|&;<>$`(){}*?[\]~]/u.test(command)) {
    return null;
  }
  const words: string[] = [];
  let current = '';
  let quote: string | null = null;
  for (let index = 0; index < command.length; index += 1) {
    const char = command[index];
    if (quote !== null) {
      if (char === quote) {
        quote = null;
      }
      else if (char === '\\' && quote === '"' && index + 1 < command.length) {
        index += 1;
        current += command[index];
      }
      else {
        current += char;
      }
      continue;
    }
    if (char === '"' || char === "'") {
      quote = char;
      continue;
    }
    if (char === '\\' && index + 1 < command.length) {
      index += 1;
      current += command[index];
      continue;
    }
    if (/\s/u.test(char)) {
      if (current !== '') {
        words.push(current);
        current = '';
      }
      continue;
    }
    current += char;
  }
  if (quote !== null) {
    return null;
  }
  if (current !== '') {
    words.push(current);
  }
  return words.length === 0 ? null : words;
}

/**
 Name the direct children a mise fanout template addresses for a task.

 @param taskName - fanout task name
 @param taskNames - all task names in the same package config

 @returns direct child task names
 */
function directFanoutChildren(taskName: string, taskNames: readonly string[]): string[] {
  const prefix = `${taskName}:`;
  const depth = prefix.split(':').length;
  return taskNames.filter((name) => name.startsWith(prefix) && name.split(':').length === depth);
}

/**
 Decide how one resolved package task maps onto a Pants target.

 @param task - resolved task
 @param vars - root vars
 @param taskNames - sibling task names

 @returns classification and generated-body metadata
 */
function planTask(
  task: TaskDefinition,
  vars: TomlTable,
  taskNames: readonly string[],
): TaskPlan {
  const merged = task.merged;
  if (typeof merged.dir === 'string') {
    return { kind: 'unsupported', reason: 'dir field' };
  }
  if (typeof merged.shell === 'string'
    && merged.shell !== 'node --input-type=module-typescript -e'
  ) {
    return { kind: 'unsupported', reason: `shell: ${merged.shell}` };
  }
  if (merged.run === undefined) {
    return { kind: 'unsupported', reason: 'no run body' };
  }
  if (Array.isArray(merged.run)) {
    const steps: string[] = [];
    for (const item of merged.run) {
      if (typeof item === 'string') {
        const match = /^mise run ([^ ]+)$/u.exec(item.trim());
        if (match === null) {
          return { kind: 'unsupported', reason: 'array run item is not mise run <task>' };
        }
        const childName = match[1];
        if (!taskNames.includes(childName)) {
          return { kind: 'unsupported', reason: `array run names missing task ${childName}` };
        }
        steps.push(childName);
      }
      else if (typeof item === 'object' && item !== null) {
        const tasksField = (item as TomlTable).tasks;
        if (Array.isArray(tasksField) && tasksField.length === 1 && typeof tasksField[0] === 'string') {
          steps.push(tasksField[0]);
        }
        else {
          return { kind: 'unsupported', reason: 'array run object shape' };
        }
      }
      else {
        return { kind: 'unsupported', reason: 'array run item type' };
      }
    }
    return { kind: 'sequence', steps };
  }
  if (typeof merged.run !== 'string') {
    return { kind: 'unsupported', reason: 'run is not a string or array' };
  }
  const rawRun = merged.run;

  // Fanout templates use the root `vars.fanout` script, which reads MISE_TASK_NAME.
  if (rawRun.includes('{{vars.fanout}}')) {
    const children = directFanoutChildren(task.name, taskNames);
    if (children.length === 0) {
      return { kind: 'unsupported', reason: 'fanout with no direct child' };
    }
    return { kind: 'fanout', children };
  }
  if (rawRun.includes('{{vars.fanout_packages}}')) {
    return { kind: 'unsupported', reason: 'repository-wide package fanout needs root call-site list' };
  }
  const expanded = expandVariables(rawRun, vars);
  if (expanded === null) {
    return { kind: 'unsupported', reason: 'variable expansion failed' };
  }
  if (expanded.includes('{{')) {
    return { kind: 'unsupported', reason: 'unresolved template placeholder' };
  }
  if (merged.shell === 'node --input-type=module-typescript -e') {
    if (expanded.includes('{{vars.fanout')) {
      return { kind: 'unsupported', reason: 'fanout body shape' };
    }
    const body = expanded.replace(/\n+$/u, '');
    return {
      kind: 'node-inline',
      body,
      args: ['--input-type=module-typescript', '-e', body],
    };
  }
  const trimmed = expanded.trim();
  const miseRun = /^mise run ([^ ]+)$/u.exec(trimmed);
  if (miseRun !== null) {
    if (!taskNames.includes(miseRun[1])) {
      return { kind: 'unsupported', reason: `mise run names missing task ${miseRun[1]}` };
    }
    return { kind: 'sequence', steps: [miseRun[1]] };
  }
  const argv = simpleArgv(trimmed);
  if (argv === null) {
    return { kind: 'unsupported', reason: 'shell syntax in run body' };
  }
  if (!/^[A-Za-z0-9][A-Za-z0-9_.+-]*$/u.test(argv[0] ?? '')) {
    return { kind: 'unsupported', reason: 'command is not a plain executable name' };
  }
  return { kind: 'argv', argv };
}

//endregion Task classification

//region BUILD emission

/**
 Render a Starlark string list.

 @param values - raw values

 @returns Starlark list literal
 */
function stringList(values: readonly string[]): string {
  return `[${values.map((value) => JSON.stringify(value)).join(', ')}]`;
}

/**
 Rename a mise task name to a Pants target name.

 @param name - mise task name

 @returns Pants target name with dots for colons
 */
function targetName(name: string): string {
  return name.replaceAll(':', '.');
}

/**
 Turn a command name into a Pants target name that has no banned characters.

 @param binary - executable name from a command line

 @returns target name safe for a root target address
 */
function binaryTargetName(binary: string): string {
  return binary.replaceAll(/[^A-Za-z0-9_.-]/gu, '_');
}

/**
 Render the root BUILD file: workspace environment and system binaries.

 @param binaries - executable names tasks call

 @returns root BUILD text
 */
function renderRootBuild(binaries: readonly string[]): string {
  const sorted = [...new Set(binaries)].sort();
  const lines = [
    '# Generated by package/monorepo-task/pants-build/generate.ts; do not edit by hand.',
    '',
    'experimental_workspace_environment(name="workspace")',
    '',
  ];
  for (const binary of sorted) {
    lines.push(`system_binary(name=${JSON.stringify(binaryTargetName(binary))}, binary_name=${JSON.stringify(binary)})`);
  }
  lines.push('');
  return `${lines.join('\n')}`;
}

/**
 Render one package BUILD file.

 @param packagePath - package path relative to repository root
 @param tasks - resolved package tasks
 @param vars - root variables
 @param repoRoot - absolute repository root

 @returns package BUILD text
 */
function renderPackageBuild(
  packagePath: string,
  tasks: readonly TaskDefinition[],
  vars: TomlTable,
  repoRoot: string,
): { text: string; supported: number; unsupported: string[] } {
  const taskNames = tasks.map((task) => task.name);
  const packageAbsolute = resolve(repoRoot, packagePath);
  const monorepoRelative = relative(packageAbsolute, repoRoot) || '.';
  const plans = new Map<string, TaskPlan>();
  const unsupported: string[] = [];
  for (const task of tasks) {
    const plan = planTask(task, vars, taskNames);
    plans.set(task.name, plan);
    if (plan.kind === 'unsupported') {
      unsupported.push(`${task.name}: ${plan.reason ?? 'unknown'}`);
    }
  }
  const lines: string[] = [
    '# Generated by package/monorepo-task/pants-build/generate.ts; do not edit by hand.',
    '',
    'files(name="sources", sources=["**/*"])',
    '',
  ];
  const envVars = ['PATH', `MISE_MONOREPO_ROOT=${monorepoRelative}`, 'MISE_CONFIG_ROOT=.'];
  let supported = 0;

  for (const task of tasks) {
    const plan = plans.get(task.name)!;
    const target = targetName(task.name);
    if (plan.kind === 'unsupported') {
      lines.push(`# Unsupported task ${task.name}: ${plan.reason ?? 'unknown'}`);
      lines.push('');
      continue;
    }
    supported += 1;
    const merged = task.merged;
    const depends = Array.isArray(merged.depends)
      ? merged.depends.filter((value): value is string => typeof value === 'string')
      : [];

    const dependencyTargets = (taskDef: TaskDefinition): string[] => {
      const childMerged = taskDef.merged;
      const childDepends = Array.isArray(childMerged.depends)
        ? childMerged.depends.filter((value): value is string => typeof value === 'string')
        : [];
      return childDepends
        .filter((dep) => taskNames.includes(dep))
        .map((dep) => `:${targetName(dep)}`);
    };

    const emitNoop = (
      name: string,
      dependencies: readonly string[],
      withSources: boolean,
    ): void => {
      lines.push('adhoc_tool(');
      lines.push(`    name=${JSON.stringify(name)},`);
      lines.push('    runnable="//:node",');
      lines.push('    args=["-e", ""],');
      const deps = withSources ? [':sources', ...dependencies] : [...dependencies];
      if (deps.length > 0) {
        lines.push(`    execution_dependencies=${stringList(deps)},`);
      }
      lines.push('    workdir=".",');
      lines.push('    environment="workspace",');
      lines.push('    outputs_match_mode="allow_empty",');
      lines.push(`    extra_env_vars=${stringList(envVars)},`);
      lines.push('    timeout=900,');
      lines.push('    log_output=True,');
      lines.push(')');
      lines.push('');
    };

    const emitLeaf = (
      name: string,
      leafPlan: TaskPlan,
      dependencies: readonly string[],
    ): void => {
      lines.push('adhoc_tool(');
      lines.push(`    name=${JSON.stringify(name)},`);
      if (leafPlan.kind === 'node-inline') {
        lines.push('    runnable="//:node",');
        lines.push(`    args=${stringList(leafPlan.args ?? [])},`);
      }
      else {
        const argv = leafPlan.argv ?? [];
        const binary = argv[0];
        lines.push(`    runnable="//:${binaryTargetName(binary ?? '')}",`);
        lines.push(`    args=${stringList(argv.slice(1))},`);
      }
      const allDeps = [':sources', ...dependencies];
      lines.push(`    execution_dependencies=${stringList(allDeps)},`);
      lines.push('    workdir=".",');
      lines.push('    environment="workspace",');
      lines.push('    outputs_match_mode="allow_empty",');
      lines.push(`    extra_env_vars=${stringList(envVars)},`);
      lines.push('    timeout=900,');
      lines.push('    log_output=True,');
      lines.push(')');
      lines.push('');
    };

    if (plan.kind === 'fanout') {
      const deps = (plan.children ?? []).map((child) => `:${targetName(child)}`);
      emitNoop(target, deps, false);
      continue;
    }
    if (plan.kind === 'sequence') {
      let previous: string | null = null;
      (plan.steps ?? []).forEach((step, index) => {
        const stepTarget = `_${target}_step_${index}`;
        const stepTask = tasks.find((candidate) => candidate.name === step);
        const stepPlan = plans.get(step);
        if (stepTask !== undefined
          && stepPlan !== undefined
          && (stepPlan.kind === 'node-inline' || stepPlan.kind === 'argv')
        ) {
          const deps = dependencyTargets(stepTask);
          if (previous !== null) {
            deps.push(`:${previous}`);
          }
          emitLeaf(stepTarget, stepPlan, deps);
        }
        else {
          const deps = [` :${targetName(step)}`.trim()];
          if (previous !== null) {
            deps.push(`:${previous}`);
          }
          emitNoop(stepTarget, deps, false);
        }
        previous = stepTarget;
      });
      emitNoop(target, previous === null ? [] : [`:${previous}`], false);
      continue;
    }

    const deps: string[] = [];
    if (merged.depends !== undefined && !Array.isArray(merged.depends)) {
      unsupported.push(`${task.name}: depends shape`);
    }
    for (const dep of depends) {
      if (!taskNames.includes(dep)) {
        lines.push(`# Warning: ${task.name} depends on unknown task ${dep}`);
        continue;
      }
      deps.push(`:${targetName(dep)}`);
    }
    if (plan.kind === 'node-inline' || plan.kind === 'argv') {
      emitLeaf(target, plan, deps);
    }
  }
  return { text: `${lines.join('\n')}`, supported, unsupported };
}

//endregion BUILD emission

//region Report and CLI

/**
 List active package directories that have a `mise.toml`.

 @param repoRoot - repository root

 @returns package paths relative to repository root
 */
function activePackages(repoRoot: string): string[] {
  const out: string[] = [];
  const packageRoot = join(repoRoot, 'package');
  for (const category of readdirSync(packageRoot)) {
    const categoryPath = join(packageRoot, category);
    if (!statSync(categoryPath).isDirectory()) {
      continue;
    }
    for (const name of readdirSync(categoryPath)) {
      const packagePath = join(categoryPath, name);
      if (!statSync(packagePath).isDirectory()) {
        continue;
      }
      try {
        statSync(join(packagePath, 'mise.toml'));
      }
      catch {
        continue;
      }
      out.push(relative(repoRoot, packagePath));
    }
  }
  return out.sort();
}

/**
 Build the resolved task list for one config, including inherited root templates.

 @param config - decoded config table
 @param templates - root task templates
 @param vars - root vars
 * @param includeRootTasks - whether this config is the root config

 @returns resolved tasks
 */
function tasksOf(
  config: TomlTable,
  templates: TomlTable,
  vars: TomlTable,
  includeRootTasks: boolean,
): TaskDefinition[] {
  const rawTasks = (config.tasks ?? {}) as TomlTable;
  const definitions: TaskDefinition[] = [];
  for (const [name, raw] of Object.entries(rawTasks)) {
    if (name.startsWith('_') || typeof raw !== 'object' || raw === null) {
      continue;
    }
    definitions.push({
      name,
      raw: raw as TomlTable,
      merged: resolveTask(name, raw as TomlTable, templates, rawTasks),
    });
  }
  void vars;
  void includeRootTasks;
  return definitions;
}

/**
 Run the CLI.

 @returns exit status
 */
function main(): number {
  const repoRoot = resolve(import.meta.dirname, '..', '..', '..');
  const rootConfig = readToml(join(repoRoot, 'mise.toml'));
  const templates = (rootConfig.task_templates ?? {}) as TomlTable;
  const vars = (rootConfig.vars ?? {}) as TomlTable;
  const args = process.argv.slice(2);
  const packageIndex = args.indexOf('--package');
  const packagePath = packageIndex !== -1 ? args[packageIndex + 1] : null;
  const write = args.includes('--write');
  const report = args.includes('--report');
  const all = args.includes('--all');

  if (report) {
    const rootTasks = tasksOf(rootConfig, templates, vars, true);
    const packages = activePackages(repoRoot);
    let total = 0;
    let supported = 0;
    let full = 0;
    const reasons = new Map<string, number>();
    for (const path of packages) {
      const config = readToml(join(repoRoot, path, 'mise.toml'));
      const tasks = tasksOf(config, templates, vars, false);
      const taskNames = tasks.map((task) => task.name);
      for (const task of tasks) {
        total += 1;
        const plan = planTask(task, vars, taskNames);
        const taskReasons: string[] = [];
        if (plan.kind === 'unsupported') {
          taskReasons.push(plan.reason ?? 'unknown');
        }
        else {
          supported += 1;
        }
        const merged = task.merged;
        if (merged.env !== undefined) {
          taskReasons.push('env table not emitted');
        }
        if (merged.timeout !== undefined) {
          taskReasons.push('task timeout field not read');
        }
        if (merged.usage !== undefined) {
          taskReasons.push('usage arguments not forwarded');
        }
        if (task.name.startsWith('watch:') || (plan.argv ?? []).includes('--watch')) {
          taskReasons.push('watch needs long-running mode');
        }
        const depends = Array.isArray(merged.depends) ? merged.depends : [];
        for (const dep of depends) {
          if (typeof dep === 'string' && (dep.startsWith('//') || (dep.includes(':') && !taskNames.includes(dep)))) {
            taskReasons.push('dependency outside the package config');
            break;
          }
        }
        if (taskReasons.length === 0) {
          full += 1;
        }
        for (const reason of new Set(taskReasons)) {
          reasons.set(reason, (reasons.get(reason) ?? 0) + 1);
        }
      }
    }
    console.log(`package tasks emitted: ${supported}/${total}`);
    console.log(`package tasks with no listed restriction: ${full}/${total}`);
    for (const [reason, count] of [...reasons.entries()].sort((a, b) => b[1] - a[1])) {
      console.log(`  ${count} x ${reason}`);
    }
    console.log(`root tasks not generated: ${rootTasks.length}`);
    return 0;
  }

  if (all) {
    if (!write) {
      console.error('--all needs --write');
      return 2;
    }
    const packages = activePackages(repoRoot);
    const allBinaries = new Set<string>(['node']);
    let taskTotal = 0;
    let taskSupported = 0;
    for (const path of packages) {
      const config = readToml(join(repoRoot, path, 'mise.toml'));
      const tasks = tasksOf(config, templates, vars, false);
      const taskNames = tasks.map((task) => task.name);
      const rendered = renderPackageBuild(path, tasks, vars, repoRoot);
      writeFileSync(join(repoRoot, path, 'BUILD'), rendered.text);
      taskTotal += tasks.length;
      taskSupported += rendered.supported;
      for (const task of tasks) {
        const plan = planTask(task, vars, taskNames);
        if (plan.kind === 'argv') {
          allBinaries.add((plan.argv ?? [])[0] ?? '');
        }
      }
    }
    writeFileSync(join(repoRoot, 'BUILD'), renderRootBuild([...allBinaries]));
    console.log(`wrote ${packages.length} package BUILD files and BUILD (${taskSupported}/${taskTotal} tasks)`);
    return 0;
  }

  if (packagePath === null) {
    console.error('name --package <path>, --all --write, or --report');
    return 2;
  }
  const config = readToml(join(repoRoot, packagePath, 'mise.toml'));
  const tasks = tasksOf(config, templates, vars, false);
  const taskNames = tasks.map((task) => task.name);
  const rendered = renderPackageBuild(packagePath, tasks, vars, repoRoot);
  const binaries = new Set<string>(['node']);
  for (const task of tasks) {
    const plan = planTask(task, vars, taskNames);
    if (plan.kind === 'argv') {
      binaries.add((plan.argv ?? [])[0] ?? '');
    }
  }
  if (write) {
    writeFileSync(join(repoRoot, packagePath, 'BUILD'), rendered.text);
    writeFileSync(join(repoRoot, 'BUILD'), renderRootBuild([...binaries]));
    console.log(`wrote ${packagePath}/BUILD and BUILD (${rendered.supported}/${tasks.length} tasks)`);
    for (const line of rendered.unsupported) {
      console.log(`  unsupported ${line}`);
    }
  }
  else {
    console.log(rendered.text);
  }
  void dirname;
  return 0;
}

process.exitCode = main();

//endregion Report and CLI
