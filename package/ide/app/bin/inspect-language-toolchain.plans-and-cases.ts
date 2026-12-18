// plans and cases for inspect-language-toolchain.
import { offsetOf } from './inspect-language-toolchain.fixture-writers.ts';
import {
  notes,
  script
} from './inspect-language-toolchain.fixture-texts.ts';
import {
  withToolchain,
  sessionPath,
  broken,
  uninstalled,
  outside,
  hung
} from './inspect-language-toolchain.fixtures-and-toolchains.ts';
/**
 The PlanStep type.
 */
type PlanStep = {
  readonly label: string;
  readonly do: string;
  readonly [field: string]: unknown;
};
/**
 The plan function.

 @returns The plan result.
 */
function plan({
  root,
  steps
}: {
  readonly root: string;
  readonly steps: readonly PlanStep[]
}): {
  readonly project: string;
  readonly steps: readonly PlanStep[]
} { return {
  project: root,
  steps
}; }
/**
 The bashHover function.

 @param at - The at argument.

 @returns The bashHover result.
 */
function bashHover(at: number): PlanStep {
  return {
    label: 'hover',
    do: 'request',
    kind: 'hover',
    at,
    until: 'hover',
    seconds: 60
  };
}
/**
 The LookupCase type.
 */
type LookupCase = {
  readonly name: string;
  readonly root: string;
  readonly path: string;
  readonly plan: {
    readonly project: string;
    readonly steps: readonly PlanStep[]
  };
};
/**
 The cases value.
 */
export const cases: LookupCase[] = [
  {
    name: 'toolchain-project-node-server',
    root: withToolchain,
    path: sessionPath,
    plan: plan({
      root: withToolchain,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'run.sh'
        },
        {
          label: 'ready',
          do: 'ready',
          seconds: 60
        },
        bashHover(offsetOf({
          text: script,
          needle: 'greet "world"',
          within: 1
        })),
        {
          label: 'diagnostics',
          do: 'diagnostics',
          minimum: 0,
          maximum: 0,
          seconds: 2
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'toolchain-project-binary-server',
    root: withToolchain,
    path: sessionPath,
    plan: plan({
      root: withToolchain,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'data.toml'
        },
        {
          label: 'ready',
          do: 'ready',
          seconds: 60
        },
        {
          label: 'diagnostics',
          do: 'diagnostics',
          minimum: 0,
          maximum: 0,
          seconds: 2
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'toolchain-project-markdown-server',
    root: withToolchain,
    path: sessionPath,
    plan: plan({
      root: withToolchain,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'notes.md'
        },
        {
          label: 'ready',
          do: 'ready',
          seconds: 60
        },
        {
          label: 'hover',
          do: 'request',
          kind: 'hover',
          at: offsetOf({
            text: notes,
            needle: '[[other]]',
            within: 3
          }),
          until: 'hover',
          seconds: 60
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'broken-project',
    root: broken,
    path: sessionPath,
    plan: plan({
      root: broken,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'run.sh'
        },
        {
          label: 'sleep',
          do: 'sleep',
          milliseconds: 1_500
        },
        {
          label: 'notice',
          do: 'diagnostics',
          minimum: 1,
          maximum: 100,
          seconds: 30
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'uninstalled-project',
    root: uninstalled,
    path: sessionPath,
    plan: plan({
      root: uninstalled,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'run.sh'
        },
        {
          label: 'sleep',
          do: 'sleep',
          milliseconds: 1_500
        },
        {
          label: 'notice',
          do: 'diagnostics',
          minimum: 1,
          maximum: 100,
          seconds: 30
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'folder-without-toolchain',
    root: outside,
    path: sessionPath,
    plan: plan({
      root: outside,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'a.lua'
        },
        {
          label: 'sleep',
          do: 'sleep',
          milliseconds: 1_500
        },
        {
          label: 'notice',
          do: 'diagnostics',
          minimum: 1,
          maximum: 100,
          seconds: 30
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
  {
    name: 'hung-lookup-program',
    root: hung,
    path: sessionPath,
    plan: plan({
      root: hung,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'run.sh'
        },
        {
          label: 'sleep',
          do: 'sleep',
          milliseconds: 1_500
        },
        {
          label: 'notice',
          do: 'diagnostics',
          minimum: 1,
          maximum: 100,
          seconds: 60
        },
        {
          label: 'close',
          do: 'close'
        },
      ]
    }),
  },
];
