/**
 The image check of the publish workflow, in every way each of its steps can end: the configuration of the disposable registry, the
 start of the image, and the publish into it with its refusals. A stand-in `docker` only records, and servers of the test's own
 stand where the production registry, GitHub's token endpoint and the disposable registry would answer. Their answers are
 stand-ins shaped after what the check reads and claim nothing about pnpr or GitHub; the workflow's own run shows those.

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  IMAGE_CHECK_PACKAGE,
  disposableRegistryWords,
  prepareImageCheckConfig,
  startImageCheckRegistry,
  verifyImagePublish,
} from '../dist/final/node/index.mjs';
import {
  recordedWords,
  runStepProgram,
  scratchFolder,
  serve,
  writeRegistryFiles,
  writeStandInDocker,
} from './pnpr-step-fixture.ts';

/**
 An image reference pinned by digest, made up.
 */
const PINNED = `ghcr.io/pnpm/pnpr:0.0.0@sha256:${'b'.repeat(64,)}`;

/**
 Names that are not a digest-pinned pnpr image of the two repositories.
 */
const REFUSED_IMAGES: readonly string[] = [
  '',
  'ghcr.io/pnpm/pnpr:latest',
  `docker.io/library/pnpr@sha256:${'b'.repeat(64,)}`,
  `ghcr.io/other/pnpr@sha256:${'b'.repeat(64,)}`,
  `ghcr.io/pnpm/pnpr@sha256:${'b'.repeat(63,)}`,
  `${PINNED} --privileged`,
];

/**
 A branch ref the disposable registry is made to trust, with characters a string replacement would read as patterns.
 */
const BRANCH_REF = 'refs/heads/try-$&-$1';

/**
 The token the stand-in token endpoint gives.
 */
const TOKEN = 'a-made-up-token';

/**
 The bearer the token request carries.
 */
const REQUEST_TOKEN = 'a-made-up-request-token';

/**
 The version the stand-in production registry calls its newest.
 */
const VERSION = '9.9.9';

/**
 The archive the stand-in production registry serves.
 */
const ARCHIVE = Buffer.from('a made-up archive',);

/**
 The route of the package at either registry.
 */
const ROUTE = `/npm/~monochromatic-dev/${encodeURIComponent(IMAGE_CHECK_PACKAGE,)}`;

/**
 A short deadline for a registry that never becomes ready, in milliseconds.
 */
const SHORT_DEADLINE_MILLISECONDS = 100;

/**
 The pause between two questions, in milliseconds.
 */
const SHORT_PAUSE_MILLISECONDS = 10;

/**
 What the stand-ins answer differently from a check that passes.
 */
type Faults = {
  readonly readyStatus?: number;
  readonly sourceStatus?: number;
  readonly archiveStatus?: number;
  readonly tokenStatus?: number;
  readonly tokenBody?: unknown;
  readonly anonymousStatus?: number;
  readonly outsideStatus?: number;
  readonly publishStatus?: number;
  readonly served?: string;
  readonly metricsStatus?: number;
  readonly upstreamStatus?: number;
};

/**
 One request a stand-in got.
 */
type Asked = {
  readonly method: string;
  readonly url: string;
  readonly authorization: string;
};

/**
 What one check did.
 */
type Checked = {
  readonly error: string;
  readonly lines: readonly string[];
  readonly source: readonly Asked[];
  readonly registry: readonly Asked[];
  readonly published: unknown;
  readonly sourceOrigin: string;
};

/**
 Runs the publish check against stand-ins that answer as a passing check's registries do, but for the faults given.

 @param faults - what differs

 @returns what the check printed, what it asked and the error it ended with

 @example
 ```ts
 const checked = await checkWith({ metricsStatus: 200, },);
 ```
 */
