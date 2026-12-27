/** Deliver only a wall reference to the owning, already running Codex thread. */
import { connectCodex } from './app-server.ts';

class WakeError extends Error {}

//region Validate all inputs before opening the socket

const [, , socketPath, threadId, notice] = process.argv;
const match = /^\[wall\] peer post #([1-9][0-9]*) · aw read ([1-9][0-9]*)$/u.exec(notice ?? '');
if (!socketPath || !threadId || !match || match[1] !== match[2])
  throw new WakeError('Expected a Codex socket, a thread ID and a wall reference with matching post IDs.');

//endregion Validate all inputs

//region Ask Codex to run the agent with a tool result, preserving peer attribution

const client = await connectCodex({ path: socketPath });
try {
  const { thread } = await client.call('thread/read', { threadId, includeTurns: false });
  if (thread.id !== threadId || !['active', 'idle'].includes(thread.status.type)
    || thread.canAcceptDirectInput === false)
    throw new WakeError(`Codex thread ${threadId} is unavailable for a direct notice.`);

  // A racing turn can receive this notice in the same turn. Only acceptance is guaranteed.
  const { turn } = await client.call('turn/start', {
    threadId,
    input: [],
    toolOutput: { namespace: 'agent_wall', name: 'notice', kind: 'toolResult', output: notice },
  });
  if (!turn.id || !['inProgress', 'completed'].includes(turn.status))
    throw new WakeError(`Codex did not confirm the notice for thread ${threadId}.`);
}
finally {
  client.close();
}

//endregion Request accepted by Codex
