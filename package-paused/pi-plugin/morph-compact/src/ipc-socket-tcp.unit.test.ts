/**
 Tests for TCP localhost IPC
 ({@link createOneShotTcpServer}, {@link readFromTcpSocket}).
 
 @module
 */

import { execFile, } from 'node:child_process';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  createOneShotTcpServer,
  type OneShotTcpServerResult,
  readFromTcpSocket,
} from './ipc-socket-tcp.ts';

/**
 Payload the child-process probe reads before it is expected to exit.
 */
const PROBE_TEXT = 'settled-read';

/**
 Milliseconds the child-process probe may live, far below the 10-second read
 timeout and far above the settle time of a successful read.
 */
const CHILD_EXIT_BUDGET_MS = 3_000;

/**
 Run a script that imports this module in a fresh process and return its output.

 The probe proves process-exit behaviour, which the reader's own timeout can
 only express through the event loop: a scheduled timer keeps the child alive.

 @param body - Script body appended after the module import

 @returns Trimmed child stdout

 @throws when the child exits non-zero or is killed at the exit budget
 */
async function runProbeChild(body: string,): Promise<string> {
  /**
   Module URL the probe script imports the reader under test from.
   */
  const moduleUrl = new URL(
    './ipc-socket-tcp.ts',
    import.meta.url,
  ).href;
  /**
   Complete probe script: import the module, then run the caller's steps.
   */
  const script = `import * as moduleUnderTest from ${JSON.stringify(moduleUrl,)};\n`
    + body;
  const { stdout, } = await promisify(execFile,)(
    process.execPath,
    [
      '--input-type=module-typescript',
      '--eval',
      script,
    ],
    {
      cwd: fileURLToPath(new URL('.', import.meta.url,),),
      timeout: CHILD_EXIT_BUDGET_MS,
    },
  );
  return stdout.trim();
}

/** Wrap a TCP server result so `using` calls cleanup automatically. */
function usingTcpServer(
  result: OneShotTcpServerResult,
): Disposable & {
  address: string;
} {
  return {
    address: result.address,
    [Symbol.dispose]: result.cleanup,
  };
}

//region Reported address format

/**
 Loopback host every one-shot server binds, which is the whole host half of the
 address it reports.
 */
const LOOPBACK_HOST = '127.0.0.1';

/**
 The character between the host and the port of a reported address.
 */
const ADDRESS_PORT_SEPARATOR = ':';

/**
 Port texts the address assertion must accept and refuse, each with the verdict
 the pattern this file carried gave it.

 The accepted rows include a leading zero, a port above the TCP range and a
 single digit, because that pattern took a digit run of any length; narrowing
 them would change what the test means. The refused rows are the shapes it
 rejected, among them the ones a numeric conversion accepts by accident.
 */
const PORT_TEXT_VERDICTS: readonly {
  readonly text: string;
  readonly isPort: boolean;
}[] = [
  {
    text: '0',
    isPort: true,
  },
  {
    text: '1',
    isPort: true,
  },
  {
    text: '80',
    isPort: true,
  },
  {
    text: '43210',
    isPort: true,
  },
  {
    text: '65535',
    isPort: true,
  },
  {
    text: '65536',
    isPort: true,
  },
  {
    text: '065535',
    isPort: true,
  },
  {
    text: '',
    isPort: false,
  },
  {
    text: '12a',
    isPort: false,
  },
  {
    text: ' 12',
    isPort: false,
  },
  {
    text: '12 ',
    isPort: false,
  },
  {
    text: '1.5',
    isPort: false,
  },
  {
    text: '8.0',
    isPort: false,
  },
  {
    text: '1e3',
    isPort: false,
  },
  {
    text: '0x10',
    isPort: false,
  },
  {
    text: '-1',
    isPort: false,
  },
  {
    text: '+1',
    isPort: false,
  },
  {
    text: '12\n',
    isPort: false,
  },
  {
    text: '８０',
    isPort: false,
  },
  {
    text: '٨٠',
    isPort: false,
  },
];

/**
 Tells whether a value is a port text: a string of one or more ASCII digits.

 The pattern this replaces, `/^127\.0\.0\.1:\d+$/u`, read `\d` as the ASCII digit
 range alone and `$`, with no `m` flag, as the end of the input, so a port text is
 a non-empty run of `0` to `9` with nothing after it and no line terminator it may
 carry. A numeric conversion is no substitute: it accepts an empty text, a padded
 one, `1e3`, `0x10` and a signed one.

 `value` is `unknown` because the address assertion hands this straight to a
 matcher whose predicate takes an unknown value, and the narrow happens here.

 @param value - candidate port text, the part of an address after the separator

 @returns whether value is a string holding one or more ASCII digits

 @example
 ```ts
 isDecimalDigitRun('43210',); // true
 isDecimalDigitRun('',); // false
 ```
 */
