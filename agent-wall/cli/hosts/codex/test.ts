/** Real Codex over a private Unix socket, with an isolated home and local Responses API. */
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { copyFileSync, existsSync, mkdtempSync, watch, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { homedir, networkInterfaces } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { connectCodex } from './app-server.ts';

//region Local Responses model

type Input = { type: string; namespace?: string; name?: string; output?: string };

function responses(requests: Input[][]) {
  return createServer(async (req, res) => {
    if (req.url !== '/v1/responses') {
      res.writeHead(404).end();
      return;
    }
    const chunks: Buffer[] = [];
    for await (const chunk of req)
      chunks.push(chunk);
    requests.push(JSON.parse(Buffer.concat(chunks).toString()).input);
    const id = randomUUID();
    const usage = { input_tokens: 0, output_tokens: 0, total_tokens: 0 };
    const events = [
      { type: 'response.created', response: { id } },
      {
        type: 'response.output_item.done',
        item: {
          type: 'message', role: 'assistant', id: randomUUID(),
          content: [{ type: 'output_text', text: 'Local model completed.' }],
        },
      },
      { type: 'response.completed', response: { id, usage } },
    ];
    res.writeHead(200, { 'content-type': 'text/event-stream', connection: 'close' });
    for (const event of events)
      res.write('data: ' + JSON.stringify(event) + '\n\n');
    res.end();
  });
}

//endregion Local Responses model

//region Drive real hooks and the second app-server client used for direct mentions

function post(targets: string[]) {
  const body = 'Inbox only ' + randomUUID();
  const saved = execFileSync('aw', ['send', ...targets, '--', body], { encoding: 'utf8' });
  const match = /Saved #(\d+)/u.exec(saved);
  assert.ok(match, saved);
  return { body, reference: `[wall] peer post #${match[1]} · aw read ${match[1]}` };
}

type Client = Awaited<ReturnType<typeof connectCodex>>;

async function finish(client: Client) {
  for (;;) {
    const event = await client.next();
    if (event.method === 'error')
      throw new Error(JSON.stringify(event.params));
    if (event.method === 'turn/completed') {
      assert.equal(event.params.turn.status, 'completed', JSON.stringify(event.params));
      return;
    }
  }
}

async function exercise({ client, cwd, requests }: { client: Client; cwd: string; requests: Input[][] }) {
  // Trust only the copied fixture commands, in this newly created Codex home.
  const inventory = await client.call('hooks/list', { cwds: [cwd] });
  const trust: Record<string, { trusted_hash: string }> = {};
  const expected = ['SessionStart', 'UserPromptSubmit', 'PostToolUse', 'SessionEnd'];
  for (const event of expected) {
    const hook = inventory.data[0].hooks.find((item: { command: string }) =>
      item.command === 'aw hook codex ' + event);
    assert.ok(hook?.currentHash, 'Missing aw hook codex ' + event);
    trust[hook.key] = { trusted_hash: hook.currentHash };
  }
  await client.call('config/batchWrite', {
    edits: [{ keyPath: 'hooks.state', value: trust, mergeStrategy: 'upsert' }],
    reloadUserConfig: true,
  });
  const { thread } = await client.call('thread/start', { cwd });
  const threadId = thread.id;
  async function prompt(text: string) {
    await client.call('turn/start', { threadId, input: [{ type: 'text', text }] });
    await finish(client);
  }
  await prompt('Open the fixture session.');
  const who = JSON.parse(execFileSync('aw', ['who', '--json'], { encoding: 'utf8' }));
  assert.ok(who.some((row: { id: string; agent: string }) =>
    row.id === threadId && row.agent === 'codex'), JSON.stringify(who));
  const quiet = post([]);
  const group = post(['@codex', '@everyone']);
  const control = 'User prompt ' + randomUUID();
  await prompt(control);
  const second = JSON.stringify(requests.at(-1));
  assert.ok(second.includes(control), 'A group mention started a turn without the user prompt.');
  assert.ok(second.includes(group.reference), 'The user prompt lacked the group notice.');
  assert.ok(!second.includes(quiet.reference), 'A quiet post produced a notice.');
  const beforeDirect = requests.length;
  const direct = post(['@everyone', '@' + threadId, '@codex']);
  await finish(client);
  assert.equal(requests.length, beforeDirect + 1);
  const outputs = requests.at(-1)?.filter(item =>
    item.type === 'function_call_output' && item.namespace === 'agent_wall' && item.name === 'notice');
  assert.deepEqual(outputs?.map(item => item.output), [direct.reference]);
  for (const entry of [quiet, group, direct])
    assert.ok(!JSON.stringify(requests).includes(entry.body), 'The post body leaked to the model.');
}

//endregion Drive real hooks

test('Codex receives a group reference on a prompt and a direct wake as tool output', async context => {
  assert.equal(process.env.AW_INTEGRATION_TEST, '1');
  assert.equal(process.cwd(), '/work');
  assert.ok(Object.values(networkInterfaces()).flat().every(item => item?.internal));
  const cwd = mkdtempSync(join(homedir(), 'codex-'));
  const socket = join(cwd, 'aw.sock');
  const requests: Input[][] = [];
  const model = responses(requests);
  // The provider must also close if preparing the client or its socket fails.
  context.after(() => {
    model.closeAllConnections();
    model.close();
  });
  model.listen(0, '127.0.0.1');
  await once(model, 'listening');
  const address = model.address();
  assert.ok(address && typeof address !== 'string');
  writeFileSync(join(cwd, 'config.toml'), [
    "model = 'fixture'",
    "model_provider = 'local-fixture'",
    "approval_policy = 'never'",
    "sandbox_mode = 'read-only'",
    '[model_providers.local-fixture]',
    "name = 'Local fixture'",
    `base_url = 'http://127.0.0.1:${address.port}/v1'`,
    "wire_api = 'responses'",
    '[features]',
    'hooks = true',
    'multi_agent_v2 = false',
    'wake_on_agent_messages = false',
  ].join('\n'));
  copyFileSync(join(import.meta.dirname, 'hooks.json'), join(cwd, 'hooks.json'));
  const watcher = watch(cwd);
  context.after(() => watcher.close());
  const child = spawn('codex', ['--no-daemon', 'app-server', '--listen', 'unix://' + socket], {
    cwd, stdio: ['pipe', 'inherit', 'inherit'],
    env: { ...process.env, CODEX_HOME: cwd, AW_CODEX_SOCKET: socket },
  });
  const exited = once(child, 'close');
  const controller = new AbortController();
  child.once('exit', () => controller.abort());
  const deadline = setTimeout(() => child.kill('SIGKILL'), 60_000);
  let client: Client | undefined;
  try {
    while (!existsSync(socket))
      await once(watcher, 'change', { signal: controller.signal });
    client = await connectCodex({ path: socket, experimentalApi: true });
    await exercise({ client, cwd, requests });
  }
  finally {
    client?.close();
    if (child.exitCode === null && !child.signalCode) {
      child.stdin.end();
      child.kill('SIGTERM');
    }
    await exited;
    clearTimeout(deadline);
  }
});
