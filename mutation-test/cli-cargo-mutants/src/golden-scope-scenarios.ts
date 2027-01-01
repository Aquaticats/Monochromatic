import type { GoldenScenario } from './golden-scenarios.ts';
import {
  imageAdapter,
  scopeAdapter,
  scriptScenario,
  taskScenario,
} from './golden-scenario-builders.ts';

/**
 The made-up scope, image build and task scenarios.

 @returns the scenarios

 @example
 ```ts
 scopeScenarios();
 ```
 */
export function scopeScenarios(): readonly GoldenScenario[] {
  return [
    scriptScenario({
      name: 'scope-campaign',
      script: scopeAdapter,
      args: ['--alpha',],
    }),
    scriptScenario({
      name: 'scope-shard',
      script: scopeAdapter,
      args: [
        '--alpha',
        '--shard',
        '1/3',
      ],
    }),
    scriptScenario({
      name: 'scope-reject-shard',
      script: scopeAdapter,
      args: [
        '--alpha',
        '--shard',
        '3/3',
      ],
    }),
    scriptScenario({
      name: 'scope-mutant-regex',
      script: scopeAdapter,
      args: [
        '--beta',
        '--re',
        'Foo::bar',
      ],
    }),
    scriptScenario({
      name: 'scope-reject-mutant-regex',
      script: scopeAdapter,
      args: [
        '--beta',
        '--re',
        '',
      ],
    }),
    scriptScenario({
      name: 'scope-list',
      script: scopeAdapter,
      args: [
        '--list',
        '--alpha',
      ],
    }),
    scriptScenario({
      name: 'scope-coverage',
      script: scopeAdapter,
      args: ['--coverage',],
    }),
    scriptScenario({
      name: 'image-build',
      script: imageAdapter,
      args: [
        '--memory',
        '4g',
        '--cpus',
        '3',
      ],
    }),
    scriptScenario({
      name: 'image-reject-pids',
      script: imageAdapter,
      args: [
        '--pids-limit',
        '64',
      ],
    }),
    taskScenario({
      name: 'task-inline-list',
      task: 'made-up.list',
    }),
    taskScenario({
      name: 'task-after-report',
      task: 'made-up.campaign',
      environment: { MADE_UP_AFTER_REPORT: '1', },
    }),
  ];
}
