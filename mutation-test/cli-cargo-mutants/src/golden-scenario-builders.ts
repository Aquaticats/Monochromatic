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

 @example
 ```ts
 fixture('bin/made-up-campaign-adapter.ts');
 ```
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
export const campaignAdapter: string = fixture('bin/made-up-campaign-adapter.ts');

/**
 Script path of the made-up scope adapter.
 */
export const scopeAdapter: string = fixture('bin/made-up-scope-adapter.ts');

/**
 Script path of the made-up image build adapter.
 */
export const imageAdapter: string = fixture('bin/made-up-image-build-adapter.ts');

/**
 Path of the made-up task definitions.
 */
export const taskDefinitions: string = fixture('made-up-tasks.BUILD');

/**
 Build one script scenario with the made-up image tag merged into its environment.

 @param name - scenario name

 @param script - adapter script path

 @param args - script arguments

 @param environment - extra environment, if any

 @returns the scenario

 @example
 ```ts
 scriptScenario({ name: 'campaign-default', script: campaignAdapter, args: [], environment: {} });
 ```
 */
export function scriptScenario({
  name,
  script,
  args,
  environment = {},
}: {
  readonly name: string;
  readonly script: string;
  readonly args: readonly string[];
  readonly environment?: Readonly<Record<string, string>>;
}): GoldenScenario {
  return {
    kind: 'script',
    name,
    script,
    args,
    environment: {
      ...imageTag,
      ...environment,
    },
  };
}

/**
 Build one task scenario.

 @param name - scenario name

 @param task - task name

 @param environment - extra environment, if any

 @returns the scenario

 @example
 ```ts
 taskScenario({ name: 'task-inline-list', task: 'made-up.list', environment: {} });
 ```
 */
export function taskScenario({
  name,
  task,
  environment = {},
}: {
  readonly name: string;
  readonly task: string;
  readonly environment?: Readonly<Record<string, string>>;
}): GoldenScenario {
  return {
    kind: 'task',
    name,
    script: taskDefinitions,
    args: [task,],
    environment: {
      ...imageTag,
      ...environment,
    },
  };
}
