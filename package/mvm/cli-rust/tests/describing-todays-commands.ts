/**
 Prints what today's TypeScript parser knows about every mvm command,
 one record per line, for the Rust test that compares it with clap's description.

 Fields are separated by one tab and hold no tab or newline; a missing value is `-`.
 */

import { createRequire, } from 'node:module';
import { pathToFileURL, } from 'node:url';
import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';

const cliFolder = join(import.meta.dirname, '..', '..', 'cli',);
const cliRequire = createRequire(join(cliFolder, 'package.json',),);

async function loadCore(specifier: string,): Promise<Record<string, any>> {
  const resolved: string = cliRequire.resolve(specifier,);
  return await import(pathToFileURL(resolved,).href,) as Record<string, any>;
}

const parserMod = await loadCore('@optique/core/parser',);
const constructsMod = await loadCore('@optique/core/constructs',);
const primitivesMod = await loadCore('@optique/core/primitives',);
const messageMod = await loadCore('@optique/core/message',);

const parserModule = await import(pathToFileURL(join(cliFolder, 'src', 'index-parsers.ts',),).href,) as Record<string, any>;
const footerModule = await import(pathToFileURL(join(cliFolder, 'src', 'help-footer.ts',),).href,) as Record<string, any>;
const refsModule = await import(pathToFileURL(join(cliFolder, 'src', 'branch-scan-what-a-branch-adds.ts',),).href,) as Record<string, any>;

const { getDocPage, } = parserMod;
const { or, } = constructsMod;
const { flag, } = primitivesMod;
const { message, } = messageMod;

function textOf(messageValue: readonly { readonly type: string; readonly text?: string; }[] | undefined,): string {
  if (messageValue === undefined)
    return '';
  return messageValue.map(function textTerm(term,) {
    if (term.type !== 'text')
      throw new Error(`expected a text message term, got ${term.type}`,);
    return term.text ?? '';
  },).join('',);
}

function textOrDash(messageValue: readonly { readonly type: string; readonly text?: string; }[] | undefined,): string {
  const text = textOf(messageValue,);
  return text === '' ? '-' : text;
}

function valueTermsOrDash(terms: readonly { readonly type: string; readonly value?: string; }[] | undefined,): string {
  if (terms === undefined)
    return '-';
  const values = terms
    .filter(function isValue(term,) {
      return term.type === 'value';
    },)
    .map(function valueOf(term,) {
      return term.value ?? '';
    },);
  return values.length === 0 ? '-' : values.join('|',);
}

function field(text: string,): string {
  if (text.includes('\t',) || text.includes('\n',) || text.includes('\r',))
    throw new Error(`a compared field holds a tab or newline: ${JSON.stringify(text,)}`,);
  return text;
}

function line(...fields: string[]): string {
  return fields.map(field,).join('\t',);
}

const lines: string[] = [];

const rootHelpFlag = flag('--help', { description: message`Show help information.`, },);
const rootParser = or(parserModule.parser, rootHelpFlag,);
const rootPage = getDocPage(rootParser, [],);

