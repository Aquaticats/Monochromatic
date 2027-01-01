#!/usr/bin/env node
/**
 Stand-in for `systemd-run` in the README recordings: the recording container has
 no user service manager, so this answers the start of the template bake that a
 first create asks for, and starts nothing.

 @module
 */

import process from 'node:process';

process.stderr
  .write('systemd-run (stand-in): sample answer for this recording\n',);
