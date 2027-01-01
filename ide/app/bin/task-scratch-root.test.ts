// Checks that the task declaration uses one private agent scratch root for the inspect tasks.
// What: BUILD places the listview, layout, search-accessibility, and native scratch directories and the
//       IDE_NATIVE_PROJECT boundary below homedir/temp/agent, and does not name tmpdir().
// Why: a scratch folder outside the private agent root or a check that behaves differently for the same caller
//      breaks the IDE_NATIVE_PROJECT boundary. The committed BUILD targets carry run_shell_command scripts in
//      base64 forwarded arguments, decoded here the way run-task-with-forwarded-arguments.ts hands them to node.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

// The task declaration of the package, beside this test at ../.
const taskFiles = ['BUILD'];
// The scratch folder names and the target each inspect task carries its script in.
const scratchTasks = [
  { target: 'inspect.listview-algorithm', name: 'ide-listview-algorithm-' },
  { target: 'inspect.layout-constraints', name: 'ide-layout-constraints-' },
  { target: 'inspect.search-accessibility', name: 'ide-search-accessibility-' },
  { target: 'inspect.native', name: 'monochromatic-ide-native-' },
];

/**
 Whether a decoded JSON value is an array of strings.

 @param value - decoded JSON value

 @returns whether it is a string array

 @internal
 */
function isStringArray(value: unknown): value is readonly string[] {
  return Array.isArray(value)
    && value.every(function isString(item) {
      return (typeof item) === 'string';
    });
}

/**
 Read one target block from the committed BUILD text.

 @param source - BUILD text

 @param target - target name

 @returns the target block with its closing line

 @internal
 */
function targetBlock(source: string, target: string): string {
  const marker = `    name="${target}",`;
  const nameAt = source.indexOf(marker);
  if (nameAt === (-1)) throw new Error(`BUILD has no target ${target}`);
  const adhocAt = source.lastIndexOf('\nadhoc_tool(', nameAt);
  const shellAt = source.lastIndexOf('\nrun_shell_command(', nameAt);
  const openAt = Math.max(adhocAt, shellAt);
  if (openAt === (-1)) throw new Error(`BUILD target ${target} has no task kind`);
  const closeAt = source.indexOf('\n)', nameAt);
  if (closeAt === (-1)) throw new Error(`BUILD target ${target} has no closing line`);
  return source.slice(openAt + 1, closeAt + 2);
}

/**
 Decode the node argument vector a target runs.

 @param block - one target block

 @returns the argument vector Pants hands to the task

 @internal
 */
function targetArguments(block: string): readonly string[] {
  // The formatter puts each item of a long list on its own line; this puts the list back on one.
  const lines = block.replaceAll(',\n    ]', ']')
    .replaceAll('\n    ]', ']')
    .replaceAll('\n        "', ' "')
    .replaceAll("\n        '", " '")
    .split('\n');
  const argsLine = lines.find(function startsWithArgs(line) {
    return line.trimStart().startsWith('args=');
  });
  if (argsLine !== undefined) {
    const open = argsLine.indexOf('[');
    const close = argsLine.lastIndexOf(']');
    if ((open === (-1)) || (close < open)) throw new Error('target args are not an array');
    const parsed: unknown = JSON.parse(argsLine.slice(open, close + 1));
    if (!isStringArray(parsed)) throw new Error('target args are not a string array');
    return parsed;
  }
  const commandLine = lines.find(function startsWithCommand(line) {
    return line.trimStart().startsWith('command=');
  });
  if (commandLine === undefined) throw new Error('target has neither args nor command');
  const quote = commandLine.indexOf('"');
  const endQuote = commandLine.lastIndexOf('"');
  if ((quote === (-1)) || (endQuote <= quote)) throw new Error('target command is not a quoted string');
  const command: unknown = JSON.parse(commandLine.slice(quote, endQuote + 1));
  if ((typeof command) !== 'string') throw new Error('target command is not a string');
  const helper = 'run-task-with-forwarded-arguments.ts ';
  const helperAt = command.indexOf(helper);
  if (helperAt === (-1)) throw new Error('target command has no forwarded-arguments helper');
  for (const token of command.slice(helperAt + helper.length).split(' ').slice(0, 2)) {
    const decoded: unknown = JSON.parse(Buffer.from(token, 'base64').toString('utf8'));
    if (isStringArray(decoded)) return decoded;
  }
  throw new Error('target command carries no decoded argument vector');
}

/**
 Read the script one target runs from its node argument vector.

 @param source - BUILD text

 @param target - target name

 @returns the script text the target passes to node

 @internal
 */
function targetScript(source: string, target: string): string {
  const argumentsList = targetArguments(targetBlock(source, target));
  const scriptIndex = argumentsList.indexOf('-e') + 1;
  const script = scriptIndex > 0 ? argumentsList[scriptIndex] : undefined;
  if (script === undefined) throw new Error(`BUILD target ${target} has no node script`);
  return script;
}

void test('the task declaration places closure inspection scratch below homedir/temp/agent', () => {
  for (const file of taskFiles) {
    const text = readFileSync(join(import.meta.dirname, '..', file), 'utf8');
    assert.ok(!text.includes('tmpdir()'), `${file} still names tmpdir()`);
    for (const { target, name } of scratchTasks) {
      const script = targetScript(text, target);
      assert.ok(!script.includes('tmpdir()'), `${file} target ${target} still names tmpdir()`);
      assert.ok(script.includes(`mkdtempSync(join(homedir(), 'temp', 'agent', '${name}'))`), `${file} does not create ${name} below homedir/temp/agent`);
    }
  }
});

void test('the layout and search accessibility tasks create the agent scratch root before using it', () => {
  const text = readFileSync(join(import.meta.dirname, '..', 'BUILD'), 'utf8');
  for (const target of ['inspect.layout-constraints', 'inspect.search-accessibility']) {
    const script = targetScript(text, target);
    const mkdirAt = script.indexOf('mkdirSync(scratchRoot, { recursive: true, mode: 0o700 })');
    const mkdtempAt = script.indexOf('mkdtempSync(join(homedir(), \'temp\', \'agent\'');
    assert.ok(mkdirAt !== (-1), `${target} does not create the agent scratch root`);
    assert.ok(script.includes('chmodSync(scratchRoot, 0o700)'), `${target} does not make the agent scratch root private`);
    assert.ok(mkdirAt < mkdtempAt, `${target} creates the agent scratch root only after using it`);
  }
});

void test('the task declaration accepts IDE_NATIVE_PROJECT below homedir/temp/agent', () => {
  for (const file of taskFiles) {
    const text = readFileSync(join(import.meta.dirname, '..', file), 'utf8');
    const script = targetScript(text, 'inspect.native');
    assert.ok(script.includes("realpathSync(join(homedir(), 'temp', 'agent')) + sep"), `${file} bounds IDE_NATIVE_PROJECT by another root`);
  }
  const readme = readFileSync(join(import.meta.dirname, '..', 'README.md'), 'utf8');
  assert.ok(readme.includes('`inspect:native` takes `IDE_NATIVE_PROJECT` and `IDE_NATIVE_FILE`\nto open a disposable project below the private agent scratch root'));
});