async function checkWith(faults: Faults,): Promise<Checked> {
  const source: Asked[] = [];
  const registry: Asked[] = [];
  const held: { published: unknown; } = { published: undefined, };
  const note = function noteIn(list: Asked[], request: { method?: string; url?: string; headers: { authorization?: string; }; },) {
    list.push({
      method: request.method ?? '',
      url: request.url ?? '',
      authorization: request.headers.authorization ?? '',
    },);
  };
  await using production = await serve(function answer(request, response,) {
    note(source, request,);
    const url = request.url ?? '';
    const origin = `http://${request.headers.host ?? ''}`;
    if (url === ROUTE) {
      response.writeHead(faults.sourceStatus ?? 200, { 'content-type': 'application/json', },).end(JSON.stringify({
        'dist-tags': { latest: VERSION, },
        versions: { [VERSION]: { name: IMAGE_CHECK_PACKAGE, version: VERSION, dist: { tarball: `${origin}/archives/logger-core-${VERSION}.tgz`, }, }, },
      },),);
      return;
    }
    if (url.startsWith('/archives/',)) {
      response.writeHead(faults.archiveStatus ?? 200,).end(ARCHIVE,);
      return;
    }
    response.writeHead(faults.tokenStatus ?? 200, { 'content-type': 'application/json', },)
      .end(JSON.stringify(faults.tokenBody ?? { value: TOKEN, },),);
  },);
  await using disposable = await serve(function answer(request, response, body,) {
    note(registry, request,);
    const url = request.url ?? '';
    const origin = `http://${request.headers.host ?? ''}`;
    const signed = request.headers.authorization === `Bearer pnpr_workload_${TOKEN}`;
    const status = function end(code: number, text = '',) {
      response.writeHead(code, { 'content-type': 'application/json', },).end(text,);
    };
    if (url === '/-/ready') return status(faults.readyStatus ?? 200,);
    if (url === '/-/metrics') return status(faults.metricsStatus ?? 404,);
    if (url === '/npm/left-pad') return status(faults.upstreamStatus ?? 404,);
    if (url.startsWith('/served/',)) return response.writeHead(200,).end(faults.served ?? ARCHIVE,);
    if (request.method === 'PUT') {
      if (!signed) return status(faults.anonymousStatus ?? 401,);
      if (url !== ROUTE) return status(faults.outsideStatus ?? 403,);
      held.published = JSON.parse(body,);
      return status(faults.publishStatus ?? 201, '{"refused":"by the stand-in"}',);
    }
    return status(200, JSON.stringify({ versions: { [VERSION]: { dist: { tarball: `${origin}/served/archive.tgz`, }, }, }, },),);
  },);
  const lines: string[] = [];
  let error = '';
  try {
    await verifyImagePublish({
      environment: {
        ACTIONS_ID_TOKEN_REQUEST_URL: `${production.origin}/token?api-version=2.0`,
        ACTIONS_ID_TOKEN_REQUEST_TOKEN: REQUEST_TOKEN,
      },
      say: function keep(line: string,) {
        lines.push(line,);
      },
      origin: disposable.origin,
      source: production.origin,
      deadlineMilliseconds: SHORT_DEADLINE_MILLISECONDS,
      pauseMilliseconds: SHORT_PAUSE_MILLISECONDS,
    },);
  }
  catch (caught) {
    error = Error.isError(caught,) ? caught.message : String(caught,);
  }
  return { error, lines, source, registry, published: held.published, sourceOrigin: production.origin, };
}

/**
 The requests that write, as method and path.
 */
function writes(asked: readonly Asked[],): readonly string[] {
  return asked.filter(function isWrite({ method, },) {
    return method === 'PUT';
  },)
    .map(function named({ url, },) {
      return url;
    },);
}

