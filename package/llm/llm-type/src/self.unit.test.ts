/**
 Self-test entry point for `@monochromatic-dev/llm-llm-type`.
 
 Imports each per-type test file so they all execute in sequence when the
 package's `mise run test` task fires.
 
 @module
 */

// Each test file executes on import via top-level await.

await import('./role.unit.test.ts');
await import('./message.unit.test.ts');
await import('./content-part.unit.test.ts');
await import('./completion.unit.test.ts');

export {};
