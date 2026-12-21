/**
 Detached DSH session for testing Advisor's operation records without disk storage.
 @module
 */

import { Context, } from '@deepseek-ai/cordis';
import { SessionId, } from '@deepseek-ai/dsh-session';
import { PersistedSessionDataService, } from '@deepseek-ai/dsh-session-data-persisted';
import { Session, } from '@deepseek-ai/dsh-session-store';

/**
 Create a writable log with the same Session implementation as the host.

 @param cleanup - closes session data before disposing the host context

 @param name - identifies the test in a failed session validation

 @returns isolated session for appending and reading events

 @example
 ```ts
 await using cleanup = new AsyncDisposableStack();
 const session = await advisorTestSession({ cleanup, name: 'operation-record' });
 ```
 */
export async function advisorTestSession({
  cleanup,
  name,
}: {
  readonly cleanup: AsyncDisposableStack;
  readonly name: string;
}): Promise<Session> {
  /**
   Without a persistence backend the host keeps the log in memory.
   */
  const context = new Context();
  cleanup.defer(context
    .fiber
    .dispose,);
  /**
   Host service that builds and validates the current session header.
   */
  const service = new PersistedSessionDataService(context,);
  /**
   Writable data owned by the test until the last assertion finishes.
   */
  const data = await service.create(SessionId(name,),);
  cleanup.defer(async function closeSessionData(): Promise<void> {
    await data.close();
  },);
  return Session.fromData(
    data,
    { mode: 'create', },
  );
}
