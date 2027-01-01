#!/usr/bin/env node
/**
 Made-up scope adapter for golden scenarios.

 Holds two made-up scopes and calls this package's scope tools and campaign runner; it is not a copy of a product
 package.
 */
import { join } from 'node:path';

import {
  campaignCommand,
  CargoMutantsToolingError,
  checkScopeCoverage,
  type ContainerLimits,
  defaultBuildTimeoutSeconds,
  listMutants,
  parseContainerLimitOptions,
  runCampaign,
  takeMutantRegex,
  takeShard,
} from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

/**
 One made-up scope: which mutants it selects, how it runs them and its own test timeout.
 */
type MadeUpScope = {
  readonly select: readonly string[];
  readonly run: readonly string[];
  readonly timeoutSeconds?: number;
};

/**
 The made-up scope table.
 */
const scopeTable: ReadonlyMap<string, MadeUpScope> = new Map<string, MadeUpScope>([
  [
    '--alpha',
    {
      select: [
        '--file',
        'made-up/alpha.rs',
        '--re',
        'Alpha::',
      ],
      run: ['--cargo-test-arg=alpha',],
      timeoutSeconds: 60,
    },
  ],
  [
    '--beta',
    {
      select: [
        '--file',
        'made-up/beta*.rs',
      ],
      run: ['--cargo-test-arg=beta',],
    },
  ],
]);

/**
 The whole crate when no made-up scope is named.
 */
const unscoped: MadeUpScope = {
  select: [],
  run: [],
};

/**
 Image tag of the made-up test and mutation images.
 */
const imageTag = process.env.MADE_UP_IMAGE_TAG ?? 'development';

/**
 Report directory inside the made-up container.
 */
const containerReport = '/made-up/report';

/**
 Directory that keeps the evidence of every made-up run.
 */
const evidenceRoot = join(process.cwd(), 'target', 'verification');

/**
 Resolve one optional made-up scope option.

 @param option - the made-up scope option, or nothing

 @returns the scope entry

 @throws CargoMutantsToolingError when the option names no made-up scope

 @example
 ```ts
 scopeFor('--alpha');
 ```
 */
function scopeFor(option?: string): MadeUpScope {
  if (option === undefined)
    return unscoped;
  /**
   The table entry of the option.
   */
  const scope = scopeTable.get(option);
  if (scope === undefined)
    throw new CargoMutantsToolingError(`Unknown made-up scope ${option}.`);
  return scope;
}

/**
 Run one made-up campaign through the shared runner.

 @param scope - the selected made-up scope

 @param shard - optional `k/n` shard

 @param examine - optional mutant-name regex

 @param limits - container limits of the made-up campaign

 @returns nothing when the campaign passed
 */
async function campaign({
  scope,
  shard,
  examine,
  limits,
}: {
  readonly scope: MadeUpScope;
  readonly shard?: string;
  readonly examine?: string;
  readonly limits: ContainerLimits;
}): Promise<void> {
  /**
   Test timeout of the selected made-up scope.
   */
  const timeoutSeconds = scope.timeoutSeconds ?? 120;
  /**
   Made-up control groups the disk weight is read from, when the fixture environment names them.
   */
  const controlGroups = process.env.MADE_UP_CONTROL_GROUPS;
  await runCampaign({
    testImage: `localhost/made-up-scope-test:${imageTag}`,
    mutationImage: `localhost/made-up-mutation:${imageTag}`,
    testImageHint: '',
    scratchBase: join(process.cwd(), 'made-up-scratch'),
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
    command: campaignCommand({
      outputDirectory: containerReport,
      timeoutSeconds,
      buildTimeoutSeconds: defaultBuildTimeoutSeconds,
      additionalExclusions: [],
      tail: [
        ...(shard === undefined ? [] : [
          '--shard',
          shard
        ]),
        ...scope.select,
        ...(examine === undefined ? [] : [
          '--re',
          examine
        ]),
        ...scope.run,
      ],
    }),
    manifest: function madeUpScopeManifest({
      baseImage,
      campaignImage,
      toolSha256,
      container,
      command: containerCommand,
    }) {
      return {
        baseImage,
        campaignImage,
        shard: shard ?? null,
        examine: examine ?? null,
        toolSha256,
        container,
        command: containerCommand,
        limits: {
          memory: limits.memory,
          cpus: limits.cpus,
          pids: limits.pidsLimit,
          buildTimeoutSeconds: defaultBuildTimeoutSeconds,
          testTimeoutSeconds: timeoutSeconds,
        },
      };
    },
  });
}

/**
 Limits and the remaining made-up scope arguments of this invocation.
 */
const {
  limits,
  rest: options,
} = parseContainerLimitOptions({
  options: process.argv.slice(2),
  acceptPidsLimit: true,
  valuelessFlags: [
    ...scopeTable.keys(),
    '--list',
    '--coverage',
  ],
});

if (options[0] === '--coverage') {
  if (options.length !== 1)
    throw new CargoMutantsToolingError('--coverage takes no other made-up option.');
  await checkScopeCoverage({
    scopes: Array.from(
      scopeTable.keys(),
      function scopeListing(option) {
        return [
          option,
          scopeFor(option)
            .select
        ] as const;
      },
    ),
    unscopedSelect: unscoped.select,
    additionalExclusions: [],
    evidenceRoot,
  });
} else if (options[0] === '--list') {
  if (options.length > 2)
    throw new CargoMutantsToolingError('--list takes at most one made-up scope option.');
  console.log((await listMutants({
    select: scopeFor(options[1])
      .select,
    additionalExclusions: [],
  })).join('\n'));
} else {
  /**
   The made-up shard, if any, and the other options.
   */
  const {
    shard,
    rest: withoutShard,
  } = takeShard(options);
  /**
   The made-up mutant-name regex, if any, and the other options.
   */
  const {
    examine,
    rest,
  } = takeMutantRegex(withoutShard);
  if (rest.length > 1)
    throw new CargoMutantsToolingError(`Only one of ${[...scopeTable.keys()].join(', ')} is accepted.`);
  await campaign({
    scope: scopeFor(rest[0]),
    ...(shard === undefined ? {} : { shard }),
    ...(examine === undefined ? {} : { examine }),
    limits,
  });
}
