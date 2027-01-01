// A stand-in kernel-buffer command for the controls: it prints the file its first argument names and ends
// with that read's status, so a control can change what the command prints between two counter passes
// without touching the kernel's ring buffer. An optional second argument names a marker file: while it
// holds `hang` the stand-in never exits, so a control can show a buffer command that does not return; while it
// holds `after <milliseconds>` the stand-in answers that much later, so a control can show a command that is
// slow and still answers.
//
// This is a stand-in written for the tests, not a copy of dmesg's output: no claim about dmesg rests on
// it, and the real command's output is the kernel's own ring.

import {
  readFile,
} from 'node:fs/promises';
import { setTimeout as wait, } from 'node:timers/promises';

/**
 The file the control changes between passes.
 */
const source = process.argv[2];

/**
 The marker file whose text says whether this invocation hangs or answers late, when the control passes one.
 */
const marker = process.argv[3];

/**
 What the marker file says, or nothing when the control passes none.
 */
const marked = marker === undefined ? '' : (await readFile(marker, 'utf8',)).trim();

/**
 What the marker file starts with when this invocation answers late, before the milliseconds it waits.
 */
const LATE_ANSWER_WORD = 'after ';

if (source === undefined) {
  process.stderr.write('kernel-buffer-stand-in: no file to read\n',);
  process.exitCode = 2;
}
else if (marked === 'hang') {
  // Never exits: one slow timer keeps the process alive until the deadline's SIGKILL ends it.
  setInterval(
    function keepAlive() {},
    60_000,
  );
}
else {
  if (marked.startsWith(LATE_ANSWER_WORD,))
    await wait(Number(marked.slice(LATE_ANSWER_WORD.length,),),);
  try {
    process.stdout.write(await readFile(source, 'utf8',),);
  }
  catch (error) {
    process.stderr.write(`${String(error,)}\n`,);
    process.exitCode = 1;
  }
}
