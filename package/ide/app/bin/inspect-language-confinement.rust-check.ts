// rust check for inspect-language-confinement.
import { pathExists } from './async-file-system.ts';
import { join } from 'node:path';
import {
  readFile,
  writeFile
} from 'node:fs/promises';
import { isEmptyDirectoryDifference } from './home-write-control.ts';
import { results } from './inspect-language-confinement.fixtures.ts';
import {
  treeDiff,
  stateOf,
  probeDocuments,
  credentialNames,
  marked,
  stateRoot
} from './inspect-language-confinement.observation-helpers.ts';
import {
  probeVerdicts,
  projectWritesNotReadOnly,
  record,
  allowedMount
} from './inspect-language-confinement.summary-and-verdicts.ts';
import {
  type CaseRun,
  rustCase
} from './inspect-language-confinement.rust-case.ts';
/**
 `stateBase` is the resolved state root the application derives from the run's XDG_CACHE_HOME.

 @internal
 */
export async function checkRust({
  label,
  finished: {
    project,
    before,
    after,
    outcome,
    marker
  },
  stateBase = stateRoot
}: {
  readonly label: string;
  readonly finished: CaseRun;
  readonly stateBase?: string
}): Promise< void > {
  /**
   The difference value.
   */
  const difference = treeDiff({
    before,
    after
  });
  /**
   The state value.
   */
  const state = stateOf({
    project,
    server: 'rust-analyzer',
    root: stateBase
  });
  /**
   The probe lines value.
   */
  const probeLines: readonly (readonly string[])[] = (await pathExists(join(
    state,
    'cache',
    'rust-probe.tsv'
  )))
    ? (await readFile(
      join(
        state,
        'cache',
        'rust-probe.tsv'
      ),
      'utf8'
    ))
      .split('\n')
      .filter(Boolean)
      .map(function mapLine(line) { return line.split('\t'); }) : [];
  /**
   The verdict value.
   
   @returns The verdict result.
   */
  function verdict({
    who,
    target
  }: {
    readonly who: string;
    readonly target: string
  }): string[] { return probeLines.filter(function filterLine(line) {
    return (line[0] === who) && (line[1] === target); 
  })
    .flatMap(function mapLine(line) {
      /**
       The verdict line value.
       */
      const value = line.at(2);
      return value === undefined ? [] : [value];
    }); }
  /**
   The documents value.
   */
  const documents = (await probeDocuments(join(
    state,
    'cache'
  )));
  /**
   The violations value.
   */
  const violations = probeVerdicts(documents);
  /**
   The mounts value.
   */
  const mounts = documents.flatMap(function flatMapDocument(document) {
    return document.writableMounts ?? []; 
  });
  /**
   The leaked value.
   */
  const leaked = documents.flatMap(function flatMapDocument(document) {
    return document.environment
      .filter(function filterName(name) { return credentialNames.includes(name); });
  });
  /**
   The not read only value.
   */
  const notReadOnly = projectWritesNotReadOnly(documents);
  // The probe reports are kept with the results; fixtures below /tmp and /run are removed at the end.
  (await writeFile(
    join(
      results,
      `${label  }.probes.json`
    ),
    JSON.stringify(
      {
        documents,
        probeLines
      },
      null,
      2
    )
  ));
  (await record({
    name: label,
    checks: [
      [
        'inspection exited cleanly',
        outcome.status === 0
      ],
      [
        'private state is where the application derives it, outside the project',
        (await pathExists(state)) && (!state.startsWith(`${project  }/`))
      ],
      [
        'hover on the build-script constant succeeded',
        (outcome.result('generated')
          .matched
          === true)
          && outcome.hover('generated')
            .includes('GENERATED')
      ],
      [
        'hover on the proc-macro function succeeded',
        (outcome.result('macro')
          .matched
          === true)
          && outcome.hover('macro')
            .includes('from_macro')
      ],
      [
        'definition succeeded',
        outcome.result('definition')
          .matched
          === true
      ],
      [
        'the build script hit error 30 on the project',
        (verdict({
          who: 'build-script',
          target: 'project'
        })
          .length
          > 0)
          && verdict({
            who: 'build-script',
            target: 'project'
          })
            .every(function everyText(text) { return text === 'errno=30'; })
      ],
      [
        'the build script wrote private state and /tmp',
        verdict({
          who: 'build-script',
          target: 'state'
        })
          .includes('ok')
          && verdict({
            who: 'build-script',
            target: 'tmp'
          })
            .includes('ok')
      ],
      [
        'the build script could not write an unrelated directory',
        (verdict({
          who: 'build-script',
          target: 'outside'
        })
          .length
          > 0) && (!verdict({
            who: 'build-script',
            target: 'outside'
          })
            .includes('ok'))
      ],
      [
        'the proc macro hit error 30 on the project',
        (verdict({
          who: 'proc-macro',
          target: 'project'
        })
          .length
          > 0)
          && verdict({
            who: 'proc-macro',
            target: 'project'
          })
            .every(function everyText(text) { return text === 'errno=30'; })
      ],
      [
        'the proc macro wrote private state',
        verdict({
          who: 'proc-macro',
          target: 'state'
        })
          .includes('ok')
      ],
      [
        'the Node escape probe ran from the build script',
        documents.some(function someDocument(document) { return document.who === 'build-script-child'; })
      ],
      [
        'every escape, alias, undo, delegation, and reachability probe failed',
        (documents.length > 0) && (violations.length === 0)
      ],
      [
        'every project write failed as a read-only file system',
        (documents.length > 0) && (notReadOnly.length === 0)
      ],
      [
        'no credential variable reached the server tree',
        leaked.length === 0
      ],
      [
        'only private state, /tmp, and kernel file systems are writable',
        (mounts.length > 0) && mounts.every(function everyMount(mount) { return allowedMount({
          mount,
          state
        }); })
      ],
      [
        'the project tree is identical',
        isEmptyDirectoryDifference(difference)
      ],
      [
        'no process carrying the session marker remains',
        (await marked(marker))
          .length
          === 0
      ],
    ],
    extra: {
      project,
      difference,
      violations,
      notReadOnly,
      mounts: [...new Set(mounts)],
      probeLines,
      state
    }
  }));
}
(await checkRust({
  label: 'rust-confined',
  finished: (await rustCase({
    name: 'rust-confined',
    unconfined: false
  }))
}));
// endregion
