/**
 Unit tests for finding the newest ReactOS nightly builds of `master`, against a
 stand-in on this machine that answers as GitHub and the build service do. No
 request leaves the machine.

 @module
 */

import { createServer, } from 'node:http';
import type { AddressInfo, } from 'node:net';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  archiveNamesOfAnswer,
  newestReactosBuilds,
  NOT_A_BUILD,
  ReactosBuildListUnreadableError,
  reactosBuildOfArchiveName,
  type ReactosBuildSources,
} from '../dist/final/node/index.mjs';

/**
 The flavour every case asks for.
 */
const FLAVOUR = 'x64-msvc-win-dbg';

/**
 Archive name of one build of that flavour.
 */
function archiveOf(id: string,): string {
  return `reactos-bootcd-${id}-${FLAVOUR}.7z`;
}

/**
 What a stand-in answers.
 */
type StandIn = {
  readonly commits: { readonly status: number; readonly body: string; };
  readonly service: { readonly status: number; readonly body: string; };
};

/**
 Runs a case against a stand-in that answers `/commits` and `/service`, and
 records the service's form.

 @returns what the case returned and the forms the service was sent
 */
async function withStandIn<T,>({
  answers,
  run,
}: {
  readonly answers: StandIn;
  readonly run: (sources: ReactosBuildSources,) => Promise<T>;
},): Promise<{ readonly forms: readonly string[]; readonly value: T | Error; }> {
  const forms: string[] = [];
  const server = createServer(function answer(request, response,) {
    const chunks: Buffer[] = [];
    request.on('data', function keep(chunk: Buffer,) {
      chunks.push(chunk,);
    },);
    request.on('end', function reply() {
      const which = (request.url ?? '').startsWith('/commits',) ? answers.commits : answers.service;
      if (!(request.url ?? '').startsWith('/commits',))
        forms.push(Buffer.concat(chunks,).toString('utf8',),);
      response.statusCode = which.status;
      response.end(which.body,);
    },);
  },);
  await new Promise<void>(function listening(resolve,) {
    server.listen(0, '127.0.0.1', resolve,);
  },);
  const base = `http://127.0.0.1:${String((server.address() as AddressInfo).port,)}`;
  await using _server = {
    async [Symbol.asyncDispose](): Promise<void> {
      server.close();
    },
  };
  try {
    const value = await run({
      bootcdFolderUrl: `${base}/bootcd/`,
      buildServiceUrl: `${base}/service`,
      masterCommitsUrl: `${base}/commits`,
    },);
    return { forms, value, };
  }
  catch (error) {
    return { forms, value: error as Error, };
  }
}

/**
 GitHub's answer naming three commits.
 */
const THREE_COMMITS = JSON.stringify([
  { sha: 'a9f9b6b0000000000000000000000000000000000', },
  { sha: 'b68e5b80000000000000000000000000000000000', },
  { sha: 'd1a29480000000000000000000000000000000000', },
],);

/**
 The service's answer listing two builds, newest first, and a name of another flavour.
 */
const TWO_BUILDS = `<fileinformation><filecount>3</filecount><file><name>${archiveOf('0.4.17-dev-1443-ga9f9b6b',)}</name></file><file><name>${
  archiveOf('0.4.17-dev-1442-gb68e5b8',)
}</name></file><file><name>reactos-bootcd-0.4.17-dev-1440-gd1a2948-x86-gcc-lin-rel.7z</name></file></fileinformation>`;

