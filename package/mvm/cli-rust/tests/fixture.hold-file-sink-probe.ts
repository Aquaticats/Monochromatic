/**
 A stand-in Node preload that holds the logger's file sink probe open.

 It is a stand-in, not a real disk delay: it makes the probe's temporary-file
 append never settle, so the logger's verification deadline fires and it writes
 its notice, with no slow disk needed.
 */

import { syncBuiltinESMExports, } from 'node:module';
import fsPromises from 'node:fs/promises';

const originalAppendFile = fsPromises.appendFile;
fsPromises.appendFile = function patchedAppendFile(path, ...rest) {
  if (String(path).endsWith('.probe.tmp')) {
    return new Promise(() => {});
  }
  return originalAppendFile(path, ...rest);
};
syncBuiltinESMExports();
