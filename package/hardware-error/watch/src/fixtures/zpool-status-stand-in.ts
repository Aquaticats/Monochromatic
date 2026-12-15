// A stand-in `zpool status -x` for the controls: it prints the file its one argument names and ends
// with that read's status, so a control can change what the command prints between two counter passes
// without touching any pool.
//
// This is a stand-in written for the tests, not a copy of zpool's output: no claim about zpool rests on
// it, and the real command's output is the pool's own status line.

import { readFile, } from 'node:fs/promises';

/**
 The file the control changes between passes.
 */
const source = process.argv[2];

if (source === undefined) {
  process.stderr.write('zpool-status-stand-in: no file to read\n',);
  process.exitCode = 2;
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
