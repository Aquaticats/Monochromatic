/**
 Forwarding a Beam command's standard error while removing the wrapper's end
 marker and keeping the client's own lines apart from the command's output.

 @module
 */

import type { ChildProcess, } from 'node:child_process';

import { BEAM_STREAM_END_MARKER, } from './beam-client-end.ts';

//region Constants

/**
 Characters of streamed standard error kept to recognise Beam's refusals and
 client lines, which are about 120 bytes and arrive at the client's end;
 sixteen kibibytes holds them with room for the text around them.
 */
const STREAMED_STDERR_TAIL_CHARS = 16_384;

//endregion Constants

//region Shapes

/**
 What every sending of one phase tells the watch about its streams.
 */
export type BeamStreams = {
  /**
   Whether the guest script's end marker has arrived on standard error.
   */
  sawCommandEndMarker: boolean;
  sawOutput: boolean;
  /**
   Standard error after the last end marker, or empty until one arrives.
   */
  stderrAfterCommandEnd: string;
  stderrTail: string;
};

/**
 Makes the empty stream record one phase starts with.

 @returns a fresh stream record

 @example
 ```ts
 const streams = createBeamStreams();
 ```
 */
export function createBeamStreams(): BeamStreams {
  return {
    sawCommandEndMarker: false,
    sawOutput: false,
    stderrAfterCommandEnd: '',
    stderrTail: '',
  };
}

//endregion Shapes

//region Forwarding

/**
 Forwards standard error to this process, removes the wrapper's end marker
 before anything reaches the caller, and records the text after the last marker
 as the client's own diagnostics.

 @param stream - child's standard error stream

 @param streams - phase stream record to update

 @param target - process stream to write to

 @param wake - wakes the start watch on any output

 @example
 ```ts
 forwardBeamStderr({ stream: child.stderr, streams, target: process.stderr, wake });
 ```
 */
export function forwardBeamStderr({
  stream,
  streams,
  target,
  wake,
}: {
  readonly stream: ChildProcess['stdout'];
  readonly streams: BeamStreams;
  readonly target: NodeJS.WriteStream;
  readonly wake: () => void;
},): void {
  if (stream === null)
    return;
  /**
   Marker bytes on the stream, removed before anything reaches the caller.
   */
  const marker = Buffer.from(
    BEAM_STREAM_END_MARKER,
    'utf8',
  );
  /**
   Bytes held until the marker either matches or cannot.
   */
  const state: { pending: Buffer; } = { pending: Buffer.alloc(0,), };
  /**
   Writes visible standard error onward and records its tail.

   @param bytes - filtered standard error bytes
   */
  function emit(bytes: Buffer,): void {
    if (bytes.length === 0)
      return;
    /**
     Decoded text for the tails.
     */
    const text = bytes.toString('utf8',);
    streams.stderrTail = (streams.stderrTail + text)
      .slice(-STREAMED_STDERR_TAIL_CHARS,);
    if (streams.sawCommandEndMarker) {
      streams.stderrAfterCommandEnd = (streams.stderrAfterCommandEnd + text)
        .slice(-STREAMED_STDERR_TAIL_CHARS,);
    }
    target.write(bytes,);
  }
  /**
   Removes markers from incoming bytes, holding a tail that could start a split marker.

   @param chunk - bytes just arrived, or empty at stream end

   @param final - whether no more bytes will arrive
   */
  function filterBytes({
    chunk,
    final,
  }: {
    readonly chunk: Buffer;
    readonly final: boolean;
  },): void {
    /**
     Bytes held before this chunk arrived.
     */
    const heldBefore = state.pending;
    state.pending = (heldBefore.length === 0)
      ? chunk
      : Buffer.concat([
        heldBefore,
        chunk,
      ],);
    (function removeMarkers(): void {
      /**
       Held bytes being searched for markers.
       */
      const pendingNow = state.pending;
      /**
       Where the next whole marker starts in the held bytes.
       */
      let at = pendingNow.indexOf(marker,);
      while (at !== (-1)) {
        /**
         Held bytes at this step.
         */
        const now = state.pending;
        emit(now.subarray(
          0,
          at,
        ),);
        streams.sawCommandEndMarker = true;
        streams.stderrAfterCommandEnd = '';
        /**
         Bytes after this marker.
         */
        const rest = now.subarray(at + marker.length,);
        state.pending = rest;
        at = rest.indexOf(marker,);
      }
    })();
    if (final) {
      emit(state.pending,);
      state.pending = Buffer.alloc(0,);
      return;
    }
    /**
     Bytes held back in case a marker split across chunks.
     */
    const held = marker.length - 1;
    /**
     Bytes waiting to be forwarded or held.
     */
    const remaining = state.pending;
    if (remaining.length > held) {
      /**
       Bytes of the held tail that can be forwarded now.
       */
      const emitLength = (remaining.length - held);
      emit(remaining.subarray(
        0,
        emitLength,
      ),);
      state.pending = remaining.subarray(emitLength,);
    }
  }
  stream.on(
    'data',
    function forwardChunk(chunk: Buffer,): void {
      if (chunk.length > 0) {
        streams.sawOutput = true;
        wake();
      }
      filterBytes({
        chunk,
        final: false,
      },);
    },
  );
  stream.on(
    'end',
    function flushStderr(): void {
      filterBytes({
        chunk: Buffer.alloc(0,),
        final: true,
      },);
    },
  );
}

//endregion Forwarding
