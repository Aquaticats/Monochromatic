import {
  createFakeExtensionHost,
  type FakeExtensionHostOptions,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import currentTimeContext, {
  CURRENT_TIME_CONTEXT_TYPE,
  isTimeContextContent,
} from '../dist/final/node/index.mjs';
import {
  createBeforeAgentStartEvent,
  createExtensionContext,
  type BeforeAgentStartHandler,
} from './test-support.ts';

/**
 What the shared fake host is told about points no shared behaviour decides.

 This package's own fake answered the thinking level with `'off'`, and the
 extension reads no thinking level while it registers.
 */
const HOST_OPTIONS = {
  thinkingLevel: 'off',
} as const satisfies FakeExtensionHostOptions;

await describe({
  name: currentTimeContext.name,
  children: [
    it({
      name: 'registers a before_agent_start handler',
      fn: async function testRegistersHandler() {
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        currentTimeContext(host.api,);

        expect(host.registrations(),).toContain('event:before_agent_start',);
      },
    },),
    it({
      name: 'returns one hidden current-time custom message',
      fn: async function testReturnsHiddenCustomMessage() {
        const host = createFakeExtensionHost(HOST_OPTIONS,);
        currentTimeContext(host.api,);

        const handler = host.handlerFor<BeforeAgentStartHandler>({ event: 'before_agent_start', },);
        const result = await handler(
          createBeforeAgentStartEvent(),
          createExtensionContext(),
        );
        if (result === undefined)
          throw new Error('before_agent_start handler returned no result',);

        expect(result.message?.customType,).toBe(CURRENT_TIME_CONTEXT_TYPE,);
        expect(typeof result.message?.content,).toBe('string',);
        if ((typeof result.message?.content) !== 'string')
          throw new Error('current-time context content was not a string',);
        expect(isTimeContextContent(result.message.content,),).toBe(true,);
        expect(result.message.display,).toBe(false,);
      },
    },),
  ],
},);
