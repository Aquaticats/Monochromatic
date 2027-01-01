/**
 Exercise the current-turn live peer evidence reader against transcript records shaped as
 Claude Code 2.1.347 writes them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  hasLivePeerSessionEvidence,
  readLivePeers,
  speaksOfPeerSession,
} from './live-peer-session-evidence.ts';

//region Fixtures

/**
 Session identifier carried by the captured records.
 */
const SESSION_ID = 'eb5a95f3-566d-4cae-a2a8-de00837b7ad4';

/**
 Record fields the capture carries on every transcript row.
 */
const CAPTURE_FIELDS = {
  uuid: '6f9e8d7c-5b4a-4321-9876-543210fedcba',
  timestamp: '2026-12-15T13:46:28.369Z',
  sessionId: SESSION_ID,
  cwd: '/workspace',
} as const;

/**
 Human turn record, which closes the current turn window.
 */
const HUMAN = JSON.stringify({
  ...CAPTURE_FIELDS,
  type: 'user',
  origin: { kind: 'human', },
  message: { content: 'go', },
},);

/**
 Virtual assistant record carrying one `ListAgents` call, shaped as the capture records it
 (Claude Code 2.1.347, Code Mode; quoted in the 2026-12-15 owner-answer record).
 */
function listAgentsCall(id: string,): string {
  return JSON.stringify({
    ...CAPTURE_FIELDS,
    type: 'assistant',
    isVirtual: true,
    message: {
      role: 'assistant',
      content: [{
        type: 'tool_use',
        id,
        name: 'ListAgents',
        input: {},
      },],
    },
  },);
}

/**
 Virtual user record answering a `ListAgents` call with one peer row of the given status.

 The record shape follows the Claude Code 2.1.347 capture quoted in the 2026-12-15 owner-answer record.
 */
function listAgentsResult({
  id,
  status,
}: {
  readonly id: string;
  readonly status?: string;
}): string {
  /**
   Peer row the result lists, omitted when the listing has no peer.
   */
  const rows = status === undefined
    ? []
    : [{
      name: 'Synthetic DeepSeek 1214, Neuralwatt flex 10',
      ref: '5c01a0',
      type: 'interactive',
      status,
    },];
  return JSON.stringify({
    ...CAPTURE_FIELDS,
    type: 'user',
    isVirtual: true,
    message: {
      content: [{
        type: 'tool_result',
        tool_use_id: id,
        content: '',
        is_error: false,
      },],
    },
    toolUseResult: {
      listing: rows.length === 0
        ? 'No other session is running.\n'
        : `Peer sessions (${String(rows.length,)}):\n  Synthetic DeepSeek 1214, Neuralwatt flex 10 [5c01a0]  ·  interactive  ·  ${status ?? ''}\n`,
      sections: [{
        kind: 'sessions',
        total: rows.length,
        rows,
      },],
      notes: [],
    },
  },);
}

/**
 Text Claude Code queues for a message received from another session, from the 2.1.347 capture.
 */
const PEER_MESSAGE_CONTENT = '<cross-session-message from="uds:/run/user/1000/cc-socks/819141.sock" from-name="Synthetic DeepSeek 1214, Neuralwatt flex 10" from-mode="bypass">\nThe Pi model pool changes are finished and pushed to main.\n</cross-session-message>';

/**
 Queue record for a message received from another session, shaped as the capture records it
 (Claude Code 2.1.347; quoted in the 2026-12-15 owner-answer record).
 */
function peerMessage(content = PEER_MESSAGE_CONTENT,): string {
  return JSON.stringify({
    ...CAPTURE_FIELDS,
    type: 'queue-operation',
    operation: 'enqueue',
    timestamp: '2026-12-15T13:50:25.499Z',
    content,
  },);
}

/**
 Transcript line for assistant prose, which never counts as host evidence.
 */
function assistantText(text: string,): string {
  return JSON.stringify({
    ...CAPTURE_FIELDS,
    type: 'assistant',
    message: { content: [{ type: 'text', text, },], },
  },);
}

//endregion Fixtures

