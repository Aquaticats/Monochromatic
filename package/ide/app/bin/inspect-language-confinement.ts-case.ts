// TypeScript 7 confinement case for inspect-language-confinement.
import { join } from 'node:path';
import { randomBytes } from 'node:crypto';
import {
  base,
  makeTypeScript,
  VALUE_8,
  tsIndex,
  VALUE_3_000
} from './inspect-language-confinement.fixtures.ts';
import {
  snapshot,
  tomlTable,
  sleep,
  offsetOf
} from './inspect-language-confinement.observation-helpers.ts';
import { run } from './inspect-language-confinement.plan-and-run.ts';
import { probeVariables } from './inspect-language-confinement.summary-and-verdicts.ts';
import type { CaseRun } from './inspect-language-confinement.rust-case.ts';

/**
 region TypeScript 7: write denial through the project-supplied launcher, liveness past 10 s, no type acquisition.
 
 @returns The tsCase result.

 @internal
 */
export async function tsCase({
  name,
  unconfined,
  where = {}
}: {
  readonly name: string;
  readonly unconfined: boolean;
  readonly where?: {
    readonly parent?: string;
    readonly cache?: string
  }
}): Promise<CaseRun> {
  /**
   The project value.
   */
  const project = join(
    where.parent ?? base,
    name
  );
  (await makeTypeScript(project));
  /**
   The marker value.
   */
  const marker = randomBytes(VALUE_8)
    .toString('hex');
  /**
   The variables value.
   */
  const variables = probeVariables({
    project,
    marker,
    unconfined
  });
  /**
   The before value.
   */
  const before = await snapshot(project);
  /**
   The outcome value.
   */
  const outcome = (await run({
    name,
    plan: {
      project,
      unconfined,
      extra_languages: `[language-server.typescript-native]\ncommand = "node_modules/typescript/bin/tsc"\nenvironment = ${  tomlTable(variables)
         }\n`,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'src/index.ts'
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
            text: tsIndex,
            needle: "greet('world')",
            within: 1
          }),
          until: 'hover',
          seconds: 60
        },
        {
          label: 'wait',
          do: 'sleep',
          milliseconds: 11_000
        },
        {
          label: 'alive',
          do: 'request',
          kind: 'hover',
          at: offsetOf({
            text: tsIndex,
            needle: "greet('world')",
            within: 1
          }),
          until: 'hover',
          seconds: 10
        },
        {
          label: 'definition',
          do: 'request',
          kind: 'definition',
          at: offsetOf({
            text: tsIndex,
            needle: "greet('world')",
            within: 1
          }),
          until: 'locations',
          seconds: 30
        },
        {
          label: 'javascript',
          do: 'open',
          file: 'src/legacy.js'
        },
        {
          label: 'acquisition',
          do: 'sleep',
          milliseconds: 6_000
        },
        {
          label: 'close',
          do: 'close'
        },
      ],
    },
    options: unconfined ? { env: {
      npm_config_cache: join(
        base,
        'control-npm-cache'
      ),
      npm_config_offline: 'true'
    } } : (((where.cache !== undefined) && (where.cache !== '')) ? { env: { XDG_CACHE_HOME: where.cache } } : {})
  }));
  sleep(VALUE_3_000);
  return {
    project,
    before,
    after: await snapshot(project),
    outcome,
    marker
  };
}
