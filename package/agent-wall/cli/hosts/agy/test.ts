/**
 * Run Antigravity CLI in an empty container home with only a local model stand-in.
 * The second prompt tests pending notices at a real model invocation, leaving idle wake unclaimed.
 *
 * @module
 */
import { strict as assert } from 'node:assert';
import { execFileSync, spawn } from 'node:child_process';
import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import { constants, copyFileSync, mkdirSync, mkdtempSync } from 'node:fs';
import { homedir, networkInterfaces } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import { test } from 'node:test';
import { startGemini } from './local-gemini-responses.ts';

//region Local fixtures and actual wall sends from outside the agent

/** Leave any pre-existing Antigravity configuration alone. */
function installHooks() {
  assert.equal(process.env.AW_INTEGRATION_TEST, '1', 'Use the isolated agent wall test container');
  assert.ok(Object.values(networkInterfaces()).flat().every(address => address?.internal),
    'Only loopback interfaces are allowed');
  const home = mkdtempSync(join(homedir(), 'agy-wall-'));
  const directory = join(home, '.gemini', 'config');
  mkdirSync(directory, { recursive: true });
  copyFileSync(join(import.meta.dirname, 'hooks.json'), join(directory, 'hooks.json'), constants.COPYFILE_EXCL);
  return home;
}

/** Each notice must carry its reference without leaking the associated body. */
function send(targets: string[]) {
  const body = 'Private-to-the-inbox marker ' + randomUUID();
  const saved = execFileSync('aw', ['send', ...targets, '--', body], { encoding: 'utf8' });
  const match = /Saved #(\d+)/.exec(saved);
  assert.ok(match, saved);
  return { body, reference: '[wall] peer post #' + match[1] + ' · aw read ' + match[1] };
}

//endregion

//region Exercise the native hooks using the installed CLI

test('Antigravity receives pending group and direct notices on the next model call', async () => {
  const home = installHooks();
  process.env.HOME = home;
  process.env.AGY_CLI_DISABLE_AUTO_UPDATE = '1';
  execFileSync('agy', ['plugin', 'validate', '--strict', import.meta.dirname], { stdio: 'inherit' });
  const host = await startGemini();
  const env = {
    ...process.env,
    ...host.environment,
  };
  const child = spawn('agy', [
    '--no-server', '--input-format', 'stream-json', '--output-format', 'stream-json',
    '--settings', JSON.stringify({ modelProvider: 'gemini' }),
  ], { env, cwd: home, stdio: ['pipe', 'pipe', 'inherit'] });
  const closed = once(child, 'close');
  // A missing response would otherwise leave both peers waiting for input.
  const deadline = setTimeout(() => child.kill('SIGKILL'), 60_000);
  const events = createInterface({ input: child.stdout });
  const control = 'Independent next prompt ' + randomUUID();
  const ask = function prompt(content: string) {
    child.stdin.write(JSON.stringify({ event: 'user', message: { content } }) + '\n');
  };
  const posts: ReturnType<typeof send>[] = [];
  let turn = 0;
  try {
    ask('Start a local session.');
    for await (const line of events) {
      const event = JSON.parse(line);
      if (event.event !== 'result') continue;
      assert.notEqual(event.result.status, 'ERROR', JSON.stringify(event.result));
      turn += 1;
      if (turn === 1) {
        const id = event.result.conversation_id ?? event.conversation_id;
        assert.ok(id, 'The CLI did not report its conversation ID');
        const live = JSON.parse(execFileSync('aw', ['who', '--json'], { encoding: 'utf8' }));
        assert.ok(live.some((row: { id: string; agent: string }) => row.id === id && row.agent === 'agy'),
          JSON.stringify(live));
        posts.push(send([]), send(['@agy', '@everyone']), send(['@' + id]));
        ask(control);
        continue;
      }
      assert.equal(turn, 2);
      const prompt = host.prompts.find(value => value.includes(control));
      assert.ok(prompt, 'The second prompt did not reach the loopback provider');
      for (const entry of posts) assert.ok(!prompt.includes(entry.body), 'A notice leaked the post body');
      assert.ok(!prompt.includes(posts[0].reference), 'A plain post produced a notice');
      for (const entry of posts.slice(1))
        assert.ok(prompt.includes(entry.reference), 'Missing ' + entry.reference);
      child.stdin.end();
    }
    const [status, signal] = await closed;
    assert.equal(status, 0, 'Antigravity stopped after turn ' + turn + ' with signal ' + signal);
    assert.equal(turn, 2);
  }
  finally {
    clearTimeout(deadline);
    events.close();
    if (child.exitCode === null && !child.signalCode) child.kill('SIGKILL');
    host.close();
  }
});

//endregion
