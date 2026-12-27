/** Pi extension. The signal file is a hint. The wall service owns pending deliveries. */
import { execFile } from 'node:child_process';
import { watch, type FSWatcher } from 'node:fs';
import { basename, dirname, isAbsolute } from 'node:path';
import { promisify } from 'node:util';
import type { ExtensionAPI, ExtensionContext } from '@earendil-works/pi-coding-agent';

//region Wall protocol

const run = promisify(execFile);
const customType: number = 'agent-wall';
class WallError extends Error {}

async function wall(...args: string[]) {
  const { stdout } = await run('aw', args, { encoding: 'utf8' });
  return stdout.trimEnd();
}

type Notice = { readonly id: number; readonly wake: boolean };

function validNotice(entry: unknown): entry is Notice {
  return typeof entry === 'object' && entry !== null && 'id' in entry
    && typeof entry.id === 'number' && Number.isSafeInteger(entry.id) && entry.id > 0
    && 'wake' in entry && typeof entry.wake === 'boolean';
}

function reference({ id }: Notice) {
  return `[wall] peer post #${id} · aw read ${id}`;
}

//endregion Wall protocol

//region One watcher per loaded session, including reloads and forks

function listen({ pi, ctx }: { pi: ExtensionAPI; ctx: ExtensionContext }) {
  const id = ctx.sessionManager.getSessionId();
  let watcher: FSWatcher | undefined;
  let running: Promise<void> | undefined;
  let changed = false;
  let register = true;
  let closed = false;

  function report(error: unknown) {
    ctx.ui.notify(`Agent wall for Pi session ${id} failed. ${String(error)}. Run aw read to check the inbox.`, 'error');
  }

  async function drain() {
    while (changed && !closed) {
      changed = false;
      try {
        if (register || !watcher) {
          register = false;
          // An explicit empty name also clears an earlier name after a Pi rename.
          const name = ctx.sessionManager.getSessionName() ?? '';
          const file = await wall('register', 'pi', id, '--name', name,
            '--pid', String(process.pid), '--wake', 'file');
          if (!isAbsolute(file))
            throw new WallError('Expected an absolute path to the Pi signal file.');
          if (closed)
            return;

          // Watch the parent so atomic replacements of the signal file keep working.
          watcher?.close();
          watcher = watch(dirname(file), { persistent: false }, (_event, filename) => {
            if (!filename || filename === basename(file))
              void check();
          });
          watcher.on('error', error => {
            watcher?.close();
            watcher = undefined;
            report(error);
          });
        }

        // Recheck after installing the watch. A single signal can cover a whole burst.
        const notices: unknown = JSON.parse(await wall('pending', 'pi', id, '--json'));
        if (!Array.isArray(notices) || !notices.every(validNotice))
          throw new WallError('Expected post IDs and wake flags from aw pending.');
        if (closed || !notices.length)
          continue;

        // Omitting triggerTurn lets Pi steer a busy agent while keeping an idle agent asleep.
        // Setting it to false would hold a busy agent's notices until the run ends.
        const wake = notices.some(notice => notice.wake);
        pi.sendMessage({
          customType, content: notices.map(reference).join('\n'), display: true,
        }, { deliverAs: 'steer', ...(wake ? { triggerTurn: true } : {}) });

        // Pi's sendMessage returns void. This acknowledges handoff, never model consumption.
        await wall('ack', 'pi', id, ...notices.map(notice => String(notice.id)));
      }
      catch (error) {
        if (!watcher)
          register = true;
        report(error);
      }
    }
  }

  async function check(rename = false) {
    if (closed)
      return;
    register ||= rename;
    changed = true;
    if (running)
      return await running;
    running = drain();
    try {
      await running;
    }
    finally {
      running = undefined;
    }
  }

  async function close() {
    closed = true;
    watcher?.close();
    await running;
    try {
      await wall('unregister', 'pi', id);
    }
    catch (error) {
      report(error);
    }
  }

  return { check, close };
}

//endregion Session listener

export default function agentWall(pi: ExtensionAPI) {
  let session: ReturnType<typeof listen> | undefined;
  pi.on('session_start', async (_event, ctx) => {
    session = listen({ pi, ctx });
    await session.check();
  });
  pi.on('session_info_changed', async () => { await session?.check(true); });
  pi.on('before_agent_start', async () => { await session?.check(); });
  pi.on('session_shutdown', async () => {
    await session?.close();
    session = undefined;
  });
}
