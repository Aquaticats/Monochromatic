import { createRecordBuffer, } from './record-buffer.ts';

import type {
  LogRecord,
  Sink,
  Verify,
} from '../types.ts';

/**
 Builds a buffered sink whose backend batch writer is asynchronous. Every
 batch promise enters the pending-write set and leaves it once settled, and
 `flush` awaits the snapshot taken after draining the buffer. The batch writer
 reports its own failures so tracked promises always settle.
 
 @param writeBatch - Async backend handoff for one newline-joined batch.
 
 @param name - Human-readable backend name quoted in logger diagnostics.
 
 @param verify - Backend availability probe supplied by the sink.
 
 @returns Sink backed by the async batch writer.
 
 @example
 ```ts
 const sink = createBufferedSink({
   writeBatch: async function writeBatch(batch: string): Promise<void> {},
   name: 'backend',
   verify: function verify(): Promise<boolean> { return Promise.resolve(true); },
 });
 ```
 */
export function createBufferedSink({
  name,
  verify,
  writeBatch,
}: {
  readonly name: string;
  readonly verify: Verify;
  readonly writeBatch: (batch: string,) => Promise<void>;
},): Sink {
  /**
   Batch writes issued and not yet settled; the `flush` hook drains this so
   logger-level `flush()` observes every issued batch.
   */
  const unsettled = new Set<Promise<void>>();

  /**
   Issues one batch write, tracks it for the `flush` hook, and removes it
   once settled.
   
   @param batch - Newline-joined JSONL batch from the buffer.
   */
  async function track(batch: string,): Promise<void> {
    /**
     In-flight batch write; never rejects because the sink's writer reports internally.
     */
    const pending = writeBatch(batch,);
    unsettled.add(pending,);
    await pending;
    unsettled.delete(pending,);
  }

  /**
   Shared buffering stage; every flush trigger issues one tracked batch write.
   */
  const buffer = createRecordBuffer({
    onFlush(batch: string,): void {
      void track(batch,);
    },
  },);

  /**
   Buffers a log record through the shared policy; see
   {@link createRecordBuffer} for the flush triggers.
   
   @param record - Log record to buffer and eventually persist.
   
   @mutates record - `JSON.stringify` may invoke `toJSON`, getters, or proxy traps.
   */
  function write(record: LogRecord,): Promise<void> {
    buffer.add({
      level: record.level,
      serialized: JSON.stringify(record,),
    },);
    return Promise.resolve();
  }

  /**
   Drains the buffer and resolves once every issued batch write has settled.
   */
  async function flush(): Promise<void> {
    buffer.drain();
    await Promise.all(unsettled,);
  }

  return {
    flush,
    name,
    verify,
    write,
  };
}

/**
 Builds a buffered sink whose backend batch writer is synchronous. The batch
 lands before the handoff returns, so no pending-write set is needed and
 `flush` returns the sink's shared fulfilled completion.
 
 @param writeBatch - Synchronous backend handoff for one newline-joined batch.
 
 @param name - Human-readable backend name quoted in logger diagnostics.
 
 @param verify - Backend availability probe supplied by the sink.
 
 @returns Sink backed by the synchronous batch writer.
 
 @example
 ```ts
 const sink = createSynchronousBufferedSink({
   writeBatch: function writeBatch(batch: string): void {},
   name: 'backend',
   verify: function verify(): Promise<boolean> { return Promise.resolve(true); },
 });
 ```
 */
export function createSynchronousBufferedSink({
  name,
  verify,
  writeBatch,
}: {
  readonly name: string;
  readonly verify: Verify;
  readonly writeBatch: (batch: string,) => void;
},): Sink {
  /**
   One fulfilled completion reused by every record and synchronous flush.
   */
  const completedWrite = Promise.resolve();

  /**
   Shared buffering stage; every flush trigger lands one joined batch in the
   backend synchronously.
   */
  const buffer = createRecordBuffer({ onFlush: writeBatch, },);

  /**
   Buffers a log record through the shared policy; see
   {@link createRecordBuffer} for the flush triggers.
   
   @param record - Log record to buffer and eventually persist.
   
   @mutates record - `JSON.stringify` may invoke `toJSON`, getters, or proxy traps.
   */
  function write(record: LogRecord,): Promise<void> {
    buffer.add({
      level: record.level,
      serialized: JSON.stringify(record,),
    },);
    return completedWrite;
  }

  /**
   Drains the buffer into the backend; the drain is synchronous, so the batch
   has landed by the time the resolved promise is observed.
   */
  function flush(): Promise<void> {
    buffer.drain();
    return completedWrite;
  }

  return {
    flush,
    name,
    verify,
    write,
  };
}
