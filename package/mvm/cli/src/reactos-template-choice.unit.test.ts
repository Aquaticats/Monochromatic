/**
 Unit tests for which ReactOS template a create uses when no bake is needed: a
 template already here, a build that failed before, both newest builds failed,
 and build lists that cannot be read with and without a template here. Each case
 runs `fixture.reactos-template-choice.ts` with a throwaway cache folder against
 a stand-in for GitHub and the build service. No machine is started.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { createServer, } from 'node:http';
import type { AddressInfo, } from 'node:net';
import { join, } from 'node:path';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { it, } from './fixture.test-limits.ts';
import { endAtTheLastResort, } from './fixture.wait-with-an-end.ts';

/**
 The newest build the stand-in lists.
 */
const NEWEST = '0.4.17-dev-1443-ga9f9b6b';

/**
 The build before it.
 */
const BEFORE = '0.4.17-dev-1442-gb68e5b8';

/**
 What a case starts with and what the stand-in answers.
 */
type Case = {
  readonly bake?: 'all-fail' | 'first-fails';
  readonly failed: readonly string[];
  readonly listsAnswer: boolean;
  readonly makeImagesFolder?: boolean;
  readonly templates: readonly string[];
};

/**
 What the fixture printed: the choice or the error, and the images folder's files after.
 */
type Outcome = { readonly error?: string; readonly files?: readonly string[]; readonly notes?: readonly string[]; readonly templatePath?: string; };

/**
 Runs the fixture for one case and returns what it printed. A case that names no
 bake gets one that fails, so a case that should not bake shows it if it does.
 */
