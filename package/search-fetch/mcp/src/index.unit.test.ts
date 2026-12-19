/**
 Unit tests for the search-fetch MCP server over its built artifact.

 @module
 */

import {
  mkdtempDisposable,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  JSON_RPC_INTERNAL_ERROR,
  JSON_RPC_INVALID_PARAMS,
  type JsonRpcErrorResponse,
  type JsonRpcResponse,
  META_SERVER_INFO,
  protocolVersionRequest,
  type ToolContent,
} from '@monochromatic-dev/mcp-stdio/ts';
import {
  createSearchFetchServer,
  createResponseStore,
  ResourceReadError,
  type LinkupConfig,
  type SearchFetchClient,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Blocked host fixture matching the config blocklist below.
 */
const BLOCKED_HOST = 'badwikipedia.invalid';

/**
 Fixed config fixture with one blocked host.
 */
const CONFIG: LinkupConfig = {
  exaApiKey: 'exa-key',
  linkupApiKey: 'linkup-key',
  blocklist: [BLOCKED_HOST,],
  source: {
    path: join(scratchRoot(), 'search-fetch-home', '.config/search-fetch/config.json'),
    loaded: true,
  },
};

/**
 Search response fixture with one result.
 */
const SEARCH_RESPONSE = {
  results: [
    { url: 'https://example.com/good', title: 'good', },
  ],
};

/**
 Markdown fetch response fixture.
 */
const MARKDOWN_FETCH_RESPONSE = { markdown: '# fetched', };

/**
 Oversized markdown response forcing the truncation path without touching the network.
 */
const OVERSIZED_FETCH_RESPONSE = { markdown: 'x'.repeat(200_000,) };

//endregion Fixtures

//region Helpers

/**
 Build a server over stub provider responses.

 @param fetchResponse - canned fetch response the stub client returns

 @returns server handle with its response store

 @example
 ```ts
 stubServer(MARKDOWN_FETCH_RESPONSE);
 ```
 */
function stubServer(fetchResponse: unknown,): {
  /**
   Server handle dispatching JSON-RPC messages.
   */
  readonly server: ReturnType<typeof createSearchFetchServer>;
  /**
   Response store recording truncated full responses.
   */
  readonly store: ReturnType<typeof createResponseStore>;
} {
  /**
   Store recording truncated full responses.
   */
  const store = createResponseStore({ capacity: 4, },);
  /**
   Stub provider client answering with canned responses.
   */
  const client: SearchFetchClient = {
    async search() {
      return {
        provider: 'exa',
        response: SEARCH_RESPONSE,
      };
    },
    async fetch() {
      return {
        provider: 'linkup',
        response: fetchResponse,
      };
    },
  };
  return {
    server: createSearchFetchServer({
      config: CONFIG,
      client,
      store,
    },),
    store,
  };
}

//endregion Helpers

await describe({
  name: '',
  children: [
    describe({
      name: createSearchFetchServer.name,
      children: [
        it({
          name: 'advertises both tools and the resource surface in discovery',
          fn: async () => {
            /**
             Server over stub responses.
             */
            const { server, } = stubServer(MARKDOWN_FETCH_RESPONSE,);
            /**
             Discovery response declaring capabilities.
             */
            const response = await server
              .handleMessage(protocolVersionRequest({ id: 1, method: 'server/discover', },),) as JsonRpcResponse;
            /**
             Discovery payload read from the response.
             */
            const result = response.result as {
              capabilities: Record<string, unknown>;
              instructions?: string;
            };
            expect(Object.keys(result.capabilities,),).toEqual([
              'tools',
              'resources',
            ],);
            expect(result.instructions?.includes('web_search',),).toBe(true,);
          },
        },),
        it({
          name: 'reports the package manifest version in the server identity',
          fn: async () => {
            /**
             Server over stub responses.
             */
            const { server, } = stubServer(MARKDOWN_FETCH_RESPONSE,);
            /**
             Discovery response declaring the server identity.
             */
            const response = await server
              .handleMessage(protocolVersionRequest({ id: 1, method: 'server/discover', },),) as JsonRpcResponse;
            /**
             Discovery payload read from the response.
             */
            const result = response.result as {
              _meta: Record<string, { version: string; }>;
            };
            /**
             Server identity stamped into the discovery result metadata.
             */
            const serverInfo = result._meta[META_SERVER_INFO];
            /**
             Manifest text read from the package root.
             */
            const manifestText = await readFile(
              new URL('../package.json', import.meta.url,),
              'utf8',
            );
            /**
             Version declared by this package's manifest.
             */
            const manifest: unknown = JSON.parse(manifestText,);
            if (((typeof manifest) !== 'object')
              || (manifest === null)
              || (!('version' in manifest))
              || ((typeof manifest.version) !== 'string'))
              throw new Error('package.json has no string version',);
            expect(serverInfo?.version,).toBe(manifest.version,);
          },
        },),
        it({
          name: 'lists web_search and web_fetch with their shared schemas',
          fn: async () => {
            /**
             Server over stub responses.
             */
            const { server, } = stubServer(MARKDOWN_FETCH_RESPONSE,);
            /**
             Listing response carrying tool definitions.
             */
            const response = await server
              .handleMessage(protocolVersionRequest({ id: 1, method: 'tools/list', },),) as JsonRpcResponse;
            /**
             Tool definitions read from the response.
             */
            const result = response.result as {
              tools: readonly { name: string; description: string; inputSchema: unknown; }[];
            };
            expect(result
              .tools
              .map(function toName(tool,) {
                return tool.name;
              },),).toEqual([
                'web_search',
                'web_fetch',
              ],);
            expect(JSON.stringify(result.tools[0]?.inputSchema,),).toContain('"query"',);
          },
        },),
        it({
          name: 'warns about ignored keys and returns the provider response',
          fn: async () => {
            /**
             Server over stub responses.
             */
            const { server, } = stubServer(MARKDOWN_FETCH_RESPONSE,);
            /**
             Tool call response carrying warning and response content.
             */
            const response = await server
              .handleMessage(protocolVersionRequest({
                id: 1,
                method: 'tools/call',
                params: {
                  name: 'web_search',
                  arguments: {
                    query: 'docs',
                    depth: 'deep',
                  },
                },
              },),) as JsonRpcResponse;
            /**
             Content items read from the tool result.
             */
            const result = response.result as {
              content: readonly ToolContent[];
            };
            expect(result.content,).toHaveLength(2,);
            expect(JSON.stringify(result.content[0],).includes('depth',),).toBe(true,);
          },
        },),
        it({
          name: 'reports blocklisted fetches as tool errors before any provider call',
          fn: async () => {
            /**
             Server over stub responses.
             */
            const { server, } = stubServer(MARKDOWN_FETCH_RESPONSE,);
            /**
             Tool call response carrying the blocklist failure.
             */
            const response = await server
              .handleMessage(protocolVersionRequest({
                id: 1,
                method: 'tools/call',
                params: {
                  name: 'web_fetch',
                  arguments: { url: `https://${BLOCKED_HOST}/page`, },
                },
              },),) as JsonRpcResponse;
            /**
             Tool result read from the response.
             */
            const result = response.result as {
              isError?: boolean;
              content: readonly ToolContent[];
            };
            expect(result.isError,).toBe(true,);
            expect(JSON.stringify(result.content,).includes(BLOCKED_HOST,),).toBe(true,);
          },
        },),
        it({
          name: 'delivers truncated full responses as resource links and readable resources',
          fn: async () => {
            /**
             Server over an oversized stub response.
             */
            const { server, store, } = stubServer(OVERSIZED_FETCH_RESPONSE,);
            /**
             Tool call response carrying truncated content.
             */
            const response = await server
              .handleMessage(protocolVersionRequest({
                id: 1,
                method: 'tools/call',
                params: {
                  name: 'web_fetch',
                  arguments: { url: 'https://example.com/big', },
                },
              },),) as JsonRpcResponse;
            /**
             Content items read from the tool result.
             */
            const result = response.result as {
              content: readonly ToolContent[];
            };
            /**
             Resource link block carried after the truncated text.
             */
            const resourceLink = result
              .content
              .find(function isResourceLink(content,) {
                return content.type === 'resource_link';
              },);
            if ((resourceLink === undefined) || (resourceLink.type !== 'resource_link'))
              throw new Error('expected a resource_link content block',);
            expect(resourceLink.uri.startsWith('search-fetch://response/',),).toBe(true,);
            expect(store.list(),).toHaveLength(1,);

            /**
             Resource read response carrying the full text.
             */
            const readResponse = await server
              .handleMessage(protocolVersionRequest({
                id: 2,
                method: 'resources/read',
                params: { uri: resourceLink.uri, },
              },),) as JsonRpcResponse;
            /**
             Resource contents read from the response.
             */
            const readResult = readResponse.result as {
              contents: readonly { text?: string; }[];
            };
            expect(readResult.contents[0]?.text,).toBe(OVERSIZED_FETCH_RESPONSE.markdown,);
          },
        },),
        it({
          name: 'reports an unknown resource URI as invalid parameters',
          fn: async () => {
            /**
             Server over stub responses.
             */
            const { server, } = stubServer(MARKDOWN_FETCH_RESPONSE,);
            /**
             Error response read from dispatch.
             */
            const response = await server
              .handleMessage(protocolVersionRequest({
                id: 1,
                method: 'resources/read',
                params: { uri: 'search-fetch://response/missing', },
              },),) as JsonRpcErrorResponse;
            expect(response.error.code,).toBe(JSON_RPC_INVALID_PARAMS,);
          },
        },),
        it({
          name: 'reports an unreadable recorded response file as an internal error',
          fn: async () => {
            /**
             Server over stub responses.
             */
            const { server, store, } = stubServer(MARKDOWN_FETCH_RESPONSE,);
            /**
             Disposable fixture directory holding one full response file.
             */
            await using fixtureDirectory = await mkdtempDisposable(join(
              scratchRoot(),
              'search-fetch-mcp-unreadable-file-',
            ),);
            /**
             Full response file removed after the store records it.
             */
            const filePath = join(fixtureDirectory.path, 'response.json',);
            await writeFile(filePath, '{"markdown":"# unreadable"}', 'utf8',);
            /**
             Recorded response identity whose file is then removed.
             */
            const recorded = store.record({
              filePath,
              name: 'full response',
              description: 'truncated fetch output',
            },);
            await rm(filePath, { force: true, },);
            /**
             Error response read from dispatch.
             */
            const response = await server
              .handleMessage(protocolVersionRequest({
                id: 1,
                method: 'resources/read',
                params: { uri: recorded.uri, },
              },),) as JsonRpcErrorResponse;
            expect(response.error.code,).toBe(JSON_RPC_INTERNAL_ERROR,);
          },
        },),
        it({
          name: 'rejects resource reads without a string uri',
          fn: async () => {
            /**
             Server over stub responses.
             */
            const { server, } = stubServer(MARKDOWN_FETCH_RESPONSE,);
            /**
             Error response read from dispatch.
             */
            const response = await server
              .handleMessage(protocolVersionRequest({ id: 1, method: 'resources/read', },),) as JsonRpcErrorResponse;
            expect(response.error.code,).toBe(JSON_RPC_INVALID_PARAMS,);
          },
        },),
      ],
    },),
    describe({
      name: createResponseStore.name,
      children: [
        it({
          name: 'keeps advertising a pruned response and fails its read with ResourceReadError',
          fn: async () => {
            /**
             Disposable fixture directory holding one full response file, removed
             when the test scope ends.
             */
            await using fixtureDirectory = await mkdtempDisposable(join(
              scratchRoot(),
              'search-fetch-mcp-pruned-',
            ),);
            const fixtureDir = fixtureDirectory.path;
            /**
             Full response file that retention pruning later removes.
             */
            const filePath = join(fixtureDir, 'response.json',);
            await writeFile(
              filePath,
              '{"markdown":"# pruned"}',
              'utf8',
            );
            /**
             Store recording the full response before pruning removes its file.
             */
            const store = createResponseStore({ capacity: 4, },);
            const recorded = store.record({
              filePath,
              name: 'full response',
              description: 'truncated fetch output',
            },);
            await rm(
              filePath,
              { force: true, },
            );

            expect(store.list(),).toHaveLength(1,);

            /**
             Local value for caught.
             */
            let caught: unknown;
            try {
              await store.read(recorded.uri,);
            }
            catch (error: unknown) {
              caught = error;
            }

            expect(caught,).toBeInstanceOf(ResourceReadError,);
            expect((caught as Error).message,).toContain(recorded.uri,);
          },
        },),
        it({
          name: 'evicts the oldest response once recording passes capacity',
          fn: async () => {
            /**
             Capacity small enough to pass within one test run.
             */
            const CAPACITY = 4;
            /**
             Recordings made, one past capacity so exactly one entry must be evicted.
             */
            const RECORD_COUNT = CAPACITY + 1;
            /**
             Disposable fixture directory holding every recorded response file, removed
             when the test scope ends.
             */
            await using fixtureDirectory = await mkdtempDisposable(join(
              scratchRoot(),
              'search-fetch-mcp-eviction-',
            ),);
            const fixtureDir = fixtureDirectory.path;
            /**
             Store bounded to `CAPACITY` responses.
             */
            const store = createResponseStore({ capacity: CAPACITY, },);
            /**
             Full response file paths in recording order, oldest first.
             */
            const filePaths = Array.from({ length: RECORD_COUNT, }, function toPath(_unused, index,) {
              return join(fixtureDir, `response-${String(index,)}.json`,);
            },);
            await Promise.all(filePaths.map(function write(filePath, index,) {
              return writeFile(
                filePath,
                `{"index":${String(index,)}}`,
                'utf8',
              );
            },),);
            /**
             Every recorded response in recording order, oldest first.
             */
            const recorded = filePaths.map(function toRecorded(filePath, index,) {
              return store.record({
                filePath,
                name: `full response ${String(index,)}`,
                description: 'truncated fetch output',
              },);
            },);

            /**
             Resource URIs in recording order, oldest first.
             */
            const uris = recorded.map(function toUri(entry,) {
              return entry.uri;
            },);
            /**
             The oldest URI, the one eviction must drop.
             */
            const [evictedUri,] = uris;
            if (evictedUri === undefined)
              throw new Error('expected the store to record a first response',);

            /**
             Resource URIs the store still advertises, oldest first.
             */
            const listedUris = (await store.list()).map(function toUri(descriptor,) {
              return descriptor.uri;
            },);
            expect(listedUris,).toEqual(uris.slice(1,),);

            /**
             Local value for caught.
             */
            let caught: unknown;
            try {
              await store.read(evictedUri,);
            }
            catch (error: unknown) {
              caught = error;
            }

            expect((caught as Error).name,).toBe('ResourceNotFoundError',);
            expect((caught as Error).message,).toContain(evictedUri,);
          },
        },),
      ],
    },),
  ],
},);
