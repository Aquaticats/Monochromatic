/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
// disposable fixtures for inspect-language.
import {
  join,
  resolve
} from 'node:path';
import { execFileProcess } from './async-child-process.ts';
import { typescriptInStore } from './typescript-in-store.ts';
import { homedir } from 'node:os';
import {
  chmod,
  cp,
  mkdir,
  mkdtemp,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The mode of the private agent scratch root.
 */
const PRIVATE_AGENT_SCRATCH_MODE = 0o700;
/**
 The VALUE_64 value used by this script.
 */
export const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
export const BYTES_PER_KIBIBYTE = 1_024;

/**
 The binary value.
 */
export const binary: string = resolve('target/debug/ide-language-inspect');
/**
 The store value.
 */
const store = join(
  (await execFileProcess({
    program: 'pnpm',
    args: [
      'store',
      'path'
    ],
    options: { encoding: 'utf8' }
  }))
    .trim(),
  'links'
);
/**
 The tsrs value.
 */
const typescript = await typescriptInStore({ store });
/**
 The private agent scratch root, not /tmp: the sandbox replaces /tmp, so a project there is refused.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
await mkdir(
  privateRoot,
  {
    recursive: true,
    mode: PRIVATE_AGENT_SCRATCH_MODE,
  },
);
await chmod(
  privateRoot,
  PRIVATE_AGENT_SCRATCH_MODE,
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 Language servers report resolved paths, so the fixture root is resolved up front.
 */
export const base: string = (await realpath(
  (await mkdtemp(join(
    privateRoot,
    'ide-language-inspect-'
  ))),
));
/**
 The results value.
 */
export const results: string = join(
  base,
  'results'
);
(await mkdir(results));
console.log(`LANGUAGE_INSPECT_ARTIFACT=${  base}`);

/**
 The write function.
 */
async function write({
  root,
  relative,
  text
}: {
  readonly root: string;
  readonly relative: string;
  readonly text: string
}): Promise< void > {
  /**
   The target value.
   */
  const target = join(
    root,
    relative
  );
  (await mkdir(
    join(
      target,
      '..'
    ),
    { recursive: true }
  ));
  (await writeFile(
    target,
    text
  ));
}
/**
 Character offset (Unicode scalar values, as the application counts) of `needle` plus `within` characters.
 
 @returns The offsetOf result.

 @internal
 */
export function offsetOf({
  text,
  needle,
  within = 0
}: {
  readonly text: string;
  readonly needle: string;
  readonly within?: number
}): number {
  /**
   The index value.
   */
  const index = text.indexOf(needle);
  if (index === (-1)) throw new Error(`fixture text lacks ${  needle}`);
  return Array.from(text.slice(
    0,
    index
  ))
    .length
    + within;
}

/**
 TypeScript project. An accented letter and an astral character precede the call on its line,
 so UTF-8, UTF-16, and character columns all differ.
 */
export const ts: string = join(
  base,
  'ts-project'
);
(await write({
  root: ts,
  relative: 'package.json',
  text: `${JSON.stringify(
    {
      name: 'inspect-ts',
      private: true,
      type: 'module'
    },
    null,
    2
  )  }\n`
}));
(await write({
  root: ts,
  relative: 'tsconfig.json',
  text: `${JSON.stringify(
    {
      compilerOptions: {
        target: 'es2022',
        module: 'esnext',
        moduleResolution: 'bundler',
        strict: true,
        noEmit: true
      },
      include: ['src'],
    },
    null,
    2
  )  }\n`
}));
(await write({
  root: ts,
  relative: 'src/greet.ts',
  text: [
    '/** Build a greeting for one name. */',
    'export function greet(name: string): string {',
    [
      '  return `hello $',
      '{name}`;'
    ].join(''),
    '}',
    ''
  ].join('\n')
}));
/**
 The ts main value.
 */
export const tsMain: string = [
  'import { greet } from "./greet";',
  '',
  'const label = "héllo 😀"; const message = greet("wörld");',
  'const count: number = "not a number";',
  'const biggest = Math.max(1, 2);',
  'console.log(label, message, count, biggest);',
  '',
].join('\n');
(await write({
  root: ts,
  relative: 'src/main.ts',
  text: tsMain
}));
(await cp(
  typescript.compiler,
  join(
    ts,
    'node_modules',
    'tsrs'
  ),
  { recursive: true }
));
(await cp(
  typescript.platformBinary,
  join(
    ts,
    'node_modules',
    '@tsrs',
    'linux-x64-gnu'
  ),
  { recursive: true }
));

/**
 Dependency-free Rust project of the same shape: a cross-file definition, a type error, a standard-library type.
 */
export const rust: string = join(
  base,
  'rust-project'
);
(await write({
  root: rust,
  relative: 'Cargo.toml',
  text: [
    '[package]',
    'name = "inspect-rust"',
    'version = "0.1.0"',
    'edition = "2024"',
    '',
    '[workspace]',
    ''
  ].join('\n')
}));
// A committed lockfile, as real projects have: confined, cargo cannot write one into the read-only project,
// and without it rust-analyzer skips `cargo check`, so no rustc diagnostics would arrive.
(await write({
  root: rust,
  relative: 'Cargo.lock',
  text: [
    '# This file is automatically @generated by Cargo.',
    '# It is not intended for manual editing.',
    'version = 4',
    '',
    '[[package]]',
    'name = "inspect-rust"',
    'version = "0.1.0"',
    ''
  ].join('\n')
}));
(await write({
  root: rust,
  relative: 'src/shape.rs',
  text: [
    '/// Multiply width by height.',
    'pub fn area(width: u32, height: u32) -> u32 {',
    '    width * height',
    '}',
    ''
  ].join('\n')
}));
/**
 The rust main value.
 */
export const rustMain: string = [
  'mod shape;',
  '',
  'use shape::area;',
  '',
  'fn main() {',
  '    let label = "héllo 😀"; let total = area(2, 3);',
  '    let wrong: u32 = "not a number";',
  '    let name = String::new();',
  '    println!("{label} {total} {wrong} {name}");',
  '}',
  '',
].join('\n');
(await write({
  root: rust,
  relative: 'src/main.rs',
  text: rustMain
}));
