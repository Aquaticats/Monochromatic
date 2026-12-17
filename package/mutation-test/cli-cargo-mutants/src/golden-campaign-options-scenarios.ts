import type { GoldenScenario } from './golden-scenarios.ts';
import {
  campaignAdapter,
  scriptScenario,
} from './golden-scenario-builders.ts';

/**
 The made-up campaign passes and refusal scenarios.

 @returns the scenarios

 @example
 ```ts
 campaignOptionsScenarios();
 ```
 */
export function campaignOptionsScenarios(): readonly GoldenScenario[] {
  return [
    scriptScenario({
      name: 'campaign-two-pass',
      script: campaignAdapter,
      args: [
        '--passes',
        '2',
        '--file',
        'made-up/a.rs',
      ],
      environment: {
        MADE_UP_PROOF: 'made-up proof in MADE_UP_PROOF',
        FAKE_MUTANTS: 'm1,m2',
        FAKE_PASS_ONE_MISSED: 'm2',
      },
    }),
    scriptScenario({
      name: 'campaign-two-pass-without-proof',
      script: campaignAdapter,
      args: [
        '--passes',
        '2',
        '--file',
        'made-up/a.rs',
      ],
    }),
    scriptScenario({
      name: 'campaign-one-pass',
      script: campaignAdapter,
      args: [
        '--passes',
        '1',
        '--file',
        'made-up/a.rs',
      ],
    }),
    scriptScenario({
      name: 'campaign-reject-timeout',
      script: campaignAdapter,
      args: [
        '--timeout',
        '1.5',
      ],
    }),
    scriptScenario({
      name: 'campaign-reject-examine',
      script: campaignAdapter,
      args: [
        '--examine',
        'a;b',
      ],
    }),
    scriptScenario({
      name: 'campaign-reject-file-outside',
      script: campaignAdapter,
      args: [
        '--file',
        'other/x.rs',
      ],
    }),
    scriptScenario({
      name: 'campaign-reject-file-space',
      script: campaignAdapter,
      args: [
        '--file',
        'made-up/a b.rs',
      ],
    }),
    scriptScenario({
      name: 'campaign-reject-file-missing',
      script: campaignAdapter,
      args: ['--file',],
    }),
    scriptScenario({
      name: 'campaign-reject-unknown-option',
      script: campaignAdapter,
      args: [
        '--bogus',
        '1',
      ],
    }),
    scriptScenario({
      name: 'campaign-reject-memory',
      script: campaignAdapter,
      args: [
        '--memory',
        '2x',
      ],
    }),
    scriptScenario({
      name: 'campaign-reject-cpus',
      script: campaignAdapter,
      args: [
        '--cpus',
        '0',
      ],
    }),
    scriptScenario({
      name: 'campaign-reject-pids',
      script: campaignAdapter,
      args: [
        '--pids-limit',
        '0',
      ],
    }),
    scriptScenario({
      name: 'campaign-reject-passes-value',
      script: campaignAdapter,
      args: [
        '--passes',
        '3',
      ],
    }),
  ];
}
