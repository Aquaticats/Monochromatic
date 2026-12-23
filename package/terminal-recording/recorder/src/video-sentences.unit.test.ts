/**
 Video scenario sentence checks through replay and issue text.
 */
import { mkdir, mkdtempDisposable, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { checkVideoScenarioSentences, describeReplayResult, renderRecordingsIssueBody, replayRecordings, } from '../dist/final/node/index.mjs';

const SENTENCE = 'Firewall is on for this profile';
const NESTED_SENTENCE = 'Nested console says hello';
const SCENARIO = 'package/demo/cli/asset/readme/videos/demo.scenario.ts';
const scenarioSource = (sentences = [SENTENCE, NESTED_SENTENCE,],) => `export default ${JSON.stringify({ name: 'demo', sentences, sourceFolder: 'package/demo/cli/src', steps: [], })}`;
await describe({
  name: '',
  children: [
    it({
      name: 'matches, reports outdated video and refuses empty sentences',
      fn: async () => {
        await using dir = await mkdtempDisposable(join(scratchRoot(), 'video-sentence-',),);
        const root = dir.path;
        const scenarioFile = join(root, SCENARIO,);
        const source = join(root, 'package/demo/cli/src/tool.ts',);
        await mkdir(join(root, 'package/demo/cli/asset/readme/videos',), { recursive: true, },);
        await mkdir(join(root, 'package/demo/cli/src/win',), { recursive: true, },);
        await writeFile(source, `export const x = '${SENTENCE}';`, 'utf8',);
        await writeFile(join(root, 'package/demo/cli/src/win/console.ts',), `export const y = '${NESTED_SENTENCE}';`, 'utf8',);
        await writeFile(scenarioFile, scenarioSource(), 'utf8',);
        const match = await checkVideoScenarioSentences({ repositoryRoot: root, scenarioPath: SCENARIO, },);
        expect(match.kind,).toBe('match',);
        expect(describeReplayResult(match,),).toBe('match: package/demo/cli/asset/readme/videos/demo.mp4',);
        const report = await replayRecordings({ repositoryRoot: root, recorderBundlePath: join(root, 'none.mjs',), },);
        expect(report.results[0]?.kind,).toBe('match',);
        await writeFile(source, 'export const x = "changed";', 'utf8',);
        const outdated = await checkVideoScenarioSentences({ repositoryRoot: root, scenarioPath: SCENARIO, },);
        expect(outdated.kind,).toBe('changed',);
        expect(describeReplayResult(outdated,),).toContain('outdated: package/demo/cli/asset/readme/videos/demo.mp4',);
        expect(renderRecordingsIssueBody({ results: [outdated,], },),).toContain(SENTENCE,);
        const emptyPath = 'package/demo/cli/asset/readme/videos/empty.scenario.ts';
        await writeFile(join(root, emptyPath,), scenarioSource([],), 'utf8',);
        expect((await checkVideoScenarioSentences({ repositoryRoot: root, scenarioPath: emptyPath, },)).kind,).toBe('unreplayable',);
      },
    },),
  ],
},);
