/** A single Codex app-server client using its private Unix socket. */
import { randomUUID } from 'node:crypto';
import { once, on } from 'node:events';
import { createConnection } from 'node:net';
import { isAbsolute } from 'node:path';
import { WebSocket } from 'ws';

class AppServerError extends Error {}

//region Connect to an existing server without starting or resuming a session

export async function connectCodex({ path, experimentalApi = false }: { path: string; experimentalApi?: boolean }) {
  if (!isAbsolute(path))
    throw new AppServerError('Expected an absolute path to the owning Codex app-server socket.');

  // Supply the path directly to net. Colons and URL punctuation are valid filename characters.
  const socket = new WebSocket('ws://localhost/', {
    createConnection: () => createConnection({ path }),
  });
  await once(socket, 'open');
  const frames = on(socket, 'message', { close: ['close'] });

  async function next() {
    const frame = await frames.next();
    if (frame.done)
      throw new AppServerError('Codex disconnected before confirming the request.');
    return JSON.parse(frame.value[0].toString());
  }

  // Only one outstanding request. The server may interleave notifications with the reply.
  async function call(method: string, params: object) {
    const id = randomUUID();
    socket.send(JSON.stringify({ id, method, params }));
    for (;;) {
      const reply = await next();
      if (reply.id !== id)
        continue;
      if (reply.error)
        throw new AppServerError(`Codex ${method} failed. ${reply.error.message}`);
      return reply.result;
    }
  }

  try {
    await call('initialize', {
      clientInfo: { name: 'agent_wall', version: process.version },
      capabilities: { experimentalApi },
    });
    socket.send(JSON.stringify({ method: 'initialized' }));
    return { call, next, close: () => socket.close() };
  }
  catch (error) {
    socket.close();
    throw error;
  }
}

//endregion Connect to an existing server
