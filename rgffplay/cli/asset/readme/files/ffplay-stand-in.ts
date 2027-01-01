#!/usr/bin/env node
/**
 Stand-in for ffplay: prints its arguments and plays no sound.

 @module
 */
export {};

console.log(`ffplay stand-in: ${process.argv
  .slice(2,)
  .join(' ',)}`,);
