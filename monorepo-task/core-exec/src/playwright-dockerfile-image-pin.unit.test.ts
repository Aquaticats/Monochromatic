/**
 Checks that the daily update writes `playwright.Dockerfile`'s `FROM` line from the Playwright version `pnpm-lock.yaml`
 resolves and the digest the image registry answers for that release's tag, in the same commit as the dependency lock
 move, and that it leaves the line alone and goes on when the registry has no image yet or does not answer.

 Every case drives the program the root Pants target starts, over a folder of its own. The registry is a local HTTP
 server written for these tests; no test asks the real registry.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { spawn, } from 'node:child_process';
import { createHash, } from 'node:crypto';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import {
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  dailyUpdateGroups,
  PLAYWRIGHT_BASE_IMAGE_PREFIX,
  playwrightImagePinFromDockerfile,
  selects,
} from '../dist/final/node/testing.mjs';

//region The file, the lock, the program and the task

/**
 The repository root, which the task runner does not leave as the working directory: a test file runs from its package
 folder, so a relative path would name no file at all.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Repo-relative path of the file the Playwright image builds, which the update rewrites.
 */
const DOCKERFILE_NAME = 'playwright.Dockerfile';

/**
 Repo-relative path of the lock whose Playwright resolution the file follows.
 */
const LOCK_NAME = 'pnpm-lock.yaml';

/**
 The root task the daily update runs, which the root `BUILD` declares and which starts the program below.
 */
const IMAGE_PIN_TASK = 'chromapm:playwright-dockerfile-image-pin';

/**
 The program's own entry name, spelled as the root `BUILD` dispatch passes it to `runWorkspaceNode`.
 */
const CLI_NAME = 'playwright-dockerfile-image-pin-cli';

/**
 The environment variable the program reads the registry origin from, which these cases point at a local server.
 */
const REGISTRY_URL_VARIABLE = 'PLAYWRIGHT_IMAGE_REGISTRY_URL';

/**
 Absolute path of that program, run as the task runs it: the TypeScript source through `node`, which strips the types.
 */
const cliPath = join(repositoryRoot, 'package/monorepo-task/core-exec/src', `${CLI_NAME}.ts`,);

/**
 The committed file's whole text: the state the lock below already agrees with, and the base of each case.
 */
const committedText = await readFile(join(repositoryRoot, DOCKERFILE_NAME,), 'utf8',);

/**
 The committed lock's whole text, derived from the repository's own lock so its package-key shape is the real one.
 */
const committedLockText = await readFile(join(repositoryRoot, LOCK_NAME,), 'utf8',);

/**
 The version the committed file pins, read from its own base image line.
 */
const COMMITTED_VERSION = playwrightImagePinFromDockerfile(committedText,).version;

/**
 A version Playwright has not released, made up for these cases so a moved lock has a version the committed file lacks.
 */
const MOVED_VERSION = '99.98.97';

/**
 The repository's root `BUILD`, whose target is what the update starts.
 */
const rootBuild = await readFile(join(repositoryRoot, 'BUILD',), 'utf8',);

//endregion The file, the lock, the program and the task

//region Fixtures

/**
 A lock text whose `@playwright/test` key names the moved version, made from the repository's own lock so its shape is
 the real lock's.

 @returns the lock's whole text

 @example
 ```ts
 const lock = movedLockText();
 ```
 */
function movedLockText(): string {
  return committedLockText.replaceAll(
    `'@playwright/test@${COMMITTED_VERSION}'`,
    `'@playwright/test@${MOVED_VERSION}'`,
  );
}

/**
 Media type of the manifest-list body these tests serve, the one the real registry answers for the base image tag.
 */
const OCI_INDEX_MEDIA_TYPE = 'application/vnd.oci.image.index.v1+json';

/**
 A made-up platform manifest digest for the served index, distinct from the digest the index itself hashes to.
 */
const PLATFORM_DIGEST_STAND_IN = `sha256:${'1'.repeat(64)}`;

