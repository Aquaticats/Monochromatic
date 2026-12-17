import { resolve } from 'node:path';

import type { GoldenScenario } from './golden-scenarios.ts';

/**
 Image tag every made-up scenario gives its test and mutation images.
 */
const imageTag = { MADE_UP_IMAGE_TAG: 'golden', } as const;

/**
 Absolute path of a made-up fixture file.

 @param relative - path below `src/golden/fixtures`

 @returns the absolute path
 */
function fixture(relative: string): string {
  return resolve(
    import.meta.dirname,
    'golden',
    'fixtures',
    relative,
  );
}

/**
 Script path of the made-up campaign adapter.
 */
const campaignAdapter = fixture('bin/made-up-campaign-adapter.ts');

/**
 Script path of the made-up scope adapter.
 */
const scopeAdapter = fixture('bin/made-up-scope-adapter.ts');

/**
 Script path of the made-up image build adapter.
 */
const imageAdapter = fixture('bin/made-up-image-build-adapter.ts');

/**
 Path of the made-up task definitions.
 */
const taskDefinitions = fixture('made-up-tasks.toml');

/**
 Build one script scenario.

 @param name - scenario name

 @param script - adapter script path

 @param args - script arguments

 @param environment - extra environment, if any

 @returns the scenario
 */
function script(
  name: string,
  scriptPath: string,
  args: readonly string[],
  environment: Readonly<Record<string, string>> = {},
): GoldenScenario {
  return {
    kind: 'script',
    name,
    script: scriptPath,
    args,
    environment: { ...imageTag, ...environment, },
  };
}

/**
 Build one scenario of the made-up campaign adapter.

 @param name - scenario name

 @param args - script arguments

 @param environment - extra environment, if any

 @returns the scenario
 */
function campaign(
  name: string,
  args: readonly string[],
  environment: Readonly<Record<string, string>> = {},
): GoldenScenario {
  return script(
    name,
    campaignAdapter,
    args,
    environment,
  );
}

/**
 Build one scenario of the made-up scope adapter.

 @param name - scenario name

 @param args - script arguments

 @returns the scenario
 */
function scope(name: string, args: readonly string[]): GoldenScenario {
  return script(
    name,
    scopeAdapter,
    args,
  );
}

/**
 Build one scenario of the made-up image build adapter.

 @param name - scenario name

 @param args - script arguments

 @returns the scenario
 */
function image(name: string, args: readonly string[]): GoldenScenario {
  return script(
    name,
    imageAdapter,
    args,
  );
}

/**
 Build one task scenario.

 @param name - scenario name

 @param task - task name

 @param environment - extra environment, if any

 @returns the scenario
 */
function task(
  name: string,
  taskName: string,
  environment: Readonly<Record<string, string>> = {},
): GoldenScenario {
  return {
    kind: 'task',
    name,
    script: taskDefinitions,
    args: [taskName,],
    environment: { ...imageTag, ...environment, },
  };
}

/**
 Every pinned made-up scenario.

 @returns the scenarios, campaign behaviors first

 @example
 ```ts
 madeUpScenarios();
 ```
 */
export function madeUpScenarios(): readonly GoldenScenario[] {
  return [
    campaign('campaign-default', [],),
    campaign('campaign-options', [
      '--file',
      'made-up/a.rs',
      '--file',
      'made-up/b_*.rs',
      '--timeout',
      '60',
      '--build-timeout',
      '600',
      '--examine',
      'replace foo|bar::baz',
      '--memory',
      '4g',
      '--cpus',
      '3',
      '--pids-limit',
      '64',
    ],),
    campaign('campaign-project-config', ['--file', 'made-up/a.rs',], { MADE_UP_PROJECT_CONFIG: '1', },),
    campaign('campaign-baseline-skip', ['--file', 'made-up/a.rs',], { MADE_UP_BASELINE_SKIP: 'made_up::tests::skip', },),
    campaign('campaign-baseline-proof', ['--file', 'made-up/a.rs',], { MADE_UP_PROOF: 'made-up proof in MADE_UP_PROOF', },),
    campaign('campaign-reject-baseline-skip', ['--file', 'made-up/a.rs',], { MADE_UP_BASELINE_SKIP: 'Bad', },),
    ...([
      ['inspect-image', 'inspect-image'],
      ['short-image-id', 'short-image-id'],
      ['build', 'build'],
      ['short-campaign-id', 'short-campaign-id'],
      ['short-container-id', 'short-container-id'],
      ['wrong-command', 'wrong-command'],
      ['start', 'start'],
      ['orphan-removal', 'rm'],
    ] as const).map(function campaignFailure([name, failure]) {
      return campaign(`campaign-fail-${name}`, ['--file', 'made-up/a.rs',], { FAKE_FAIL: failure, },);
    }),
    campaign('campaign-two-pass', ['--passes', '2', '--file', 'made-up/a.rs',], {
      MADE_UP_PROOF: 'made-up proof in MADE_UP_PROOF',
      FAKE_MUTANTS: 'm1,m2',
      FAKE_PASS_ONE_MISSED: 'm2',
    },),
    campaign('campaign-two-pass-without-proof', ['--passes', '2', '--file', 'made-up/a.rs',],),
    campaign('campaign-one-pass', ['--passes', '1', '--file', 'made-up/a.rs',],),
    campaign('campaign-reject-timeout', ['--timeout', '1.5',],),
    campaign('campaign-reject-examine', ['--examine', 'a;b',],),
    campaign('campaign-reject-file-outside', ['--file', 'other/x.rs',],),
    campaign('campaign-reject-file-space', ['--file', 'made-up/a b.rs',],),
    campaign('campaign-reject-file-missing', ['--file',],),
    campaign('campaign-reject-unknown-option', ['--bogus', '1',],),
    campaign('campaign-reject-memory', ['--memory', '2x',],),
    campaign('campaign-reject-cpus', ['--cpus', '0',],),
    campaign('campaign-reject-pids', ['--pids-limit', '0',],),
    campaign('campaign-reject-passes-value', ['--passes', '3',],),
    scope('scope-campaign', ['--alpha',],),
    scope('scope-shard', ['--alpha', '--shard', '1/3',],),
    scope('scope-reject-shard', ['--alpha', '--shard', '3/3',],),
    scope('scope-mutant-regex', ['--beta', '--re', 'Foo::bar',],),
    scope('scope-reject-mutant-regex', ['--beta', '--re', '',],),
    scope('scope-list', ['--list', '--alpha',],),
    scope('scope-coverage', ['--coverage',],),
    image('image-build', ['--memory', '4g', '--cpus', '3',],),
    image('image-reject-pids', ['--pids-limit', '64',],),
    task('task-inline-list', 'made-up:list',),
    task('task-after-report', 'made-up:campaign', { MADE_UP_AFTER_REPORT: '1', },),
  ];
}
