// A stand-in `zpool status -x` for the controls: it prints the file its first argument names and ends
// with that read's status, so a control can change what the command prints between two counter passes
// without touching any pool. An optional second argument names a marker file: while it holds `hang` the
// stand-in never exits, so a control can show a pool command that does not return.
//
// This is a stand-in written for the tests, not a copy of zpool's output: no claim about zpool rests on
// it, and the real command's output is the pool's own status line.

import {
  readFile,
} from 'node:fs/promises';

/**
 The file the control changes between passes.
 */
const source = process.argv[2];

/**
 The marker file whose text says whether this invocation hangs, when the control passes one.
 */
const marker = process.argv[3];

if (source === undefined) {
  process.stderr.write('zpool-status-stand-in: no file to read\n',);
  process.exitCode = 2;
}
else if ((marker !== undefined) && ((await readFile(marker, 'utf8',)).trim() === 'hang')) {
  // Never exits: one slow timer keeps the process alive until the deadline's SIGKILL ends it.
  setInterval(
    function keepAlive() {},
    60_000,
  );
}
else {
  try {
    process.stdout.write(await readFile(source, 'utf8',),);
  }
  catch (error) {
    process.stderr.write(`${String(error,)}\n`,);
    process.exitCode = 1;
  }
}