/**
 A constructed OCI image index body, modelled on the manifest list the Playwright registry answers for a `-noble` tag:
 two platform manifests under the media type that marks a multi-platform list. It is a test stand-in, not a capture.

 @param digestSuffix - text mixed into a manifest digest when a case wants two bodies to hash differently

 @returns the body text

 @example
 ```ts
 const body = manifestListBody('a');
 ```
 */
function manifestListBody(digestSuffix: string,): string {
  return `${JSON.stringify({
    schemaVersion: 2,
    mediaType: OCI_INDEX_MEDIA_TYPE,
    manifests: [
      {
        mediaType: 'application/vnd.oci.image.manifest.v1+json',
        digest: PLATFORM_DIGEST_STAND_IN,
        size: 1,
        platform: { architecture: 'amd64', os: 'linux', },
        annotations: { 'test.case': digestSuffix, },
      },
      {
        mediaType: 'application/vnd.oci.image.manifest.v1+json',
        digest: PLATFORM_DIGEST_STAND_IN,
        size: 1,
        platform: { architecture: 'arm64', os: 'linux', },
      },
    ],
  },)}\n`;
}

/**
 A local HTTP server standing in for the image registry, remembering which paths were asked for.

 @param handle - what the server answers each request with

 @returns the origin, the requested paths, and the means to stop it

 @example
 ```ts
 await using registry = await startRegistry(function answer(request, response) { response.writeHead(404).end(); });
 ```
 */