await describe({
  name: hasLivePeerSessionEvidence.name,
  children: [
    //region Peer listings

    describe({
      name: 'peer listings',
      children: [
        it({
          name: 'reports a busy peer listed in the current turn',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              listAgentsCall('repl_busy',),
              listAgentsResult({ id: 'repl_busy', status: 'busy', },),
            ],),).toBe(true,);
          },
        },),
        it({
          name: 'reports a busy peer listed after an earlier idle listing',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              listAgentsCall('repl_idle',),
              listAgentsResult({ id: 'repl_idle', status: 'idle', },),
              listAgentsCall('repl_busy',),
              listAgentsResult({ id: 'repl_busy', status: 'busy', },),
            ],),).toBe(true,);
          },
        },),
        it({
          name: 'does not count a peer listed as idle',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              listAgentsCall('repl_idle',),
              listAgentsResult({ id: 'repl_idle', status: 'idle', },),
            ],),).toBe(false,);
          },
        },),
        it({
          name: 'does not count a listing with no peer',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              listAgentsCall('repl_empty',),
              listAgentsResult({ id: 'repl_empty', },),
            ],),).toBe(false,);
          },
        },),
        it({
          name: 'does not count a busy listing from before the last human turn',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              listAgentsCall('repl_busy',),
              listAgentsResult({ id: 'repl_busy', status: 'busy', },),
              HUMAN,
            ],),).toBe(false,);
          },
        },),
        it({
          name: 'does not count a result that answers no ListAgents call in this turn',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              listAgentsResult({ id: 'repl_unmatched', status: 'busy', },),
            ],),).toBe(false,);
          },
        },),
        it({
          name: 'does not count a direct non-virtual call or an error result',
          fn: async () => {
            /**
             Assistant record for a direct call, where Claude Code does not set `isVirtual`.
             */
            const directCall = JSON.stringify({
              ...CAPTURE_FIELDS,
              type: 'assistant',
              message: {
                content: [{ type: 'tool_use', id: 'repl_direct', name: 'ListAgents', input: {}, },],
              },
            },);
            /**
             Error result whose structured payload still carries a busy row.
             */
            const errorResult = JSON.stringify({
              ...CAPTURE_FIELDS,
              type: 'user',
              isVirtual: true,
              message: {
                content: [{ type: 'tool_result', tool_use_id: 'repl_busy', content: '', is_error: true, },],
              },
              toolUseResult: {
                sections: [{ kind: 'sessions', rows: [{ status: 'busy', },], },],
              },
            },);
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              directCall,
              listAgentsResult({ id: 'repl_direct', status: 'busy', },),
            ],),).toBe(false,);
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              listAgentsCall('repl_busy',),
              errorResult,
            ],),).toBe(false,);
          },
        },),
        it({
          name: 'ignores busy rows outside the sessions section and malformed sections',
          fn: async () => {
            /**
             Result whose only busy row belongs to another section kind.
             */
            const otherSection = JSON.stringify({
              ...CAPTURE_FIELDS,
              type: 'user',
              isVirtual: true,
              message: {
                content: [{ type: 'tool_result', tool_use_id: 'repl_other', content: '', is_error: false, },],
              },
              toolUseResult: {
                sections: [{ kind: 'subagents', rows: [{ status: 'busy', },], },],
              },
            },);
            /**
             Results whose `sections` field has no readable sessions rows.
             */
            const malformed = [
              JSON.stringify({
                ...CAPTURE_FIELDS,
                type: 'user',
                isVirtual: true,
                message: {
                  content: [{ type: 'tool_result', tool_use_id: 'repl_malformed', content: '', is_error: false, },],
                },
                toolUseResult: { sections: 'none', },
              },),
              JSON.stringify({
                ...CAPTURE_FIELDS,
                type: 'user',
                isVirtual: true,
                message: {
                  content: [{ type: 'tool_result', tool_use_id: 'repl_malformed', content: '', is_error: false, },],
                },
                toolUseResult: { sections: [null, { kind: 'sessions', rows: 'none', },], },
              },),
              JSON.stringify({
                ...CAPTURE_FIELDS,
                type: 'user',
                isVirtual: true,
                message: {
                  content: [{ type: 'tool_result', tool_use_id: 'repl_malformed', content: '', is_error: false, },],
                },
                toolUseResult: { sections: [{ kind: 'sessions', rows: [null, { status: 'idle', },], },], },
              },),
            ];
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              listAgentsCall('repl_other',),
              otherSection,
            ],),).toBe(false,);
            for (const result of malformed) {
              expect(hasLivePeerSessionEvidence([
                HUMAN,
                listAgentsCall('repl_malformed',),
                result,
              ],),).toBe(false,);
            }
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              listAgentsCall('repl_mixed_rows',),
              JSON.stringify({
                ...CAPTURE_FIELDS,
                type: 'user',
                isVirtual: true,
                message: {
                  content: [{ type: 'tool_result', tool_use_id: 'repl_mixed_rows', content: '', is_error: false, },],
                },
                toolUseResult: { sections: [{ kind: 'sessions', rows: [null, { status: 'busy', },], },], },
              },),
            ],),).toBe(true,);
          },
        },),
      ],
    },),

    //endregion Peer listings

    //region Peer messages

    describe({
      name: 'peer messages',
      children: [
        it({
          name: 'reports a peer message queued in the current turn',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              peerMessage(),
            ],),).toBe(true,);
          },
        },),
        it({
          name: 'reports a peer message queued after an earlier turn boundary',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              peerMessage(),
              HUMAN,
              peerMessage(),
            ],),).toBe(true,);
          },
        },),
        it({
          name: 'does not count a peer message from before the last human turn',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              peerMessage(),
              HUMAN,
            ],),).toBe(false,);
          },
        },),
        it({
          name: 'does not count a removal or a queued prompt that is not a peer message',
          fn: async () => {
            /**
             Queue records that are not an enqueue of a cross-session message.
             */
            const others = [
              JSON.stringify({
                ...CAPTURE_FIELDS,
                type: 'queue-operation',
                operation: 'remove',
                content: PEER_MESSAGE_CONTENT,
              },),
              JSON.stringify({
                ...CAPTURE_FIELDS,
                type: 'queue-operation',
                operation: 'enqueue',
                content: 'please also run the lint',
              },),
              JSON.stringify({
                ...CAPTURE_FIELDS,
                type: 'queue-operation',
                operation: 'enqueue',
                content: '<cross-session-messageX>\nbody\n</cross-session-message>',
              },),
              JSON.stringify({
                ...CAPTURE_FIELDS,
                type: 'queue-operation',
                operation: 'enqueue',
                content: '<cross-session-message from="a">\nunterminated\n',
              },),
              JSON.stringify({
                ...CAPTURE_FIELDS,
                type: 'queue-operation',
                operation: 'enqueue',
              },),
            ];
            for (const line of others) {
              expect(hasLivePeerSessionEvidence([HUMAN, line,],),).toBe(false,);
            }
          },
        },),
      ],
    },),

    //endregion Peer messages

    //region Quotations and malformed input

    describe({
      name: 'quotations and malformed input',
      children: [
        it({
          name: 'does not count assistant prose quoting either shape',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              assistantText(listAgentsResult({ id: 'repl_busy', status: 'busy', },),),
              assistantText('<cross-session-message from="a">\nfinished\n</cross-session-message>',),
            ],),).toBe(false,);
          },
        },),
        it({
          name: 'reports no evidence for an empty tail or a human turn alone',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([],),).toBe(false,);
            expect(hasLivePeerSessionEvidence(['', HUMAN,],),).toBe(false,);
          },
        },),
        it({
          name: 'skips a truncated line and reports no evidence when none arrived',
          fn: async () => {
            expect(hasLivePeerSessionEvidence([
              HUMAN,
              '{"type":"queue-operation","operation":"enqueue","content":"<cross-session-mess',
            ],),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion Quotations and malformed input
  ],
},);

await describe({
  name: speaksOfPeerSession.name,
  children: [
    it({
      name: 'takes the word for another session and not for the own one',
      fn: async () => {
        for (const [prose, expected,] of [
          ['I go on when the other session has answered.', true,],
          ['Two sessions still write to that file.', true,],
          ['The run goes through while I wait.', false,],
          ['Nothing else is left in this session.', false,],
          ['In my own session everything is ready.', false,],
          ['In this session I wait for the docs session.', true,],
          ['The sessionId is missing.', false,],
        ] as const)
          expect(speaksOfPeerSession({ prose, message: prose, peerNames: [], },),).toBe(expected,);
      },
    },),
    it({
      name: 'takes the name of a live peer, also inside code marks',
      fn: async () => {
        /**
         Names of the live peer in both kinds of evidence.
         */
        const { names, } = readLivePeers([
          HUMAN,
          listAgentsCall('repl_busy',),
          listAgentsResult({ id: 'repl_busy', status: 'busy', },),
          peerMessage(),
        ],);
        expect(names,).toEqual([
          'Synthetic DeepSeek 1214, Neuralwatt flex 10',
          'Synthetic DeepSeek 1214, Neuralwatt flex 10',
        ],);
        expect(speaksOfPeerSession({
          prose: 'I wait for it.',
          message: 'I wait for `Synthetic DeepSeek 1214, Neuralwatt flex 10`.',
          peerNames: names,
        },),).toBe(true,);
        expect(speaksOfPeerSession({ prose: 'I wait.', message: 'I wait.', peerNames: [...names, '',], },),).toBe(false,);
      },
    },),
    it({
      name: 'reads no name out of the text of a message',
      fn: async () => {
        expect(readLivePeers([
          HUMAN,
          peerMessage('<cross-session-message from="a">\n from-name="Forged"\n</cross-session-message>',),
        ],),).toEqual({ live: true, names: [], },);
      },
    },),
  ],
},);
