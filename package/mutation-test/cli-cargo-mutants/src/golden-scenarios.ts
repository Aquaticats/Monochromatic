import {
  mkdir,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import {
  createFakePodman,
  type FakePodman,
} from './fake-podman-fixture.ts';
import {
  type ArgumentSet,
  scannerArgumentSets,
} from './golden-argument-sets.ts';
import {
  coreCampaignSets,
  coreEnvironment,
  coreImageSets,
} from './golden-core-sets.ts';
import {
  linterArgumentSets,
  linterEnvironment,
} from './golden-linter-sets.ts';
import {
  nativeGateScenarios,
  nativePassScenarios,
} from './golden-native-gate-sets.ts';
import {
  nativeArgumentSets,
  nativeEnvironment,
} from './golden-native-sets.ts';
import {
  type GoldenOutcome,
  normalizeRun,
  pathReplacements,
} from './golden-normalize.ts';
import { taskSource } from './golden-task-source.ts';
import {
  runInlineSource,
  runScript,
  runShellCommand,
  type ScriptRun,
} from './run-fixture-program.ts';

/**
 One run of a frozen fixture copy of a product's mutation script whose observable behavior is pinned.
 */
export type GoldenScenario = {
  readonly name: string;
  /**
   How the behavior is reached: a Node script, or a mise task, run as the task's `shell` setting says (TypeScript
   source or a shell command).
   */
  readonly kind: 'script' | 'task';
  /**
   Script path for `script`, mise file path for a task.
   */
  readonly script: string;
  /**
   Arguments of the script; the task name for a task.
   */
  readonly args: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
  /**
   Files placed in the working directory before the run, by path below it; absent for none.
   */
  readonly files?: Readonly<Record<string, string>>;
};

/**
 Absolute path of a file in this package's frozen fixture copies of the product adapters.

 @param relative - path below `src/golden/fixtures`

 @returns the absolute path

 @example
 ```ts
 fixtureFile('git-policy/cli/bin/mutate-native-container.ts');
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
 Build the script scenarios of one product.

 @param product - name prefix of the scenarios
 
 @param script - path of the product script
 
 @param base - environment every scenario of the product has
 
 @param sets - the option spreads
 
 @returns one scenario per spread
 
 @example
 ```ts
 scriptScenarios({ product: 'linter', script, base: {}, sets: linterArgumentSets });
 ```
 */
function scriptScenarios({
  product,
  script,
  base,
  sets,
}: {
  readonly product: string;
  readonly script: string;
  readonly base: Readonly<Record<string, string>>;
  readonly sets: readonly ArgumentSet[];
}): readonly GoldenScenario[] {
  return sets.map(function scenarioOf([name, args, environment]) {
    return {
      kind: 'script' as const,
      name: `${product}-${name}`,
      script,
      args,
      environment: {
        ...base,
        ...environment,
      },
    };
  });
}

/**
 Every pinned scenario of the products whose campaign scripts are shared.

 @returns the scenarios, native wrapper first
 
 @example
 ```ts
 goldenScenarios();
 ```
 */
export function goldenScenarios(): readonly GoldenScenario[] {
  return [
    ...scriptScenarios({
      product: 'git-policy',
      script: fixtureFile('git-policy/cli/bin/mutate-native-container.ts'),
      base: nativeEnvironment,
      sets: nativeArgumentSets,
    }),
    ...[
      ...nativeGateScenarios,
      ...nativePassScenarios
    ].map(function filesScenario({
      name,
      args,
      files,
      environment,
    }) {
      return {
        kind: 'script' as const,
        name: `git-policy-${name}`,
        script: fixtureFile('git-policy/cli/bin/mutate-native-container.ts'),
        args,
        environment: {
          ...nativeEnvironment,
          ...environment,
        },
        files,
      };
    }),
    ...scriptScenarios({
      product: 'linter',
      script: fixtureFile('linter/monochromatic-lint/bin/mutate-container.ts'),
      base: linterEnvironment,
      sets: linterArgumentSets,
    }),
    {
      kind: 'task',
      name: 'linter-inline-processors-campaign',
      script: fixtureFile('linter/monochromatic-lint/mise.toml'),
      args: ['mutation:processors'],
      environment: {
        ...linterEnvironment,
        FAKE_OUTCOMES: '1',
      },
    },
    {
      kind: 'task',
      name: 'linter-list-processors-task',
      script: fixtureFile('linter/monochromatic-lint/mise.toml'),
      args: ['mutation:list:processors'],
      environment: {},
    },
    ...scriptScenarios({
      product: 'core-campaign',
      script: fixtureFile('forbidden-strings/core/bin/mutate-container.ts'),
      base: coreEnvironment,
      sets: coreCampaignSets,
    }),
    ...scriptScenarios({
      product: 'core-image',
      script: fixtureFile('forbidden-strings/core/bin/build-test-image.ts'),
      base: coreEnvironment,
      sets: coreImageSets,
    }),
    ...scriptScenarios({
      product: 'scanner',
      script: fixtureFile('forbidden-strings/cli/bin/mutate-container.ts'),
      base: {},
      sets: scannerArgumentSets,
    }),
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
   Package directory that holds the mise file.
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
    miseFile: scenario.script,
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
   Files to place, by path below the working directory.
   */
  const files = scenario.files ?? {};
  await Promise.all(Object.keys(files)
    .map(async function placeFile(relative) {
      /**
       Absolute path of the file in the fixture's working directory.
       */
      const file = join(
        fake.workingDirectory,
        relative,
      );
      await mkdir(
        dirname(file),
        { recursive: true },
      );
      await writeFile(
        file,
        files[relative] ?? '',
      );
    }));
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
