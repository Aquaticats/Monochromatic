import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  sinks,
  type LogRecord,
} from '@monochromatic-dev/logger-core';

/**
 Sink factory under test, read from the built artifact's `sinks` namespace.
 */
const {
  createStderrSink,
} = sinks;

/**
 Builds a `LogRecord` with a fixed timestamp so the formatted output is stable
 across test runs.
 
 @param level - Severity level.
 
 @param message - Message body.
 
 @returns A complete `LogRecord`.
 */
function record(
  {
    level,
    message,
  }: {
    readonly level: LogRecord['level'];
    readonly message: string;
  },
): LogRecord {
  return {
    level,
    message,
    timestamp: 0,
  };
}

await describe({
  name: 'stderr sink',
  // Sequential because the tests change process environment values and spy a
  // process stream shared by the file.
  concurrency: 1,
  children: [
    it({
      name: 'verifies true when process stderr accepts writes',
      fn: async () => {
        expect(await createStderrSink().verify(),)
          .toBe(true,);
      },
    },),

    it({
      name: 'verifies false when process stderr write is unavailable',
      fn: async ({ sinon, },) => {
        sinon.stub(
          process.stderr,
          'write',
        )
          .value(undefined,);

        expect(await createStderrSink().verify(),)
          .toBe(false,);
      },
    },),

    it({
      name: 'writes an info record to stderr formatted as [level] [iso] message',
      fn: async ({ sinon, },) => {
        const sink = createStderrSink();
        const stderrSpy = sinon.stub(
          process.stderr,
          'write',
        );

        await sink.write(record({
          level: 'info',
          message: 'reason',
        },),);

        expect(stderrSpy.callCount,)
          .toBe(1,);
        expect(stderrSpy.firstCall.args[0],)
          .toBe('[info] [1970-01-01T00:00:00.000Z] reason\n',);
        expect(sink.flush,)
          .toBeUndefined();
      },
    },),

    it({
      name: 'silences debug and trace records unless verbose mode is enabled',
      fn: async ({ sinon, },) => {
        Reflect.deleteProperty(
          process.env,
          'MONOCHROMATIC_VERBOSE',
        );
        const sink = createStderrSink();
        const stderrSpy = sinon.stub(
          process.stderr,
          'write',
        );

        await sink.write(record({
          level: 'debug',
          message: 'hidden',
        },),);
        await sink.write(record({
          level: 'trace',
          message: 'also hidden',
        },),);

        expect(stderrSpy.callCount,)
          .toBe(0,);
      },
    },),

    it({
      name: 'writes debug records when verbose mode is enabled',
      fn: async ({ sinon, },) => {
        process.env.MONOCHROMATIC_VERBOSE = 'true';
        const sink = createStderrSink();
        const stderrSpy = sinon.stub(
          process.stderr,
          'write',
        );

        await sink.write(record({
          level: 'debug',
          message: 'shown',
        },),);

        expect(stderrSpy.callCount,)
          .toBe(1,);
        expect(stderrSpy.firstCall.args[0],)
          .toBe('[debug] [1970-01-01T00:00:00.000Z] shown\n',);
        Reflect.deleteProperty(
          process.env,
          'MONOCHROMATIC_VERBOSE',
        );
      },
    },),

    it({
      name: 'suppresses warn records when MONOCHROMATIC_WARN=false',
      fn: async ({ sinon, },) => {
        process.env.MONOCHROMATIC_WARN = 'false';
        const sink = createStderrSink();
        const stderrSpy = sinon.stub(
          process.stderr,
          'write',
        );

        await sink.write(record({
          level: 'warn',
          message: 'hushed',
        },),);

        expect(stderrSpy.callCount,)
          .toBe(0,);
        Reflect.deleteProperty(
          process.env,
          'MONOCHROMATIC_WARN',
        );
      },
    },),

    it({
      name: 'neutralizes terminal control characters before writing to stderr',
      fn: async ({ sinon, },) => {
        const sink = createStderrSink();
        const stderrSpy = sinon.stub(
          process.stderr,
          'write',
        );

        await sink.write(record({
          level: 'info',
          message: 'title:\u001B]0;PWNED\u0007',
        },),);

        const emitted = stderrSpy.firstCall.args[0] as string;
        expect(emitted,)
          .toBe('[info] [1970-01-01T00:00:00.000Z] title:\\u001B]0;PWNED\\u0007\n',);
        expect(emitted,)
          .not
          .toContain('\u001B',);
      },
    },),
  ],
},);
