// Controls that a Ghostty offline input archive download retries a lost connection, run by
// `pants --no-pantsd export-codegen //package/terminal/app:test.bin`.

/* oxlint-disable test-import/require-eventual-artifact -- package/terminal/app builds Rust binaries and runs its bin TypeScript as source under Node, so no JavaScript artifact exists to import; see doc/planning/oxlint-test-import-eventual-artifact.md, section "Packages that ship source". */

import assert from 'node:assert/strict';
import { createHash, } from 'node:crypto';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
} from 'node:fs/promises';
import {
  createServer,
  type Server,
} from 'node:http';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { test, } from 'node:test';

import { fetchArchive, } from './install_the_ghostty_offline_inputs.ts';

const BODY_TEXT = 'offline input archive\n';
const FAILED_CONNECTIONS = 2;
const HTTP_OK = 200;

function sha256Of(bytes: string,): string {
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

async function loopbackServerDroppingFirst(): Promise<{
  readonly url: string;
  readonly requests: readonly string[];
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const requests: string[] = [];
  const server: Server = createServer(function answer(request, response,) {
    requests.push(request.url ?? '',);
    if (requests.length <= FAILED_CONNECTIONS) {
      request.socket.destroy();
      return;
    }
    response.writeHead(HTTP_OK, { 'content-type': 'application/octet-stream', },);
    response.end(BODY_TEXT,);
  },);
  await new Promise<void>(function listening(resolve,) {
    server.listen(
      0,
      '127.0.0.1',
      resolve,
    );
  },);
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the loopback server has no port',);
  return {
    url: `http://127.0.0.1:${String(address.port,)}/one.tar.gz`,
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

await test('retries dropped connections and writes the verified archive', async function retriesDroppedConnections(): Promise<void> {
  const scratch = join(
    homedir(),
    'temp',
    'agent',
  );
  await mkdir(scratch, { recursive: true, mode: 0o700, },);
  const directory = await mkdtemp(join(scratch, 'ghostty-archive-download-',),);
  await using cleanup = {
    async [Symbol.asyncDispose]() {
      await rm(directory, { recursive: true, force: true, },);
    },
  };
  await using server = await loopbackServerDroppingFirst();
  const archiveFile = join(directory, 'one.tar.gz',);
  await fetchArchive({
    pinned: {
      name: 'one',
      source: server.url,
      archive: server.url,
      sha256: sha256Of(BODY_TEXT,),
      zigHash: 'one-0.1.0-abc',
    },
    archiveFile,
  },);
  assert.equal(await readFile(archiveFile, 'utf8',), BODY_TEXT,);
  assert.equal(server.requests.length, FAILED_CONNECTIONS + 1,);
},);
