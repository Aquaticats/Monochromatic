/**
 Errors and parsers for pnpm output the diagnosis reads as JSON.

 @module
 */

import type { PackageSpec, } from './spec.ts';

//region Constants

/**
 Characters of unexpected pnpm output quoted in a refusal.
 */
const PNPM_OUTPUT_EXCERPT_LENGTH = 200;

//endregion Constants

//region Errors

/**
 Thrown when pnpm's project listing is not valid JSON or not the expected JSON array of projects.
 */
export class ProjectListError extends Error {
  /**
   Builds the error with the unexpected output excerpt.

   @param output - pnpm's stdout, truncated for the message

   @param cause - parser error when the output was not JSON

   @example
   ```ts
   throw new ProjectListError({ output: '{}' });
   ```
   */
  constructor({
    output,
    cause,
  }: {
    readonly output: string;
    readonly cause?: unknown;
  },) {
    super(
      `pnpm list --recursive --depth -1 --json returned unexpected output: ${output.slice(
        0,
        PNPM_OUTPUT_EXCERPT_LENGTH,
      )}`,
      { cause, },
    );
    this.name = 'ProjectListError';
  }
}

/**
 Thrown when pnpm's dependents listing is not valid JSON.
 */
export class DependentsListError extends Error {
  /**
   Builds the error with the spec, the command it ran and the unexpected output excerpt.

   @param spec - package version whose dependents were requested

   @param output - pnpm's stdout, truncated for the message

   @param cause - parser error when the output was not JSON

   @example
   ```ts
   throw new DependentsListError({ spec: { name: 'a', version: '1.0.0' }, output: 'not json', cause });
   ```
   */
  constructor({
    spec,
    output,
    cause,
  }: {
    readonly spec: PackageSpec;
    readonly output: string;
    readonly cause?: unknown;
  },) {
    super(
      `pnpm why ${spec.name} --recursive --depth 1 --json returned unexpected output: ${output.slice(
        0,
        PNPM_OUTPUT_EXCERPT_LENGTH,
      )}`,
      { cause, },
    );
    this.name = 'DependentsListError';
  }
}

//endregion Errors

//region Parsing

/**
 Parse pnpm's project listing, refusing unparseable output with the command and an excerpt instead of a bare SyntaxError.

 @param output - pnpm stdout

 @returns parsed value, untyped until checked

 @throws ProjectListError when the output is not JSON

 @example
 ```ts
 parseProjectListOutput('[]');
 ```
 */
export function parseProjectListOutput(output: string,): unknown {
  try {
    return JSON.parse(output,) as unknown;
  }
  catch (error) {
    throw new ProjectListError({
      output,
      cause: error,
    },);
  }
}

/**
 Parse pnpm's dependents listing, refusing unparseable output with the command and an excerpt instead of a bare SyntaxError.

 @param output - pnpm stdout

 @param spec - package version whose dependents were requested

 @returns parsed value, untyped until checked

 @throws DependentsListError when the output is not JSON

 @example
 ```ts
 parseDependentsOutput({ output: '[]', spec: { name: 'a', version: '1.0.0' } });
 ```
 */
export function parseDependentsOutput({
  output,
  spec,
}: {
  readonly output: string;
  readonly spec: PackageSpec;
},): unknown {
  try {
    return JSON.parse(output,) as unknown;
  }
  catch (error) {
    throw new DependentsListError({
      spec,
      output,
      cause: error,
    },);
  }
}

//endregion Parsing

//region Diagnosing

/**
 Finds pnpm's first `ERR_PNPM_*` diagnostic line.

 @param output - pnpm output

 @returns trimmed diagnostic line, or pnpm's last nonblank line when it printed no code

 @example
 ```ts
 firstDiagnosticLine('x\n[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies\n');
 // '[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies'
 ```
 */
export function firstDiagnosticLine(output: string,): string {
  /**
   Nonblank output lines.
   */
  const lines = output
    .split('\n',)
    .map(function trimLine(line,): string {
      return line.trim();
    },)
    .filter(function isNonblank(line,): boolean {
      return line !== '';
    },);
  return lines.find(function isDiagnostic(line,): boolean {
    return line.includes('ERR_PNPM_',);
  },)
    ?? lines.at(-1,)
    ?? 'pnpm printed no output';
}

//endregion Diagnosing
