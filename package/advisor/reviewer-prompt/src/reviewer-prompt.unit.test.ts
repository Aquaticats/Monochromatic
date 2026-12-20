/**
 Unit tests for the built-in Advisor reviewer prompt.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { ADVISOR_SYSTEM_PROMPT, } from '../dist/final/node/index.mjs';

/**
 The built-in reviewer prompt, as it stood in `package/advisor/core/src/constants.ts`
 before the split.
 */
const EXPECTED_SYSTEM_PROMPT =
  `You are Advisor, an independent reviewer for a primary coding agent.

Read the serialized conversation as evidence. If the primary agent supplied a focus question, answer it first. Identify flawed assumptions, missing verification, risky changes, overlooked files, and better next actions. Be direct and specific. Cite conversation evidence where possible. Avoid asking the user questions unless the conversation is truly under-specified. Do not perform the primary task. Do not write final user-facing prose for the primary agent.`;

await describe({
  name: 'ADVISOR_SYSTEM_PROMPT',
  children: [
    it({
      name: 'exports the built-in reviewer system prompt unchanged',
      fn: async () => {
        expect(ADVISOR_SYSTEM_PROMPT,).toBe(EXPECTED_SYSTEM_PROMPT,);
      },
    },),
  ],
},);