await describe({
  name: '',
  children: [
    describe({
      name: archiveNamesOfAnswer.name,
      children: [
        it({
          name: 'reads every name in order, and none from an answer without one',
          fn: async () => {
            expect(archiveNamesOfAnswer('<a><name>x</name><name>y</name></a>',),).toEqual(['x', 'y',],);
            expect(archiveNamesOfAnswer('<fileinformation><filecount>0</filecount></fileinformation>',),).toEqual([],);
            expect(archiveNamesOfAnswer('<name>unclosed',),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: reactosBuildOfArchiveName.name,
      children: [
        it({
          name: 'names the build and its address',
          fn: async () => {
            expect(reactosBuildOfArchiveName({ bootcdFolderUrl: 'https://iso.example/bootcd/', flavour: FLAVOUR, name: archiveOf('0.4.17-dev-1443-ga9f9b6b',), },),).toEqual({
              archiveName: archiveOf('0.4.17-dev-1443-ga9f9b6b',),
              archiveUrl: `https://iso.example/bootcd/${archiveOf('0.4.17-dev-1443-ga9f9b6b',)}`,
              id: '0.4.17-dev-1443-ga9f9b6b',
            },);
          },
        },),
        ...['reactos-bootcd-0.4.17-dev-1-gabc-x86-gcc-lin-rel.7z', 'reactos-livecd-0.4.17-dev-1-gabc-x64-msvc-win-dbg.7z', archiveOf('../x',), archiveOf('',),].map(function refused(name,) {
          return it({
            name: `refuses ${name}`,
            fn: async () => {
              expect(reactosBuildOfArchiveName({ bootcdFolderUrl: 'https://iso.example/bootcd/', flavour: FLAVOUR, name, },),).toBe(NOT_A_BUILD,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: newestReactosBuilds.name,
      children: [
        it({
          name: 'asks the service for the builds of master\'s commits and keeps its order',
          fn: async () => {
            const { forms, value, } = await withStandIn({
              answers: { commits: { body: THREE_COMMITS, status: 200, }, service: { body: TWO_BUILDS, status: 200, }, },
              run: async (sources,) => await newestReactosBuilds({ flavour: FLAVOUR, sources, },),
            },);
            expect(value,).not.toBeInstanceOf(Error,);
            expect((value as readonly { readonly id: string; }[]).map((build,) => build.id),).toEqual(['0.4.17-dev-1443-ga9f9b6b', '0.4.17-dev-1442-gb68e5b8',],);
            const form = new URLSearchParams(forms[0],);
            expect(form.get('range',),).toBe('a9f9b6b,b68e5b8,d1a2948',);
            expect(form.get('suffixes',),).toBe(`-${FLAVOUR}`,);
            expect(form.get('prefixes',),).toBe('reactos-bootcd-',);
          },
        },),
        ...[
          { answers: { commits: { body: 'rate limited', status: 403, }, service: { body: TWO_BUILDS, status: 200, }, }, reason: 'GitHub refuses', },
          { answers: { commits: { body: 'not json', status: 200, }, service: { body: TWO_BUILDS, status: 200, }, }, reason: 'GitHub answers no JSON', },
          { answers: { commits: { body: '{}', status: 200, }, service: { body: TWO_BUILDS, status: 200, }, }, reason: 'GitHub answers no list', },
          { answers: { commits: { body: '[{}]', status: 200, }, service: { body: TWO_BUILDS, status: 200, }, }, reason: 'a GitHub entry names no commit', },
          { answers: { commits: { body: THREE_COMMITS, status: 200, }, service: { body: '<error>Invalid prefix</error>', status: 200, }, }, reason: 'the service answers an error', },
          { answers: { commits: { body: THREE_COMMITS, status: 200, }, service: { body: '', status: 500, }, }, reason: 'the service fails', },
        ].map(function unreadable({ answers, reason, },) {
          return it({
            name: `reports the list unreadable when ${reason}`,
            fn: async () => {
              const { value, } = await withStandIn({ answers, run: async (sources,) => await newestReactosBuilds({ flavour: FLAVOUR, sources, },), },);
              expect(value,).toBeInstanceOf(ReactosBuildListUnreadableError,);
            },
          },);
        },),
        it({
          name: 'reports the list unreadable when nothing answers',
          fn: async () => {
            let caught: unknown;
            try {
              await newestReactosBuilds({ flavour: FLAVOUR, sources: { bootcdFolderUrl: 'http://127.0.0.1:9/', buildServiceUrl: 'http://127.0.0.1:9/s', masterCommitsUrl: 'http://127.0.0.1:9/c', }, },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ReactosBuildListUnreadableError,);
          },
        },),
      ],
    },),
  ],
},);
