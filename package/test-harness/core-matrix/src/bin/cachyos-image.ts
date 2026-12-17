#!/usr/bin/env node
/**
 `cachyos-image`: prints the CachyOS base image for this host.
 See {@link runCachyosImageCli} for the arguments and exit codes.
 */

import {
  createLogger,
  sinks,
} from '@monochromatic-dev/logger-core/ts';
import { runCachyosImageCli, } from '../cachyos-image-cli.ts';

/**
 Logger over the logger-core stderr sink, so stdout carries only the image and
 logger-core owns the line shape, level gating and control-character safety.
 */
const {
  initPromise,
  logger: stderrLogger,
} = createLogger({ sinks: [sinks.createStderrSink(),], },);
await initPromise;

/**
 Outcome of this invocation.
 */
const result = await runCachyosImageCli({
  args: process.argv
    .slice(2,),
  resolveOptions: { l: stderrLogger, },
},);
await stderrLogger.flush();

process.stdout
  .write(result.stdout,);
process.stderr
  .write(result.stderr,);
process.exitCode = result.exitCode;