function isDecimalDigitRun(value: unknown,): boolean {
  if (((typeof value) !== 'string') || (value.length === 0))
    return false;
  for (const character of value) {
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
}

/**
 Assert that an address a server reported names the loopback host and a port of
 one or more ASCII digits.

 The halves are asserted apart so a failure names the half that does not match,
 rather than reporting that a whole pattern found no match.

 @param address - host:port string a server reported
 */
function assertLoopbackHostPort(address: string,): void {
  /**
   Where the address stops naming the host and starts naming the port; a negative
   index when the address holds no separator at all.
   */
  const separatorIndex = address
    .lastIndexOf(ADDRESS_PORT_SEPARATOR,);
  /**
   Host half the address names, the whole address when it holds no separator.
   */
  const host = separatorIndex === (-1)
    ? address
    : address.slice(0, separatorIndex,);
  /**
   Port text after the separator, empty when the address holds none.
   */
  const portText = separatorIndex === (-1)
    ? ''
    : address.slice(separatorIndex + ADDRESS_PORT_SEPARATOR.length,);
  expect(host,).toBe(LOOPBACK_HOST,);
  expect(portText,).toSatisfy(isDecimalDigitRun,);
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: createOneShotTcpServer.name,
      children: [
        it({
          name: 'serves text to the first client connection',
          timeout: 15_000,
          fn: async () => {
            const text = 'compressed context via TCP';
            using server = usingTcpServer(await createOneShotTcpServer(text,),);

            const received = await readFromTcpSocket(server.address,);
            expect(received,).toBe(text,);
          },
        },),
        it({
          name: 'handles large text (100KB+)',
          timeout: 15_000,
          fn: async () => {
            const text = 'x'.repeat(150_000,);
            using server = usingTcpServer(await createOneShotTcpServer(text,),);

            const received = await readFromTcpSocket(server.address,);
            expect(received,).toBe(text,);
          },
        },),
        it({
          name: 'handles text with special characters',
          timeout: 15_000,
          fn: async () => {
            const text = 'hello\nworld\t"quotes" \'single\' $var \\slash\\';
            using server = usingTcpServer(await createOneShotTcpServer(text,),);

            const received = await readFromTcpSocket(server.address,);
            expect(received,).toBe(text,);
          },
        },),
        it({
          name: 'returns address in host:port format',
          fn: async () => {
            using server = usingTcpServer(await createOneShotTcpServer('test',),);

            assertLoopbackHostPort(server.address,);
          },
        },),
        it({
          name: 'closes server after serving one connection',
          timeout: 15_000,
          fn: async () => {
            const text = 'one-shot TCP data';
            using server = usingTcpServer(await createOneShotTcpServer(text,),);

            // First read succeeds
            const received = await readFromTcpSocket(server.address,);
            expect(received,).toBe(text,);

            // Wait a moment for server to close
            await new Promise(
              function delay(resolve,): void {
                setTimeout(resolve, 200,);
              },
            );

            // Second connection should fail: server is closed
            let secondReadErrored = false;
            try {
              await readFromTcpSocket(server.address,);
            }
            catch (error: unknown) {
              secondReadErrored = true;
              expect(error,).toBeDefined();
            }
            expect(secondReadErrored,).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: readFromTcpSocket.name,
      children: [
        it({
          name: 'round-trips data through TCP server',
          timeout: 15_000,
          fn: async () => {
            const text = 'round-trip via TCP';
            using server = usingTcpServer(await createOneShotTcpServer(text,),);

            const received = await readFromTcpSocket(server.address,);
            expect(received,).toBe(text,);
          },
        },),
        it({
          name: 'throws on connection to unavailable port',
          fn: async () => {
            let caught = false;
            try {
              await readFromTcpSocket('127.0.0.1:1',);
            }
            catch (error: unknown) {
              caught = true;
              expect(error,).toBeDefined();
            }
            expect(caught,).toBe(true,);
          },
        },),
        it({
          name: 'lets the reading process exit once the read settles',
          timeout: 15_000,
          fn: async () => {
            const childOutput = await runProbeChild(`
const { address } = await moduleUnderTest.createOneShotTcpServer(${JSON.stringify(PROBE_TEXT,)});
const text = await moduleUnderTest.readFromTcpSocket(address);
console.log(text);
`,);
            expect(childOutput,).toBe(PROBE_TEXT,);
          },
        },),
      ],
    },),
    describe({
      name: isDecimalDigitRun.name,
      children: [
        ...PORT_TEXT_VERDICTS.map(function mapPortText(verdict,) {
          return it({
            name: `${verdict.isPort ? 'accepts' : 'refuses'} ${JSON.stringify(verdict.text,)}`,
            fn: async () => {
              expect(isDecimalDigitRun(verdict.text,),).toBe(verdict.isPort,);
            },
          },);
        },),
        it({
          name: 'refuses a value that is no string',
          fn: async () => {
            expect(isDecimalDigitRun(43_210,),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
