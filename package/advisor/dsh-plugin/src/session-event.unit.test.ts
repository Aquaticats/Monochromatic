/**
 Unit tests for the Advisor session-event accounting sink.
 */

import { pluginRecordOf, } from '@deepseek-ai/dsh-session-store';
import { validateStoredEvents, } from '@deepseek-ai/dsh-session-persistence';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { appendAdvisorOperationRecord, } from '../dist/final/node/index.mjs';
import { advisorTestSession, } from './session-test-fixture.ts';

/**
 Argument shape of the session-event accounting sink.
 */
type AppendRecordOptions = Parameters<typeof appendAdvisorOperationRecord>[0];

await describe({
  name: appendAdvisorOperationRecord.name,
  children: [
    it({
      name: 'appends the operation as an ignorable plugin record every reader may skip',
      fn: async () => {
        await using cleanup = new AsyncDisposableStack();
        const session = await advisorTestSession({
          cleanup,
          name: 'session-advisor-operation-record-test',
        },);
        const operation = {
          id: 'op-1',
        } as unknown as AppendRecordOptions['operation'];
        appendAdvisorOperationRecord({
          session,
          operation,
        },);
        const events = await session.readEvents();
        validateStoredEvents(session.header, [...events,],);

        expect(events,).toHaveLength(1,);
        const [event] = events;
        expect(event
          ?.type,).toBe('plugin:advisor/operation',);
        expect(event
          ?.ignorable,).toBe(true,);

        const record = event === undefined
          ? undefined
          : pluginRecordOf(event,);
        expect(record
          ?.type,).toBe('plugin:advisor/operation',);
        expect(record
          ?.data,).toEqual(operation,);
      },
    },),
  ],
},);
