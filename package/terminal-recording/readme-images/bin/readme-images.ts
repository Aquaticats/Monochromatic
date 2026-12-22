#!/usr/bin/env node
/**
 README terminal recording picture command: render four SVG pictures beside
 one asciicast v3 recording and print the README snippet.
 
 Usage: `readme-images <cast> <description> <still-time>`, or see the package
 README and `--help`.
 */
import {
  main,
} from '../src/cli.ts';

/**
 Writes one snippet or text piece to standard output.
 
 @param text - text to print
 */
function writeStdout(text: string,): void {
  process.stdout
    .write(text,);
}

/**
 Writes one usage or diagnostic piece to standard error.
 
 @param text - text to print
 */
function writeStderr(text: string,): void {
  process.stderr
    .write(text,);
}

process.exitCode = await main({
  argv: process.argv
    .slice(2,),
  stdout: writeStdout,
  stderr: writeStderr,
},);
