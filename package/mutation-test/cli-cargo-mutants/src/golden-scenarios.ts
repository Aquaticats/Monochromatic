import {
  mkdir,
  symlink,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  createFakePodman,
  type FakePodman,
} from './fake-podman-fixture.ts';
import {
  type GoldenOutcome,
  normalizeRun,
  pathReplacements,
} from './golden-normalize.ts';
import { campaignScenarios } from './golden-campaign-scenarios.ts';
import { campaignOptionsScenarios } from './golden-campaign-options-scenarios.ts';
import { scopeScenarios } from './golden-scope-scenarios.ts';
import { taskSource } from './golden-task-source.ts';
import {
  runInlineSource,
  runScript,
  runShellCommand,
  type ScriptRun,
} from './run-fixture-program.ts';

/**
 One run of a made-up adapter whose observable behavior is pinned.
 */
export type GoldenScenario = {
  readonly name: string;
  /**
   How the behavior is reached: a Node script, or a Pants task, run as the target's runnable and args say
   (TypeScript source or a shell command).
   */
  readonly kind: 'script' | 'task';
  /**
   Script path for `script`, task file path for a task.
   */
  readonly script: string;
  /**
   Arguments of the script; the task name for a task.
   */
  readonly args: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
};

/**
 Absolute path of a file in this package's made-up golden adapters.

 @param relative - path below `src/golden/fixtures`

 @returns the absolute path

 @example
 ```ts
 fixtureFile('bin/made-up-campaign-adapter.ts');
 ```
 */
function fixtureFile(relative: string): string {
  return resolve(
    import.meta.dirname,
    'golden',
    'fixtures',
    relative,
  );
}

/**
 Every pinned made-up scenario.

 @returns the scenarios, campaign behaviors first

 @example
 ```ts
 goldenScenarios();
 ```
 */
export function goldenScenarios(): readonly GoldenScenario[] {
  return [
    ...campaignScenarios(),
    ...campaignOptionsScenarios(),
    ...scopeScenarios(),
  ];
}

/**
 Start a scenario by the means its kind names.

 @param fake - fixture

 @param scenario - the scenario

 @returns what it did

 @example
 ```ts
 await runKind({ fake, scenario });
 ```
 */
async function runKind({
  fake,
  scenario,
}: {
  readonly fake: FakePodman;
  readonly scenario: GoldenScenario;
}): Promise<ScriptRun> {
  if (scenario.kind === 'script')
    return runScript({
      fake,
      script: scenario.script,
      args: scenario.args,
      extraEnvironment: scenario.environment,
    });
  /**
   Directory that holds the made-up task file.
   */
  const packageDirectory = resolve(
    scenario.script,
    '..',
  );
  /**
   The task's run text and how the task runs it.
   */
  const {
    source,
    inline
  } = await taskSource({
    taskFile: scenario.script,
    task: scenario.args[0] ?? '',
  });
  if (!inline)
    return runShellCommand({
      fake,
      command: source.replace(
        'node bin/',
        `node ${packageDirectory}/bin/`,
      ),
      workingDirectory: fake.workingDirectory,
      extraEnvironment: scenario.environment,
    });
  /**
   The task source imports this package by its workspace name, which its fixture directory has no node_modules link
   for; link this package under that name in a fixture-local node_modules directory.
   */
  const taskModules = join(
    fake.directory,
    'task-node-modules',
  );
  await mkdir(
    join(
      taskModules,
      '@monochromatic-dev',
    ),
    { recursive: true },
  );
  await symlink(
    resolve(
      import.meta.dirname,
      '..',
    ),
    join(
      taskModules,
      '@monochromatic-dev',
      'mutation-test-cli-cargo-mutants',
    ),
  );
  await symlink(
    taskModules,
    join(
      fake.workingDirectory,
      'node_modules',
    ),
  );
  return runInlineSource({
    fake,
    source,
    extraEnvironment: scenario.environment,
  });
}

/**
 Run one scenario in a fresh fixture and return its normalized outcome.

 @param scenario - the scenario

 @returns the normalized outcome

 @example
 ```ts
 await runScenario(goldenScenarios()[0]);
 ```
 */
export async function runScenario(scenario: GoldenScenario): Promise<GoldenOutcome> {
  /**
   Stand-in programs of this scenario, removed when the function ends.
   */
  await using fake = await createFakePodman();
  /**
   What the program did.
   */
  const run = await runKind({
    fake,
    scenario,
  });
  return normalizeRun({
    run,
    replacements: await pathReplacements(fake),
  });
}
