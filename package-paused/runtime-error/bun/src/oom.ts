/**
 Intentionally triggers an out-of-memory crash by pushing 256 MiB `Buffer`
 chunks into an array without releasing them, until the process runs out of
 memory.
 */
import { BYTES_PER_MIB, } from '@monochromatic-dev/const-core/ts';

/**
 Number of mebibytes per allocation chunk: large enough to exhaust memory in a few iterations.
 */
const CHUNK_SIZE_MIB = 256;

/**
 Size of each allocation in bytes.
 */
const CHUNK_SIZE_BYTES = CHUNK_SIZE_MIB * BYTES_PER_MIB;

/**
 Retains every allocation so none can be released while the loop runs.
 */
const chunks: Buffer[] = [];

for (;;) {
  chunks.push(Buffer.alloc(CHUNK_SIZE_BYTES,),);
  console.log(`Allocated ${chunks.length
    * CHUNK_SIZE_MIB} MiB`,);
}
