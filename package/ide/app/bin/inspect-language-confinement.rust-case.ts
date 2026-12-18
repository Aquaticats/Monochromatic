// rust case for inspect-language-confinement.
import { join } from 'node:path';
import { randomBytes } from 'node:crypto';
import {
  base,
  makeRust,
  VALUE_8,
  rustMain,
  VALUE_3_000
} from './inspect-language-confinement.fixtures.ts';
import {
  type SnapshotEntry,
  snapshot,
  tomlTable,
  sleep,
  offsetOf
} from './inspect-language-confinement.observation-helpers.ts';
import {
  type Outcome,
  run
} from './inspect-language-confinement.plan-and-run.ts';
import { probeVariables } from './inspect-language-confinement.summary-and-verdicts.ts';
/**
 region Rust: write denial through rust-analyzer, cargo, the build script, the proc macro, and a Node child.
 `where.parent` places the project (default: the scratch base); `where.cache` is the application's
 XDG_CACHE_HOME for the run, which decides where private state lives.
 The finished run of one case: the project, its tree before and after, what the inspection printed, and the marker.
 */
export type CaseRun = {
  readonly project: string;
  readonly before: Record<string, SnapshotEntry>;
  readonly after: Record<string, SnapshotEntry>;
  readonly outcome: Outcome;
  readonly marker: string;
};
/**
 The rustCase function.

 @returns The rustCase result.

 @internal
 */
export async function rustCase({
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
  (await makeRust(project));
  /**
   The marker value.
   */
  const marker = randomBytes(VALUE_8)
    .toString('hex');
  /**
   The variables value.
   */
  const variables = {
    ...probeVariables({
      project,
      marker,
      unconfined
    }),
    IDE_PROBE_NODE: process.execPath
  };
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
      extra_languages: `[language-server.rust-analyzer]\nenvironment = ${  tomlTable(variables)
         }\n`,
      steps: [
        {
          label: 'open',
          do: 'open',
          file: 'src/main.rs'
        },
        {
          label: 'ready',
          do: 'ready',
          seconds: 180
        },
        {
          label: 'generated',
          do: 'request',
          kind: 'hover',
          at: offsetOf({
            text: rustMain,
            needle: 'double(GENERATED)',
            within: 8
          }),
          until: 'hover',
          seconds: 180
        },
        {
          label: 'macro',
          do: 'request',
          kind: 'hover',
          at: offsetOf({
            text: rustMain,
            needle: 'from_macro()',
            within: 1
          }),
          until: 'hover',
          seconds: 120
        },
        {
          label: 'definition',
          do: 'request',
          kind: 'definition',
          at: offsetOf({
            text: rustMain,
            needle: 'double(GENERATED)',
            within: 1
          }),
          until: 'locations',
          seconds: 60
        },
        {
          label: 'settle',
          do: 'sleep',
          milliseconds: 8_000
        },
        {
          label: 'close',
          do: 'close'
        },
      ],
    },
    options: ((where.cache !== undefined) && (where.cache !== '')) ? { env: { XDG_CACHE_HOME: where.cache } } : {}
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
