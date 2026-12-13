#!/usr/bin/node
/**
 Installed as a regular file at `/usr/bin/konsole`. This entry must also work
 when invoked by an alternate name. The system path can only block a request.
 It loads code exclusively from the root-owned installation.

 @module
 */

const systemDiagnostic = '/usr/local/lib/konsole-launches/terminal-warning.ts';
process.argv[1] = 'konsole';
await import(systemDiagnostic,);
