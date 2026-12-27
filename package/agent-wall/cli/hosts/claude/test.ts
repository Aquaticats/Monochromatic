/**
 * Exercise the installed Claude Code CLI and the packaged hooks in the disposable host test container.
 * The loopback server receives the model requests. No requests are forwarded.
 *
 * @module
 */
import { strict as assert } from 'node:assert';
import { execFileSync, spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { networkInterfaces } from 'node:os';
import { createInterface } from 'node:readline';
import { test } from 'node:test';
import { setTimeout as wait } from 'node:timers/promises';

//region Local Messages endpoint, capturing what the model would actually receive

/** Answer a turn with one text block and no tools. */
function messages(requests: string[]) {
  return createServer(async function handle(request, response) {
    if (request.method !== 'POST' || request.url?.split('?')[0] !== '/v1/messages') {
      response.writeHead(200, { 'content-type': 'application/json' });
      response.end('{}');
      return;
    }
    const chunks: Buffer[] = [];
    for await (const chunk of request) chunks.push(chunk);
    const body = JSON.parse(Buffer.concat(chunks).toString());
    requests.push(JSON.stringify(body.messages));
    const usage = { input_tokens: 1, output_tokens: 1 };
    const parts = [
      {
        type: 'message_start',
        message: {
          id: 'msg_' + randomUUID(),
          type: 'message',
          model: body.model,
          role: 'assistant',
          content: [],
          stop_reason: null,
          stop_sequence: null,
          usage,
        },
      },
      { type: 'content_block_start', index: 0, content_block: { type: 'text', text: '' } },
      { type: 'content_block_delta', index: 0, delta: { type: 'text_delta', text: 'Fixture response.' } },
      { type: 'content_block_stop', index: 0 },
      { type: 'message_delta', delta: { stop_reason: 'end_turn', stop_sequence: null }, usage },
      { type: 'message_stop' },
    ];
    response.writeHead(200, { 'content-type': 'text/event-stream', 'cache-control': 'no-cache' });
    for (const part of parts) response.write('event: ' + part.type + '\ndata: ' + JSON.stringify(part) + '\n\n');
    response.end();
  });
}

//endregion

//region Drive a real session from a separate sender

/** Post from the test runner, outside the process tree of the enrolled agent. */
function post(targets: string[]) {
  const body = 'Only in the shared inbox ' + randomUUID();
  const saved = execFileSync('aw', ['send', ...targets, '--', body], { encoding: 'utf8' });
  const match = /Saved #(\d+)/.exec(saved);
  assert.ok(match, saved);
  return { body, reference: '[wall] peer post #' + match[1] + ' · aw read ' + match[1] };
}

test('Claude keeps groups pending until a prompt and wakes for a direct mention', async () => {
  assert.equal(process.env.AW_INTEGRATION_TEST, '1', 'Use the isolated agent wall test container');
  assert.ok(Object.values(networkInterfaces()).flat().every(address => address?.internal),
    'Only loopback interfaces are allowed');
  execFileSync('claude', ['plugin', 'validate', '--strict', import.meta.dirname], { stdio: 'inherit' });
  const requests: string[] = [];
  const host = messages(requests);
  host.listen(0, '127.0.0.1');
  await once(host, 'listening');
  const address = host.address();
  assert.ok(address && typeof address === 'object');
  const id = randomUUID();
  const child = spawn('claude', [
    '--print', '--input-format', 'stream-json', '--output-format', 'stream-json', '--verbose',
    '--include-hook-events', '--session-id', id, '--model', 'haiku', '--plugin-dir', import.meta.dirname,
  ], {
    env: {
      ...process.env,
      ANTHROPIC_API_KEY: 'local-fixture',
      ANTHROPIC_BASE_URL: 'http://127.0.0.1:' + address.port,
      CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC: '1',
      DISABLE_AUTOUPDATER: '1',
    },
    stdio: ['pipe', 'pipe', 'inherit'],
  });
  const closed = once(child, 'close');
  // A broken watcher would leave the streaming client waiting on stdin forever.
  const deadline = setTimeout(() => child.kill('SIGKILL'), 60_000);
  const ask = function submit(content: string) {
    child.stdin.write(JSON.stringify({ type: 'user', message: { role: 'user', content } }) + '\n');
  };
  const control = 'Next user prompt ' + randomUUID();
  const events = createInterface({ input: child.stdout });
  const posts: ReturnType<typeof post>[] = [];
  let turn = 0;
  let wakes = 0;
  try {
    ask('Start a local session.');
    for await (const line of events) {
      const event = JSON.parse(line);
      if (event.subtype === 'hook_response' && event.hook_event === 'FileChanged' && event.exit_code === 2)
        wakes += 1;
      if (event.type !== 'result') continue;
      assert.equal(event.subtype, 'success', JSON.stringify(event));
      assert.equal(event.session_id, id);
      turn += 1;
      const latest = requests.at(-1);
      assert.ok(latest, 'The local Messages endpoint must receive the turn');
      for (const entry of posts) assert.ok(!latest.includes(entry.body), 'A notice leaked the post body');
      if (turn === 1) {
        const live = JSON.parse(execFileSync('aw', ['who', '--json'], { encoding: 'utf8' }));
        assert.ok(live.some((row: { id: string; agent: string }) => row.id === id && row.agent === 'claude'),
          JSON.stringify(live));
        posts.push(post([]), post(['@claude', '@everyone']));
        // Give a mistakenly signalled group wake a chance to arrive before the control prompt.
        const before = requests.length;
        await wait(1_000);
        assert.equal(requests.length, before, 'A quiet or group post started a turn');
        ask(control);
      }
      else if (turn === 2) {
        assert.ok(latest.includes(control), 'Expected the user prompt to start the second turn');
        assert.ok(!latest.includes(posts[0].reference), 'A plain post produced a notice');
        assert.ok(latest.includes(posts[1].reference), 'The group notice was missing from the prompt');
        assert.equal(wakes, 0);
        posts.push(post(['@everyone', '@' + id, '@claude']));
      }
      else {
        assert.equal(turn, 3, 'An overlapping mention caused a duplicate wake');
        assert.ok(latest.includes(posts[2].reference), 'The direct notice never reached the model');
        assert.equal(wakes, 1, 'Expected one FileChanged command to wake Claude');
        child.stdin.end();
      }
    }
    const [status, signal] = await closed;
    assert.equal(status, 0, 'Claude stopped after turn ' + turn + ' with signal ' + signal);
    assert.equal(turn, 3);
  }
  finally {
    clearTimeout(deadline);
    events.close();
    if (child.exitCode === null && !child.signalCode) child.kill('SIGKILL');
    host.closeAllConnections();
    host.close();
  }
});

//endregion
