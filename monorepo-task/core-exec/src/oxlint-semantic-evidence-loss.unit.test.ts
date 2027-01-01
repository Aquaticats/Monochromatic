import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { filesWithoutSemanticEvidence, } from '../dist/final/node/testing.mjs';

/**
 Warning line shape the plugin prints when the semantic bridge has no evidence for a file,
 copied from `doc/troubleshooting/typescript-7-config-registry-nil-panic.md` ("Symptom") with the
 checkout path replaced.
 */
const lostEvidenceLine = (file: string, reason: string,): string =>
  `[warn] [2026-12-16T03:48:20.949Z] [preference] semantic evidence unavailable for ${file}: ${reason}: SemanticBridgeError: TypeScript 7.1.0-beta synchronous API stopped accepting requests`;

/**
 Warning a healthy run prints for a standalone script outside every configured project, shaped like the
 capture in `package/pi-shared/subagent-driver/doc/lint/semantic-evidence-the-readonly-rule-could-not-read.md`
 with the checkout path and source name replaced.
 */
const KNOWN_GAP_LINE = '[warn] [2026-12-16T03:43:23.502Z] [preference] semantic evidence unavailable for /repo/package/pi-plugin/cost-dismissal/standalone.ts: project-not-found: SemanticBridgeError: TypeScript found no configured project for /repo/package/pi-plugin/cost-dismissal/standalone.ts.';

await describe({
  name: filesWithoutSemanticEvidence.name,
  children: [
    //region Files whose evidence was lost

    it({
      name: 'names a file whose semantic bridge died',
      fn: async () => {
        expect(
          filesWithoutSemanticEvidence({ stderr: `${lostEvidenceLine('/repo/a.ts', 'api-unavailable',)}\n`, },),
        ).toEqual(['/repo/a.ts',],);
      },
    },),
    it({
      name: 'names an unclassified error with no reason category',
      fn: async () => {
        expect(
          filesWithoutSemanticEvidence({
            stderr: '[warn] [preference] semantic evidence unavailable for /repo/b.ts: TypeError: boom\n',
          },),
        ).toEqual(['/repo/b.ts',],);
      },
    },),
    it({
      name: 'names each lost file once when several rules report it',
      fn: async () => {
        const stderr = `${lostEvidenceLine('/repo/a.ts', 'api-unavailable',)}\n`
          + `${lostEvidenceLine('/repo/a.ts', 'analysis-incomplete',)}\n`
          + `${lostEvidenceLine('/repo/b.ts', 'api-unavailable',)}\n`;
        expect(filesWithoutSemanticEvidence({ stderr, },),).toEqual(['/repo/a.ts', '/repo/b.ts',],);
      },
    },),

    //endregion Files whose evidence was lost

    //region Known gaps and non-warning output

    it({
      name: 'ignores the known project-not-found gap of a good run',
      fn: async () => {
        expect(
          filesWithoutSemanticEvidence({ stderr: `${KNOWN_GAP_LINE}\n`, },),
        ).toEqual([],);
      },
    },),
    it({
      name: 'ignores ordinary output and empty input',
      fn: async () => {
        expect(
          filesWithoutSemanticEvidence({ stderr: 'Found 0 warnings and 0 errors.\n', },),
        ).toEqual([],);
        expect(filesWithoutSemanticEvidence({ stderr: '', },),).toEqual([],);
      },
    },),
    it({
      name: 'ignores a warning line with no separator after its marker',
      fn: async () => {
        expect(
          filesWithoutSemanticEvidence({ stderr: 'semantic evidence unavailable for /repo/a.ts\n', },),
        ).toEqual([],);
      },
    },),
    it({
      name: 'reads a warning on the last line with no newline',
      fn: async () => {
        expect(
          filesWithoutSemanticEvidence({ stderr: lostEvidenceLine('/repo/last.ts', 'api-unavailable',), },),
        ).toEqual(['/repo/last.ts',],);
      },
    },),

    //endregion Known gaps and non-warning output
  ],
},);
