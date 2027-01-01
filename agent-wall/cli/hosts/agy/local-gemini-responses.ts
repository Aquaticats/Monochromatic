/**
 * Scripted Gemini responses for a network-isolated container.
 * The CLI sends requests directly to a loopback-only HTTP server.
 *
 * @module
 */
import { strict as assert } from 'node:assert';
import { once } from 'node:events';
import { createServer } from 'node:http';

//region Answer Gemini calls using a synthetic text candidate

/** Record each request so the test can inspect the notices that reached the model. */
export async function startGemini() {
  const prompts: string[] = [];
  const endpoint = createServer(async (request, response) => {
    const path = request.url?.split('?')[0] ?? '';
    if (!/:(?:streamGenerateContent|generateContent)$/i.test(path)) {
      response.writeHead(200, { 'content-type': 'application/json' });
      response.end('{}');
      return;
    }
    const parts: Buffer[] = [];
    for await (const chunk of request) parts.push(chunk);
    const body = JSON.parse(Buffer.concat(parts).toString());
    prompts.push(JSON.stringify(body));
    const answer = JSON.stringify({
      candidates: [{
        content: { role: 'model', parts: [{ text: 'Fixture response.' }] },
        finishReason: 'STOP',
        index: 0,
      }],
      usageMetadata: { promptTokenCount: 1, candidatesTokenCount: 1, totalTokenCount: 2 },
      modelVersion: path.split('/').at(-1)?.split(':')[0],
    });
    if (path.endsWith(':streamGenerateContent')) {
      response.writeHead(200, { 'content-type': 'text/event-stream', 'cache-control': 'no-cache' });
      response.end('data: ' + answer + '\n\n');
      return;
    }
    response.writeHead(200, { 'content-type': 'application/json' });
    response.end(answer);
  });
  endpoint.listen(0, '127.0.0.1');
  await once(endpoint, 'listening');
  const address = endpoint.address();
  assert.ok(address && typeof address === 'object');
  return {
    prompts,
    environment: {
      GEMINI_API_KEY: 'stand-in-key',
      GOOGLE_GEMINI_BASE_URL: 'http://127.0.0.1:' + address.port,
    },
    close() {
      endpoint.close();
      endpoint.closeAllConnections();
    },
  };
}

//endregion
