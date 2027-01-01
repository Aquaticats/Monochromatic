#!/usr/bin/env node
/**
 Made-up campaign adapter for golden scenarios.

 Holds a few made-up scopes and option answers and calls this package's campaign builders and runner; it is not a
 copy of a product package.
 */
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  baselineSkipArguments,
  campaignCommand,
  CargoMutantsToolingError,
  parseContainerLimitOptions,
  parseFileScopes,
  parseTimeoutAndExamine,
  runCampaign,
  selectTestsArguments,
} from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

/**
 Report directory inside the made-up container.
 */
const containerReport = '/made-up/report';

/**
 Directory that keeps the evidence of every made-up campaign.
 */
const evidenceRoot = join(process.cwd(), 'target', 'verification');

/**
 Scratch directory of the made-up campaign.
 */
const scratchBase = join(process.cwd(), 'made-up-scratch');

/**
 Image tag of the made-up test and mutation images.
 */
const imageTag = process.env.MADE_UP_IMAGE_TAG ?? 'development';

/**
 Timeout rules the made-up adapter passes to the shared option parser.
 */
const timeoutRules = {
  defaultTimeoutSeconds: 120,
  maximumTimeoutSeconds: 3_600,
  acceptPasses: true,
} as const;

/**
 Scope rules the made-up adapter passes to the shared file-scope parser.
 */
const scopeRules = {
  prefix: 'made-up/',
  suffix: '.rs',
} as const;

/**
 Read one field from a JSON value, or undefined when it is not an object with that field.

 @param value - parsed JSON value

 @param key - field to read

 @returns the field value, or undefined

 @example
 ```ts
 fieldOf({ caught: 5 }, 'caught');
 ```
 */
function fieldOf(value: unknown, key: string): unknown {
  return (typeof value === 'object') && (value !== null) && (key in value)
    ? (value as Record<string, unknown>)[key]
    : undefined;
}

/**
 Limits and the remaining campaign arguments of this invocation.
 */
const {
  limits,
  rest,
} = parseContainerLimitOptions({
  options: process.argv.slice(2),
  acceptPidsLimit: true,
});

/**
 Test and build timeouts, mutant-name patterns, made-up passes and the remaining scope arguments.
 */
const {
  timeoutSeconds,
  buildTimeoutSeconds,
  examine,
  scopeOptions,
  passes = 1,
} = parseTimeoutAndExamine({
  options: rest,
  rules: timeoutRules,
});

/**
 Validated made-up file scopes.
 */
const scopes = parseFileScopes({
  options: scopeOptions,
  rules: scopeRules,
});

/**
 Named test path to skip, when the fixture environment names one.
 */
const skip = process.env.MADE_UP_BASELINE_SKIP;

/**
 Baseline-proof answer, when the fixture environment supplies one.
 */
const proof = process.env.MADE_UP_PROOF;

/**
 Made-up control groups the disk weight is read from, when the fixture environment names them.
 */
const controlGroups = process.env.MADE_UP_CONTROL_GROUPS;

/**
 The made-up campaign command.
 */
const command = campaignCommand({
  outputDirectory: containerReport,
  timeoutSeconds,
  buildTimeoutSeconds,
  additionalExclusions: [],
  useProjectConfig: process.env.MADE_UP_PROJECT_CONFIG === '1',
  tail: [
    '--cargo-arg=--features',
    '--cargo-arg=made-up-feature',
    ...examine.flatMap(function examineArguments(pattern) {
      return [
        '--re',
        pattern
      ];
    }),
    ...scopes.flatMap(function scopeArguments(scope) {
      return [
        '--file',
        scope
      ];
    }),
    ...baselineSkipArguments({
      variable: 'MADE_UP_BASELINE_SKIP',
      ...(skip === undefined ? {} : { value: skip }),
    }),
  ],
});

/**
 Pass 1 of a two-pass made-up campaign, absent for one pass.
 */
const passOne = passes === 2
  ? {
    command: selectTestsArguments({
      command,
      filterset: 'kind(lib) & test(/^made_up::/)',
    }),
  }
  : undefined;

await runCampaign({
  testImage: `localhost/made-up-test:${imageTag}`,
  mutationImage: `localhost/made-up-mutation:${imageTag}`,
  testImageHint: '; run made-up:test first',
  scratchBase,
  contextPrefix: 'made-up-context-',
  evidenceRoot,
  evidencePrefix: 'made-up-mutation-',
  limits,
  ...(controlGroups === undefined ? {} : {
    diskWeight: {
      controlGroupRoot: controlGroups,
      rootful: true,
    },
  }),
  containerReport,
  command,
  ...(passOne === undefined ? {} : { passOne }),
  baselineProof: async function madeUpProof() {
    return proof === undefined ? [] : [proof];
  },
  manifest: function madeUpManifest({
    baseImage,
    campaignImage,
    toolSha256,
    container,
    command: containerCommand,
    baselineProof,
    pass,
  }) {
    return {
      baseImage,
      campaignImage,
      toolSha256,
      container,
      command: containerCommand,
      scopes,
      limits: {
        memory: limits.memory,
        cpus: limits.cpus,
        pids: limits.pidsLimit,
        buildTimeoutSeconds,
        testTimeoutSeconds: timeoutSeconds,
      },
      ...(baselineProof === undefined ? {} : { baselineProof }),
      ...(pass === undefined ? {} : { pass }),
    };
  },
  ...(process.env.MADE_UP_AFTER_REPORT === '1'
    ? {
      afterReport: async function checkMadeUpOutcomes(evidence: string): Promise<void> {
        /**
         Counts of the finished campaign.
         */
        const outcomes: unknown = JSON.parse(await readFile(
          join(
            evidence,
            'mutants.out',
            'outcomes.json',
          ),
          'utf8',
        ));
        if (fieldOf(outcomes, 'total_mutants') !== 0)
          throw new CargoMutantsToolingError(`Expected an empty made-up report; inspect ${evidence}`);
        console.log(`After report: ${evidence}`);
      },
    }
    : {}),
});