async function choose({ bake = 'all-fail', failed, listsAnswer, makeImagesFolder = true, templates, }: Case,): Promise<Outcome> {
  const home = await mkdtemp(join(await scratchRoot(), 'reactos-choice-',),);
  await using _home = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(home, { force: true, recursive: true, },);
    },
  };
  const images = join(home, 'cache', 'mvm', 'images',);
  if (makeImagesFolder) {
    await mkdir(images, { recursive: true, },);
    await Promise.all([
      ...templates.map(async (id,) => await writeFile(join(images, `template-reactos-${id}.qcow2`,), 'template',),),
      ...failed.map(async (id,) => await writeFile(join(images, `reactos-build-failed-${id}.txt`,), 'did not install',),),
    ],);
  }
  const server = createServer(function answer(request, response,) {
    if (!listsAnswer) {
      response.statusCode = 503;
      response.end();
      return;
    }
    response.end((request.url ?? '').startsWith('/commits',)
      ? JSON.stringify([{ sha: 'a9f9b6b000', }, { sha: 'b68e5b8000', },],)
      : `<fileinformation><file><name>reactos-bootcd-${NEWEST}-x64-msvc-win-dbg.7z</name></file><file><name>reactos-bootcd-${BEFORE}-x64-msvc-win-dbg.7z</name></file></fileinformation>`,);
  },);
  await new Promise<void>((resolve,) => {
    server.listen(0, '127.0.0.1', resolve,);
  },);
  await using _server = {
    async [Symbol.asyncDispose](): Promise<void> {
      server.close();
    },
  };
  const base = `http://127.0.0.1:${String((server.address() as AddressInfo).port,)}`;
  // execFile is a callback API, bridged once
  const stdout = await new Promise<string>((resolve, reject,) => {
    // Ends the program should it never close.
    endAtTheLastResort({
      child: execFile(
        process.execPath,
        [join(import.meta.dirname, 'fixture.reactos-template-choice.ts',), `${base}/commits`, `${base}/service`, bake,],
        { env: { ...process.env, HOME: home, XDG_CACHE_HOME: join(home, 'cache',), }, },
        (error, out,) => {
          if (error === null)
            resolve(out,);
          else
            reject(new Error('the fixture failed', { cause: error, },),);
        },
      ),
    },);
  },);
  const answer = stdout.split('\n',).find((line,) => line.startsWith('CHOICE ',),) ?? 'CHOICE {}';
  return JSON.parse(answer.slice('CHOICE '.length,),) as Outcome;
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the ReactOS template a create uses',
      children: [
        it({
          name: 'is the newest build\'s template when it is here, named in the notes',
          fn: async () => {
            const outcome = await choose({ failed: [], listsAnswer: true, templates: [NEWEST, BEFORE,], },);
            expect(outcome.templatePath ?? '',).toContain(`template-reactos-${NEWEST}.qcow2`,);
            expect(outcome.notes,).toEqual([`ReactOS build ${NEWEST}`,],);
          },
        },),
        it({
          name: 'is the build before when the newest failed before, and says so',
          fn: async () => {
            const outcome = await choose({ failed: [NEWEST,], listsAnswer: true, templates: [BEFORE,], },);
            expect(outcome.templatePath ?? '',).toContain(`template-reactos-${BEFORE}.qcow2`,);
            expect(outcome.notes?.[0] ?? '',).toContain(`${NEWEST} failed before`,);
          },
        },),
        it({
          name: 'is the newest working template here when both newest builds failed, and says which build it is',
          fn: async () => {
            const outcome = await choose({ failed: [NEWEST, BEFORE,], listsAnswer: true, templates: ['0.4.17-dev-1400-g0000000',], },);
            expect(outcome.templatePath ?? '',).toContain('template-reactos-0.4.17-dev-1400-g0000000.qcow2',);
            expect(outcome.notes?.at(-1) ?? '',).toContain('0.4.17-dev-1400-g0000000');
          },
        },),
        it({
          name: 'records a failed install in a fresh images folder, so a later choice can skip it',
          fn: async () => {
            const outcome = await choose({ bake: 'first-fails', failed: [], listsAnswer: true, makeImagesFolder: false, templates: [], },);
            expect(outcome.templatePath ?? '',).toContain(`template-reactos-${BEFORE}.qcow2`,);
            expect(outcome.files,).toContain(`reactos-build-failed-${NEWEST}.txt`,);
          },
        },),
        it({
          name: 'is the build before when the newest one\'s bake fails, which is recorded and named',
          fn: async () => {
            const outcome = await choose({ bake: 'first-fails', failed: [], listsAnswer: true, templates: [], },);
            expect(outcome.templatePath ?? '',).toContain(`template-reactos-${BEFORE}.qcow2`,);
            expect(outcome.notes?.[0] ?? '',).toContain(`ReactOS build ${NEWEST} failed: install`,);
            expect(outcome.files,).toContain(`reactos-build-failed-${NEWEST}.txt`,);
          },
        },),
        it({
          name: 'is none when both newest builds fail to bake, and both are recorded',
          fn: async () => {
            const outcome = await choose({ bake: 'all-fail', failed: [], listsAnswer: true, templates: [], },);
            expect(outcome.error ?? '',).toContain('no ReactOS guest was made',);
            expect(outcome.files,).toContain(`reactos-build-failed-${NEWEST}.txt`,);
            expect(outcome.files,).toContain(`reactos-build-failed-${BEFORE}.txt`,);
          },
        },),
        it({
          name: 'is the template here when the lists cannot be read, and says the lists could not be read',
          fn: async () => {
            const outcome = await choose({ failed: [], listsAnswer: false, templates: [BEFORE,], },);
            expect(outcome.templatePath ?? '',).toContain(`template-reactos-${BEFORE}.qcow2`,);
            expect(outcome.notes?.[0] ?? '',).toContain('could not be read',);
          },
        },),
        it({
          name: 'is none when the lists cannot be read and no template is here',
          fn: async () => {
            const outcome = await choose({ failed: [], listsAnswer: false, templates: [], },);
            expect(outcome.error ?? '',).toContain('no ReactOS template is on this machine',);
          },
        },),
      ],
    },),
  ],
},);