async function startRegistry(
  handle: (request: IncomingMessage, response: ServerResponse,) => void,
): Promise<{
  readonly url: string;
  readonly requests: readonly string[];
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Paths asked for, in request order.
   */
  const requests: string[] = [];
  /**
   The server.
   */
  const server = createServer(function recordAndAnswer(request, response,) {
    requests.push(request.url ?? '',);
    handle(request, response,);
  },);
  await new Promise<void>(function listening(resolve,) {
    server.listen(0, '127.0.0.1', resolve,);
  },);
  /**
   Where it listens.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the test registry has no port',);
  return {
    url: `http://127.0.0.1:${String(address.port,)}`,
    requests,
    async [Symbol.asyncDispose]() {
      server.closeAllConnections();
      await new Promise<void>(function closed(resolve,) {
        server.close(function done() {
          resolve();
        },);
      },);
    },
  };
}

/**
 What one run of the program left.
 */
type ProgramOutcome = {
  /**
   Whether the program ended by itself with the success status.
   */
  readonly succeeded: boolean;
  /**
   Everything the program wrote to standard output.
   */
  readonly stdout: string;
  /**
   Everything it wrote to standard error.
   */
  readonly stderr: string;
  /**
   The Dockerfile's exact bytes after the run, read before the folder is removed.
   */
  readonly dockerfileBytes: Buffer;
};

/**
 Runs the program in a folder of its own, as the mise task runs it, and reports what it left.

 @param files - the files the folder starts with, named as the program reads them

 @param registryUrl - origin of the local registry stand-in the program is pointed at

 @returns the program's status, both its streams, and the Dockerfile's bytes afterwards

 @example
 ```ts
 const outcome = await runProgramInFolder({ files, registryUrl: registry.url, },);
 ```
 */
async function runProgramInFolder({
  files,
  registryUrl,
}: {
  readonly files: readonly { readonly name: string; readonly text: string; }[];
  readonly registryUrl: string;
},): Promise<ProgramOutcome> {
  /**
   The folder this case owns, removed when this returns however it returns.
   */
  await using folder = await mkdtempDisposable(join(scratchRoot(), 'playwright-image-pin-',),);
  await Promise.all(files.map(function writeFileOf(file,) {
    return writeFile(
      join(folder.path, file.name,),
      file.text,
      'utf8',
    );
  },),);
  /**
   The program's own run, started asynchronously so this process's registry server keeps answering while it runs.
   */
  const run = spawn(process.execPath, [cliPath,], {
    cwd: folder.path,
    stdio: ['ignore', 'pipe', 'pipe',],
    env: {
      ...process.env,
      [REGISTRY_URL_VARIABLE]: registryUrl,
    },
  },);
  /**
   Standard output chunks, collected as they arrive.
   */
  const stdoutChunks: string[] = [];
  /**
   Standard error chunks, collected as they arrive.
   */
  const stderrChunks: string[] = [];
  run.stdout.setEncoding('utf8',);
  run.stderr.setEncoding('utf8',);
  run.stdout.on('data', function collectStdout(chunk: string,) {
    stdoutChunks.push(chunk,);
  },);
  run.stderr.on('data', function collectStderr(chunk: string,) {
    stderrChunks.push(chunk,);
  },);
  /**
   Its exit status, with a bound so a program that never ends fails this case instead of the suite.
   */
  const status = await new Promise<number>(function waitForExit(resolve, reject,) {
    /**
     The bound, cleared when the program ends.
     */
    const timer = setTimeout(function stopRun() {
      run.kill('SIGKILL',);
      reject(new Error(
        `the program did not end within 60000 ms; stdout: ${stdoutChunks.join('',)}; stderr: ${stderrChunks.join('',)}`,
      ),);
    }, 60_000,);
    run.once('error', function failedToStart(error,) {
      clearTimeout(timer,);
      reject(error,);
    },);
    run.once('close', function ended(code,) {
      clearTimeout(timer,);
      resolve(code ?? 128,);
    },);
  },);
  return {
    succeeded: status === 0,
    stdout: stdoutChunks.join('',),
    stderr: stderrChunks.join('',),
    dockerfileBytes: await readFile(join(folder.path, DOCKERFILE_NAME,),),
  };
}

/**
 The digest of a body as the registry names it: `sha256:` and the lowercase hex SHA-256 of its bytes.

 @param body - response body text

 @returns the Docker digest

 @example
 ```ts
 const digest = digestOfBody(manifestListBody());
 ```
 */
function digestOfBody(body: string,): string {
  return `sha256:${createHash('sha256',).update(body,).digest('hex',)}`;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'the Playwright image pin of playwright.Dockerfile',
      children: [
        it({
          name: 'writes the moved version and the registry list digest into the FROM line and no other line',
          fn: async function writesTheMovedImagePin() {
            const body = manifestListBody('moved',);
            const digest = digestOfBody(body,);
            await using registry = await startRegistry(function answer(_request, response,) {
              response.writeHead(200, {
                'content-type': OCI_INDEX_MEDIA_TYPE,
                'docker-content-digest': digest,
              },);
              response.end(body,);
            },);
            const outcome = await runProgramInFolder({
              files: [
                { name: LOCK_NAME, text: movedLockText(), },
                { name: DOCKERFILE_NAME, text: committedText, },
              ],
              registryUrl: registry.url,
            },);
            expect(outcome.succeeded,).toBe(true,);
            expect(outcome.stdout,).toContain(`wrote ${DOCKERFILE_NAME}`,);
            expect(outcome.stdout,).toContain(`playwright ${MOVED_VERSION}`,);
            expect(outcome.stdout,).toContain(digest,);
            const after = outcome.dockerfileBytes.toString('utf8',);
            expect(after,).toContain(
              `${PLAYWRIGHT_BASE_IMAGE_PREFIX}${MOVED_VERSION}-noble@${digest}`,
            );
            const beforeLines = committedText.split('\n',);
            const afterLines = after.split('\n',);
            expect(afterLines.length,).toBe(beforeLines.length,);
            for (const [index, line,] of beforeLines.entries()) {
              if (line.startsWith(PLAYWRIGHT_BASE_IMAGE_PREFIX,)) continue;
              expect(afterLines[index],).toBe(line,);
            }
            expect(afterLines.filter(line => line.startsWith(PLAYWRIGHT_BASE_IMAGE_PREFIX,)),).toHaveLength(1,);
            expect(registry.requests,).toEqual([`/v2/playwright/manifests/v${MOVED_VERSION}-noble`,],);
          },
        },),
        it({
          name: 'leaves the file alone and asks no registry when the lock keeps the version the line already names',
          fn: async function leavesAnUnmovedVersionAlone() {
            await using registry = await startRegistry(function answer(_request, response,) {
              response.writeHead(500,);
              response.end('must not be asked',);
            },);
            const outcome = await runProgramInFolder({
              files: [
                { name: LOCK_NAME, text: committedLockText, },
                { name: DOCKERFILE_NAME, text: committedText, },
              ],
              registryUrl: registry.url,
            },);
            expect(outcome.succeeded,).toBe(true,);
            expect(outcome.stdout,).toContain(`unchanged ${DOCKERFILE_NAME}`,);
            /**
             The committed file's bytes, for the byte-for-byte comparison.
             */
            const committedBytes = Buffer.from(committedText, 'utf8',);
            expect(outcome.dockerfileBytes.equals(committedBytes,),).toBe(true,);
            expect(registry.requests,).toEqual([],);
          },
        },),
        it({
          name: 'says the registry has no image yet, leaves the line alone and succeeds',
          fn: async function saysThereIsNoImageYet() {
            await using registry = await startRegistry(function answer(_request, response,) {
              response.writeHead(404, { 'content-type': 'application/json', },);
              response.end('{"errors":[{"code":"MANIFEST_UNKNOWN"}]}',);
            },);
            const outcome = await runProgramInFolder({
              files: [
                { name: LOCK_NAME, text: movedLockText(), },
                { name: DOCKERFILE_NAME, text: committedText, },
              ],
              registryUrl: registry.url,
            },);
            expect(outcome.succeeded,).toBe(true,);
            expect(outcome.stdout,).toContain('has no image yet',);
            expect(outcome.stdout,).toContain(`v${MOVED_VERSION}-noble`,);
            /**
             The committed file's bytes, for the byte-for-byte comparison.
             */
            const committedBytes = Buffer.from(committedText, 'utf8',);
            expect(outcome.dockerfileBytes.equals(committedBytes,),).toBe(true,);
          },
        },),
        it({
          name: 'says the registry did not answer, leaves the line alone and succeeds',
          fn: async function saysTheRegistryDidNotAnswer() {
            await using registry = await startRegistry(function answer(request, response,) {
              response.end();
              request.socket.destroy();
            },);
            const outcome = await runProgramInFolder({
              files: [
                { name: LOCK_NAME, text: movedLockText(), },
                { name: DOCKERFILE_NAME, text: committedText, },
              ],
              registryUrl: registry.url,
            },);
            expect(outcome.succeeded,).toBe(true,);
            expect(outcome.stdout,).toContain('did not answer',);
            expect(outcome.stdout,).toContain(`v${MOVED_VERSION}-noble`,);
            /**
             The committed file's bytes, for the byte-for-byte comparison.
             */
            const committedBytes = Buffer.from(committedText, 'utf8',);
            expect(outcome.dockerfileBytes.equals(committedBytes,),).toBe(true,);
          },
        },),
        it({
          name: 'leaves the line alone when the registry answers a single-platform manifest instead of a list',
          fn: async function leavesASingleManifestAlone() {
            const body = `${JSON.stringify({
              schemaVersion: 2,
              mediaType: 'application/vnd.oci.image.manifest.v1+json',
              config: { mediaType: 'application/vnd.oci.image.config.v1+json', digest: PLATFORM_DIGEST_STAND_IN, size: 1, },
              layers: [],
            },)}\n`;
            const digest = digestOfBody(body,);
            await using registry = await startRegistry(function answer(_request, response,) {
              response.writeHead(200, {
                'content-type': 'application/vnd.oci.image.manifest.v1+json',
                'docker-content-digest': digest,
              },);
              response.end(body,);
            },);
            const outcome = await runProgramInFolder({
              files: [
                { name: LOCK_NAME, text: movedLockText(), },
                { name: DOCKERFILE_NAME, text: committedText, },
              ],
              registryUrl: registry.url,
            },);
            expect(outcome.succeeded,).toBe(true,);
            expect(outcome.stdout,).toContain('did not answer',);
            expect(outcome.stdout,).toContain('multi-platform manifest list',);
            /**
             The committed file's bytes, for the byte-for-byte comparison.
             */
            const committedBytes = Buffer.from(committedText, 'utf8',);
            expect(outcome.dockerfileBytes.equals(committedBytes,),).toBe(true,);
          },
        },),
        it({
          name: 'leaves the line alone when the registry header digest does not match the body it answered',
          fn: async function leavesAMismatchedDigestAlone() {
            const body = manifestListBody('mismatch',);
            const otherBody = manifestListBody('other',);
            await using registry = await startRegistry(function answer(_request, response,) {
              response.writeHead(200, {
                'content-type': OCI_INDEX_MEDIA_TYPE,
                'docker-content-digest': digestOfBody(otherBody,),
              },);
              response.end(body,);
            },);
            const outcome = await runProgramInFolder({
              files: [
                { name: LOCK_NAME, text: movedLockText(), },
                { name: DOCKERFILE_NAME, text: committedText, },
              ],
              registryUrl: registry.url,
            },);
            expect(outcome.succeeded,).toBe(true,);
            expect(outcome.stdout,).toContain('did not answer',);
            expect(outcome.stdout,).toContain('hashes to',);
            /**
             The committed file's bytes, for the byte-for-byte comparison.
             */
            const committedBytes = Buffer.from(committedText, 'utf8',);
            expect(outcome.dockerfileBytes.equals(committedBytes,),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'the daily update\'s plan for the Playwright image pin',
      children: [
        it({
          name: `runs \`pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-image-pin\`, starting ${CLI_NAME}`,
          fn: async function hasATaskTheUpdateStarts() {
            expect(rootBuild,).toContain(`# task //:${IMAGE_PIN_TASK}\n`,);
            expect(rootBuild,).toContain(`    name="${IMAGE_PIN_TASK.replaceAll(':', '.')}",`);
            expect(rootBuild,)
              .toContain(`runWorkspaceNode('package/monorepo-task/core-exec', '${CLI_NAME}', [])`,);
          },
        },),
        it({
          name: 'runs in the dependency group that owns pnpm-lock.yaml, which also owns playwright.Dockerfile',
          fn: async function runsInTheDependencyGroup() {
            const dependencyGroup = dailyUpdateGroups({
              globalLockPath: join(scratchRoot(), 'toolchain', 'chromapm.lock.json',),
            },)
              .find(function ownsThePnpmLock(group,) {
                return selects({ selector: group.owns, repositoryPath: LOCK_NAME, },);
              },);
            expect(dependencyGroup,).toBeDefined();
            if (dependencyGroup === undefined) return;
            expect(selects({ selector: dependencyGroup.owns, repositoryPath: DOCKERFILE_NAME, },),).toBe(true,);
            const commands = dependencyGroup.steps.flatMap(function commandsOfStep(step,) {
              return step.commands.map(function labeled(command,) {
                return {
                  label: command.label,
                  step,
                };
              },);
            },);
            const pin = commands.find(function isTheImagePin(command,) {
              return command.label === 'pants --no-pantsd export-codegen //:chromapm.playwright-dockerfile-image-pin';
            },);
            expect(pin,).toBeDefined();
            if (pin === undefined) return;
            expect(selects({ selector: pin.step.touches, repositoryPath: DOCKERFILE_NAME, },),).toBe(true,);
            /**
             Position of the pin command in the dependency group's run order.
             */
            const at = commands.indexOf(pin,);
            expect(at,).toBeGreaterThan(commands.findIndex(function isTheLockUpdate(command,) {
              return command.label === 'pants --no-pantsd export-codegen //:deps.update';
            },),);
          },
        },),
      ],
    },),
  ],
},);
