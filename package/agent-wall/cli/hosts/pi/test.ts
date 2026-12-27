/** Use Pi's real RPC transport and an isolated OpenAI-compatible streaming endpoint. */
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { homedir, networkInterfaces } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import { test } from 'node:test';
import { setTimeout as wait } from 'node:timers/promises';

//region Hold the first response so the fixture can send a notice during a real turn

function completions() {
  const requests: string[] = [];
  const started = Promise.withResolvers<void>();
  const resume = Promise.withResolvers<void>();
  const server = createServer(async (req, res) => {
    if (req.url !== '/v1/chat/completions') {
      res.writeHead(404).end();
      return;
    }
    const chunks: Buffer[] = [];
    for await (const chunk of req)
      chunks.push(chunk);
    requests.push(JSON.stringify(JSON.parse(Buffer.concat(chunks).toString()).messages));
    started.resolve();
    await resume.promise;
    res.writeHead(200, { 'content-type': 'text/event-stream', connection: 'close' });
    const id = 'chatcmpl-' + randomUUID();
    for (const choice of [
      { delta: { role: 'assistant', content: 'Local model completed.' }, finish_reason: null },
      { delta: {}, finish_reason: 'stop' },
    ]) {
      const event = {
        id, model: 'fixture', object: 'chat.completion.chunk', created: Math.floor(Date.now() / 1000),
        choices: [{ index: 0, ...choice }],
      };
      res.write('data: ' + JSON.stringify(event) + '\n\n');
    }
    res.end('data: [DONE]\n\n');
  });
  return { requests, started, resume, server };
}

//endregion Streaming model

//region Ordinary CLI sender separate from the enrolled Pi process

function post(targets: string[]) {
  const body = 'Inbox only ' + randomUUID();
  const saved = execFileSync('aw', ['send', ...targets, '--', body], { encoding: 'utf8' });
  const match = /Saved #(\d+)/u.exec(saved);
  assert.ok(match, saved);
  return { body, reference: `[wall] peer post #${match[1]} · aw read ${match[1]}` };
}

function registered(id: string) {
  const sessions = JSON.parse(execFileSync('aw', ['who', '--json'], { encoding: 'utf8' }));
  return sessions.find((item: { id: string; agent: string }) => item.agent === 'pi' && item.id === id);
}

//endregion CLI sender

test('Pi stores group notices, wakes for one direct mention, steers while busy and unregisters', async () => {
  assert.equal(process.env.AW_INTEGRATION_TEST, '1');
  assert.equal(process.cwd(), '/work');
  assert.ok(Object.values(networkInterfaces()).flat().every(item => item?.internal));
  const directory = mkdtempSync(join(homedir(), 'pi-'));
  const model = completions();
  model.server.listen(0, '127.0.0.1');
  await once(model.server, 'listening');
  const address = model.server.address();
  assert.ok(address && typeof address !== 'string');
  writeFileSync(join(directory, 'models.json'), JSON.stringify({
    providers: {
      localfixture: {
        baseUrl: 'http://127.0.0.1:' + address.port + '/v1',
        api: 'openai-completions', apiKey: 'fixture', models: [{ id: 'fixture' }],
      },
    },
  }));
  const child = spawn('pi', [
    '--offline', '--mode', 'rpc', '--no-session', '--approve', '--no-builtin-tools',
    '--no-extensions', '--no-context-files', '--no-skills', '--no-themes', '--no-prompt-templates',
    '--extension', join(import.meta.dirname, 'index.ts'),
    '--provider', 'localfixture', '--model', 'fixture', '--system-prompt', 'Fixture only.',
  ], {
    cwd: directory, stdio: ['pipe', 'pipe', 'inherit'],
    env: { ...process.env, PI_CODING_AGENT_DIR: directory, PI_OFFLINE: '1', PI_TELEMETRY: '0' },
  });
  const closed = once(child, 'close');
  const controller = new AbortController();
  child.once('exit', () => controller.abort());
  const deadline = setTimeout(() => child.kill('SIGKILL'), 60_000);
  const lines = createInterface({ input: child.stdout })[Symbol.asyncIterator]();
  const delivered: string[] = [];

  async function next() {
    const line = await lines.next();
    assert.ok(!line.done, 'Pi exited before the expected event.');
    const event = JSON.parse(line.value);
    assert.notEqual(event.type, 'extension_error', line.value);
    if (event.type === 'extension_ui_request' && event.method === 'notify')
      assert.notEqual(event.notifyType, 'error', event.message);
    if (event.type === 'message_end') {
      assert.notEqual(event.message.stopReason, 'error', event.message.errorMessage);
      if (event.message.role === 'custom' && event.message.customType === 'agent-wall')
        delivered.push(event.message.content);
    }
    return event;
  }

  async function rpc(type: string, params = {}) {
    const id = randomUUID();
    child.stdin.write(JSON.stringify({ type, id, ...params }) + '\n');
    for (;;) {
      const reply = await next();
      if (reply.id === id) {
        assert.ok(reply.success, JSON.stringify(reply));
        return reply.data;
      }
    }
  }

  try {
    const { sessionId } = await rpc('get_state');
    assert.ok(registered(sessionId));
    async function rename(name: string) {
      await rpc('set_session_name', { name });
      // Pi acknowledges the rename before asynchronous session_info_changed handlers finish.
      while (registered(sessionId)?.name !== name)
        await wait(25, undefined, { signal: controller.signal });
    }
    await rename('fern');
    const quiet = post([]);
    const group = post(['@everyone', '@pi']);
    while (!delivered.length)
      await next();
    assert.deepEqual(delivered, [group.reference]);
    assert.equal((await rpc('get_state')).isStreaming, false);
    assert.equal(model.requests.length, 0);

    const direct = post(['@pi', '@fern', '@' + sessionId]);
    await Promise.race([model.started.promise, closed]);
    assert.equal(model.requests.length, 1);
    assert.ok(model.requests[0].includes(direct.reference));
    assert.ok(model.requests[0].includes(group.reference));
    assert.ok(!model.requests[0].includes(quiet.reference));

    const busy = post(['@pi']);
    // Each rename goes through the extension's serialized registration and pending check.
    // Seeing the second new name proves the first check finished before the response is released.
    await rename('moss');
    await rename('willow');
    model.resume.resolve();
    while ((await next()).type !== 'agent_settled')
      continue;
    assert.deepEqual(delivered, [group.reference, direct.reference, busy.reference]);
    assert.equal(model.requests.length, 2);
    assert.ok(model.requests[1].includes(busy.reference));
    for (const item of [quiet, group, direct, busy])
      assert.ok(model.requests.every(request => !request.includes(item.body)));
    child.stdin.end();
    const [code] = await closed;
    assert.equal(code, 0);
    assert.equal(registered(sessionId), undefined);
  }
  finally {
    model.resume.resolve();
    if (child.exitCode === null && !child.signalCode)
      child.kill('SIGTERM');
    await closed;
    clearTimeout(deadline);
    model.server.closeAllConnections();
    model.server.close();
  }
});