const cliSource = readFileSync(join(cliFolder, 'src', 'cli.ts',), 'utf8',);
const rootBriefMatch = /brief:\s*message`([^`]*)`/u.exec(cliSource,);
if (rootBriefMatch === null)
  throw new Error('cli.ts declares no brief',);
lines.push(line('root-about', rootBriefMatch[1],),);
lines.push(line('root-after-help', textOf(footerModule.HELP_FOOTER,),),);

const visibleNames = new Set<string>();
for (const section of rootPage.sections) {
  for (const entry of section.entries) {
    if (entry.term.type === 'command') {
      visibleNames.add(entry.term.name,);
      lines.push(line('root-visible', entry.term.name, textOrDash(entry.description,),),);
    }
    else if (entry.term.type === 'option') {
      lines.push(line('root-option', entry.term.names.join('|',), textOrDash(entry.description,),),);
    }
  }
}

const commandNames: string[] = [...parserModule.parser.leadingNames,].sort();

const branchScanSource = readFileSync(join(cliFolder, 'src', 'branch-scan-main.ts',), 'utf8',);
const usageMatch = /const USAGE = `([\s\S]*?)`;/u.exec(branchScanSource,);
if (usageMatch === null)
  throw new Error('branch-scan-main.ts declares no USAGE',);
const usageLines = usageMatch[1].split('\n',);
const scanLongAbout = usageLines[0];
const optionsStart = usageLines.findIndex(function isFirstOption(text,) {
  return text.startsWith('  --',);
},);
const optionsEnd = usageLines.findIndex(function isAfterOptions(text, index,) {
  return index > optionsStart && text === '';
},);
if (optionsStart === -1 || optionsEnd === -1)
  throw new Error('scan-a-branch USAGE does not split into options and footer',);
const scanOptions: { name: string; valueName: string; help: string; }[] = [];
for (const text of usageLines.slice(optionsStart, optionsEnd,)) {
  const startMatch = /^  (--[a-z-]+) <([^>]+)>(?: +(.*))?$/u.exec(text,);
  if (startMatch !== null) {
    scanOptions.push({
      name: startMatch[1],
      valueName: startMatch[2],
      help: startMatch[3] ?? '',
    },);
    continue;
  }
  const continuation = /^\s+(\S.*)$/u.exec(text,);
  if (continuation !== null && scanOptions.length > 0) {
    const last = scanOptions.at(-1,)!;
    last.help = `${last.help} ${continuation[1]}`.trim();
    continue;
  }
  throw new Error(`scan-a-branch USAGE holds an option line this test cannot read: ${text}`,);
}
const scanAfterHelp = usageLines
  .slice(optionsEnd + 1,)
  .join(' ',)
  .replace(/\s+/gu, ' ',)
  .trim();
const scanDefaults: Readonly<Record<string, string>> = {
  base: refsModule.DEFAULT_BASE_REF as string,
  head: refsModule.DEFAULT_HEAD_REF as string,
};

for (const name of commandNames) {
  const page = getDocPage(parserModule.parser, [name],);
  if (page === null)
    throw new Error(`today's parser has no doc page for ${name}`,);
  lines.push(line('about', name, textOrDash(page.brief,),),);
  if (name === 'scan-a-branch') {
    lines.push(line('long-about', name, scanLongAbout,),);
    lines.push(line('after-help', name, scanAfterHelp,),);
  }
  else {
    lines.push(line('long-about', name, '-',),);
    lines.push(line('after-help', name, '-',),);
  }
  lines.push(line('visible', name, visibleNames.has(name,) ? 'true' : 'false',),);

  if (name === 'scan-a-branch') {
    for (const option of scanOptions) {
      const defaultValue = scanDefaults[option.name.slice(2,)] ?? '-';
      lines.push(line(
        'option',
        name,
        option.name,
        option.valueName,
        option.help.replace(/\s+/gu, ' ',).trim(),
        '-',
        defaultValue,
      ),);
    }
    continue;
  }

  for (const section of page.sections) {
    for (const entry of section.entries) {
      if (entry.term.type === 'option') {
        lines.push(line(
          'option',
          name,
          entry.term.names.join('|',),
          entry.term.metavar ?? '-',
          textOrDash(entry.description,),
          valueTermsOrDash(entry.choices,),
          valueTermsOrDash(entry.default,),
        ),);
      }
      else if (entry.term.type === 'argument') {
        lines.push(line(
          'argument',
          name,
          entry.term.metavar ?? '-',
          textOrDash(entry.description,),
        ),);
      }
      else {
        throw new Error(`${name} holds an entry type this test cannot read: ${entry.term.type}`,);
      }
    }
  }
}

process.stdout.write(`${lines.join('\n',)}\n`,);
