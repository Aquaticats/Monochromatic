/**
 Write the disposable phase scripts buildAndTest fixtures run. @module
 */

import {
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Write every phase script under the fixture root.

 @param root - disposable fixture root the scripts are written under

 @param buildFailures - build phase names that must throw, overriding buildFails when present

 @param buildFails - whether every build phase must throw

 @param prepareFails - whether preparation must throw

 @param testFails - whether every test phase must throw

 @throws Error when any script cannot be written

 @example
 ```ts
 await writeBuildAndTestPhaseScripts({ root, buildFails: false, prepareFails: false, testFails: false, });
 ```
 */
export async function writeBuildAndTestPhaseScripts({
  root,
  buildFailures,
  buildFails,
  prepareFails,
  testFails,
}: {
  readonly root: string;
  readonly buildFailures?: readonly string[];
  readonly buildFails: boolean;
  readonly prepareFails: boolean;
  readonly testFails: boolean;
},): Promise<void> {
  /**
   Write one phase script whose only effect is the recorded event and its selected failure.
   */
  async function writePhaseScript(
    {
      path,
      phase,
    }: {
      readonly path: string;
      readonly phase: string;
    },
  ): Promise<void> {
    /**
     Whether this phase is a build, whose failure buildFailures can select individually.
     */
    const buildPhase = phase.endsWith('-build',);
    /**
     Whether this phase throws after recording its event.
     */
    const fails = ((buildFailures !== undefined) && buildPhase)
      ? buildFailures.includes(phase,)
      : phase.includes('test',)
        ? testFails
        : phase === 'prepare'
          ? prepareFails
          : buildFails;
    /**
     JSON encoding preserves the destination JavaScript string grammar.
     */
    const script = `import { appendFile } from 'node:fs/promises';
await appendFile(process.env.FIXTURE_EVENTS, ${JSON.stringify(`${phase}\n`,)});
if (${JSON.stringify(fails,)}) { throw new Error(${JSON.stringify(`fixture ${phase} failed`,)}); }
`;
    await writeFile(
      path,
      script,
    );
  }
  /**
   Phase scripts, keyed by the path under the fixture root where each is written.
   */
  const phaseScripts = [
    {
      path: 'root-build.ts',
      phase: 'root-build',
    },
    {
      path: 'prepare.ts',
      phase: 'prepare',
    },
    {
      path: 'test.ts',
      phase: 'test',
    },
    {
      path: 'package/fixture/demo/package-build.ts',
      phase: 'package-build',
    },
    {
      path: 'package/fixture/demo/test.ts',
      phase: 'test',
    },
    {
      path: 'package/fixture/demo/test file.ts',
      phase: 'test',
    },
    {
      path: 'package/fixture/other/other-build.ts',
      phase: 'other-build',
    },
    {
      path: 'package/fixture/other/other.ts',
      phase: 'other-test',
    },
  ] as const;
  await Promise.all(phaseScripts.map(function writePhaseScriptFile(script,) {
    return writePhaseScript({
      path: join(
        root,
        script.path,
      ),
      phase: script.phase,
    },);
  },),);
}
