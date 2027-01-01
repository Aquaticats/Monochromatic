import type { GoldenScenario } from './golden-scenarios.ts';
import {
  campaignAdapter,
  scriptScenario,
} from './golden-scenario-builders.ts';

/**
 The made-up campaign flow scenarios: defaults, options, baseline answers and failures.

 @returns the scenarios

 @example
 ```ts
 campaignScenarios();
 ```
 */
export function campaignScenarios(): readonly GoldenScenario[] {
  return [
    scriptScenario({
      name: 'campaign-default',
      script: campaignAdapter,
      args: [],
    }),
    scriptScenario({
      name: 'campaign-options',
      script: campaignAdapter,
      args: [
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
      ],
    }),
    scriptScenario({
      name: 'campaign-project-config',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { MADE_UP_PROJECT_CONFIG: '1', },
    }),
    scriptScenario({
      name: 'campaign-baseline-skip',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { MADE_UP_BASELINE_SKIP: 'made_up::tests::skip', },
    }),
    scriptScenario({
      name: 'campaign-baseline-proof',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { MADE_UP_PROOF: 'made-up proof in MADE_UP_PROOF', },
    }),
    scriptScenario({
      name: 'campaign-reject-baseline-skip',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { MADE_UP_BASELINE_SKIP: 'Bad', },
    }),
    scriptScenario({
      name: 'campaign-fail-inspect-image',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { FAKE_FAIL: 'inspect-image', },
    }),
    scriptScenario({
      name: 'campaign-fail-short-image-id',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { FAKE_FAIL: 'short-image-id', },
    }),
    scriptScenario({
      name: 'campaign-fail-build',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { FAKE_FAIL: 'build', },
    }),
    scriptScenario({
      name: 'campaign-fail-short-campaign-id',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { FAKE_FAIL: 'short-campaign-id', },
    }),
    scriptScenario({
      name: 'campaign-fail-short-container-id',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { FAKE_FAIL: 'short-container-id', },
    }),
    scriptScenario({
      name: 'campaign-fail-wrong-command',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { FAKE_FAIL: 'wrong-command', },
    }),
    scriptScenario({
      name: 'campaign-fail-start',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { FAKE_FAIL: 'start', },
    }),
    scriptScenario({
      name: 'campaign-fail-orphan-removal',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a.rs',
      ],
      environment: { FAKE_FAIL: 'rm', },
    }),
  ];
}