await describe({
  name: 'the image check of the publish workflow',
  children: [
    describe({
      name: prepareImageCheckConfig.name,
      children: [
        it({
          name: 'writes the configuration that trusts this ref, in a folder of its own under the home, and names it as an output',
          fn: async () => {
            await using scratch = await scratchFolder();
            await writeRegistryFiles({
              folder: scratch.path,
              containerfile: '',
              config: 'a: refs/heads/main\nb: refs/heads/main\n',
            },);
            const output = join(scratch.path, 'output',);
            const config = await prepareImageCheckConfig({
              environment: { PNPR_VERIFY_IMAGE: PINNED, GITHUB_REF: BRANCH_REF, GITHUB_OUTPUT: output, },
              home: scratch.path,
              repository: scratch.path,
            },);
            expect(config.startsWith(join(scratch.path, 'temp', 'agent', 'pnpr-image-check-',),),).toBe(true,);
            expect(await readFile(config, 'utf8',),).toBe(`a: ${BRANCH_REF}\nb: ${BRANCH_REF}\n`,);
            expect(await readFile(output, 'utf8',),).toBe(`config=${config}\n`,);
          },
        },),
        it({
          name: 'refuses every image that is not a digest-pinned pnpr one, and writes nothing',
          fn: async () => {
            await using scratch = await scratchFolder();
            const refusals = await Promise.all(REFUSED_IMAGES.map(async function refusalOf(image,) {
              try {
                await prepareImageCheckConfig({
                  environment: { PNPR_VERIFY_IMAGE: image, GITHUB_REF: BRANCH_REF, GITHUB_OUTPUT: join(scratch.path, 'output',), },
                  home: scratch.path,
                  repository: scratch.path,
                },);
                return `accepted ${image}`;
              }
              catch (error) {
                return Error.isError(error,) ? error.message : String(error,);
              }
            },),);
            expect(refusals,).toStrictEqual(REFUSED_IMAGES.map(() => 'verify_image must name a pnpr image pinned by its SHA-256 digest',),);
            expect(await readdir(scratch.path,),).toStrictEqual([],);
          },
        },),
        it({
          name: 'the step program writes both, and ends non-zero naming a variable it was not given',
          fn: async () => {
            await using scratch = await scratchFolder();
            await writeRegistryFiles({ folder: scratch.path, containerfile: '', config: 'refs/heads/main\n', },);
            const output = join(scratch.path, 'output',);
            const env = { HOME: scratch.path, PNPR_VERIFY_IMAGE: PINNED, GITHUB_REF: BRANCH_REF, GITHUB_OUTPUT: output, };
            const passed = await runStepProgram({
              program: 'prepare-image-check-config.ts',
              cwd: scratch.path,
              standIns: scratch.path,
              env,
            },);
            expect(passed.status,).toBe(0,);
            expect((await readFile(output, 'utf8',)).startsWith(`config=${join(scratch.path, 'temp', 'agent',)}`,),).toBe(true,);
            const failed = await runStepProgram({
              program: 'prepare-image-check-config.ts',
              cwd: scratch.path,
              standIns: scratch.path,
              env: { HOME: scratch.path, PNPR_VERIFY_IMAGE: PINNED, GITHUB_OUTPUT: output, },
            },);
            expect(failed.status,).not.toBe(0,);
            expect(failed.stderr,).toContain('GITHUB_REF is not set',);
          },
        },),
      ],
    },),
    describe({
      name: startImageCheckRegistry.name,
      children: [
        it({
          name: 'starts the image with the prepared configuration as the image check\'s container',
          fn: async () => {
            const docker: (readonly string[])[] = [];
            startImageCheckRegistry({
              environment: { PNPR_VERIFY_IMAGE: PINNED, PNPR_VERIFY_CONFIG: '/w/config.yaml', },
              runDocker: function record(words: readonly string[],) {
                docker.push(words,);
              },
            },);
            expect(docker,).toStrictEqual([disposableRegistryWords({ name: 'pnpr-image-check', configFile: '/w/config.yaml', image: PINNED, },),],);
          },
        },),
        it({
          name: 'the step program starts Docker, fails when it fails, and starts nothing without its configuration or a pinned image',
          fn: async () => {
            await using scratch = await scratchFolder();
            const record = await writeStandInDocker({ folder: scratch.path, status: 0, },);
            const start = async function startWith(env: Readonly<Record<string, string>>,) {
              return await runStepProgram({ program: 'start-image-check-registry.ts', cwd: scratch.path, standIns: scratch.path, env, },);
            };
            const unnamed = await start({ PNPR_VERIFY_IMAGE: PINNED, },);
            const unpinned = await start({ PNPR_VERIFY_IMAGE: 'ghcr.io/pnpm/pnpr:latest', PNPR_VERIFY_CONFIG: '/w/config.yaml', },);
            expect(unnamed.status,).not.toBe(0,);
            expect(unnamed.stderr,).toContain('PNPR_VERIFY_CONFIG is not set',);
            expect(unpinned.status,).not.toBe(0,);
            expect(await recordedWords(record,),).toStrictEqual([],);
            const passed = await start({ PNPR_VERIFY_IMAGE: PINNED, PNPR_VERIFY_CONFIG: '/w/config.yaml', },);
            expect(passed.status,).toBe(0,);
            expect(await recordedWords(record,),).toStrictEqual([
              ...disposableRegistryWords({ name: 'pnpr-image-check', configFile: '/w/config.yaml', image: PINNED, },),
            ],);
            await writeStandInDocker({ folder: scratch.path, status: 125, },);
            const failed = await start({ PNPR_VERIFY_IMAGE: PINNED, PNPR_VERIFY_CONFIG: '/w/config.yaml', },);
            expect(failed.status,).not.toBe(0,);
          },
        },),
      ],
    },),
    describe({
      name: verifyImagePublish.name,
      children: [
        it({
          name: 'publishes the newest archive with the workload token, prints the token only in the command that masks it and says what it saw',
          fn: async () => {
            const checked = await checkWith({},);
            expect(checked.error,).toBe('',);
            expect(checked.lines,).toStrictEqual([
              `::add-mask::${TOKEN}`,
              `Verified ${IMAGE_CHECK_PACKAGE}@${VERSION}: anonymous write rejected, off-target workload rejected, signed publish accepted, ${String(ARCHIVE.length,)} archive bytes preserved, metrics and upstream proxy absent`,
            ],);
            const tokenRequest = checked.source.at(-1,);
            expect(new URL(tokenRequest?.url ?? '', checked.sourceOrigin,).searchParams.get('audience',),).toBe(checked.sourceOrigin,);
            expect(tokenRequest?.authorization,).toBe(`bearer ${REQUEST_TOKEN}`,);
            // The production registry is only read.
            expect(writes(checked.source,),).toStrictEqual([],);
            expect((checked.published as { readonly _attachments: Record<string, { readonly data: string; }>; })._attachments[`logger-core-${VERSION}.tgz`]?.data,)
              .toBe(ARCHIVE.toString('base64',),);
          },
        },),
        it({
          name: 'gives up on a registry that never becomes ready, saying each answer, and asks the production registry nothing',
          fn: async () => {
            const checked = await checkWith({ readyStatus: 503, },);
            expect(checked.error,).toBe('Disposable pnpr did not become ready within the probe deadline',);
            expect(checked.lines.length,).toBeGreaterThan(0,);
            expect(checked.lines.every((line,) => line === 'Waiting for readiness: HTTP 503',),).toBe(true,);
            expect(checked.source,).toStrictEqual([],);
          },
        },),
        ...([
          ['the production registry does not give the package', { sourceStatus: 500, }, 0,],
          ['the production registry does not give the archive', { archiveStatus: 404, }, 0,],
          ['GitHub gives no token', { tokenStatus: 500, }, 0,],
          ['the token answer holds no text', { tokenBody: { value: 7, }, }, 0,],
          ['the registry takes an anonymous write', { anonymousStatus: 201, }, 1,],
          ['the registry takes a name the workload may not publish', { outsideStatus: 201, }, 2,],
          ['the registry refuses the signed publish', { publishStatus: 403, }, 3,],
          ['the registry serves other bytes', { served: 'other bytes', }, 3,],
          ['the registry serves metrics', { metricsStatus: 200, }, 3,],
          ['the registry proxies an upstream package', { upstreamStatus: 200, }, 3,],
        ] as const).map(function ends([reason, faults, written,],) {
          return it({
            name: `fails when ${reason}, after writing no more than what led there`,
            fn: async () => {
              const checked = await checkWith(faults,);
              expect(checked.error,).not.toBe('',);
              expect(writes(checked.registry,),).toHaveLength(written,);
              expect(checked.lines.filter((line,) => line.startsWith('Verified ',),),).toStrictEqual([],);
              expect(checked.lines.filter((line,) => line.includes(TOKEN,) && (line !== `::add-mask::${TOKEN}`),),).toStrictEqual([],);
            },
          },);
        },),
        it({
          name: 'says the publish status and body when the signed publish is refused',
          fn: async () => {
            const checked = await checkWith({ publishStatus: 403, },);
            expect(checked.error,).toContain('Signed publish: HTTP 403: {"refused":"by the stand-in"}',);
          },
        },),
        it({
          name: 'names the permission the job needs when GitHub gave no token request',
          fn: async () => {
            await using registry = await serve(function ready(_request, response,) {
              response.writeHead(200,).end(_request.url === '/-/ready' ? '' : JSON.stringify({
                'dist-tags': { latest: VERSION, },
                versions: { [VERSION]: { dist: { tarball: `http://${_request.headers.host ?? ''}/a.tgz`, }, }, },
              },),);
            },);
            let error = '';
            try {
              await verifyImagePublish({ environment: {}, say: function ignore() {}, origin: registry.origin, source: registry.origin, },);
            }
            catch (caught) {
              error = Error.isError(caught,) ? caught.message : String(caught,);
            }
            expect(error,).toBe('no GitHub OIDC request environment; the job needs permissions id-token: write',);
          },
        },),
      ],
    },),
  ],
},);
