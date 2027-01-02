/**
 Note file paths on a host and the two host file operations they need: writing
 one note whole by a rename from a temporary file beside it, and reading every
 note file and the old single notes file in one command there.

 @module
 */

import { randomUUID, } from 'node:crypto';

import {
  powerShellQuote,
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import type { HostOs, } from './config.ts';
import {
  folderOf,
  hostFolderChildPath,
  hostRootFolder,
  scriptWords,
} from './host-files.ts';
import {
  hostCommandFailureDetail,
  hostFileReadFailureDetail,
} from './host-command-failure-detail.ts';
import { runOnHost, } from './ssh-command-run.ts';

//region Paths

/**
 Folder holding one file per machine attempt inside the host's root folder.

 @param os - host operating system

 @returns the notes folder path

 @example
 ```ts
 hostNotesFolderPath('macos'); // '/Volumes/MacData/mvm/notes'
 ```
 */
export function hostNotesFolderPath(os: HostOs,): string {
  /**
   Root folder of the host.
   */
  const root = hostRootFolder(os,);
  return hostFolderChildPath({
    child: 'notes',
    folder: root,
  },);
}

/**
 Path of one attempt's note file inside the host's notes folder.

 @param attempt - identifier of the create attempt

 @param os - host operating system

 @returns the note file path

 @example
 ```ts
 hostNotePath({ attempt: 'a-1', os: 'macos' }); // '/Volumes/MacData/mvm/notes/a-1.json'
 ```
 */
export function hostNotePath({
  attempt,
  os,
}: {
  readonly attempt: string;
  readonly os: HostOs;
},): string {
  /**
   Notes folder on the host.
   */
  const folder = hostNotesFolderPath(os,);
  return hostFolderChildPath({
    child: `${attempt}.json`,
    folder,
  },);
}

//endregion Paths

//region Files

/**
 Writes a text file whole on the host: the text goes into a temporary file
 beside the target and a rename puts it in place, so no reader sees it half
 written.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param path - file path

 @param text - content to write

 @example
 ```ts
 await writeHostFileWhole({ alias: 'a-host', os: 'macos', path: '/a/x', text: '{}' });
 ```
 */
export async function writeHostFileWhole({
  alias,
  os,
  path,
  text,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  /**
   Content as base64, so no quoting of the text is needed on either host.
   */
  const encoded = Buffer.from(
    text,
    'utf8',
  )
    .toString('base64',);
  /**
   Folder holding the target and its temporary file beside it.
   */
  const folder = folderOf(path,);
  /**
   Temporary file of this write, beside the target so the rename stays in one
   folder and one filesystem.
   */
  const temp = (os === 'macos')
    ? `${folder}/note-${randomUUID()}.tmp`
    : `${folder}\\note-${randomUUID()}.tmp`;
  /**
   What the write answered.
   */
  const answer = await runOnHost({
    alias,
    words: scriptWords({
      macScript: `mkdir -p ${shellQuote(folder,)} && printf %s ${shellQuote(encoded,)} | base64 -d > ${shellQuote(temp,)} && mv -f -- ${shellQuote(temp,)} ${shellQuote(path,)}`,
      os,
      windowsScript: `New-Item -ItemType Directory -Force -Path ${powerShellQuote(folder,)} | Out-Null; [System.IO.File]::WriteAllBytes(${powerShellQuote(temp,)}, [Convert]::FromBase64String(${powerShellQuote(encoded,)})); try { if ([IO.File]::Exists(${powerShellQuote(path,)})) { [IO.File]::Replace(${powerShellQuote(temp,)}, ${powerShellQuote(path,)}, ${powerShellQuote(`${temp}.bak`,)}); Remove-Item -LiteralPath ${powerShellQuote(`${temp}.bak`,)} -Force } else { [IO.File]::Move(${powerShellQuote(temp,)}, ${powerShellQuote(path,)}) } } catch { Remove-Item -LiteralPath ${powerShellQuote(temp,)} -Force -ErrorAction SilentlyContinue; throw }`,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`writing ${path} on host ${alias} failed with status ${String(answer.status,)}${hostCommandFailureDetail(answer,)}`,);
  }
}

/**
 One text file read from the host's notes folder.
 */
type HostNoteFileText = {
  readonly name: string;
  readonly text: string;
};

/**
 State a line-by-line read of the host's answer carries.
 */
type HostNoteSourcesState = {
  readonly files: readonly HostNoteFileText[];
  readonly legacy: string;
  readonly hasLegacy: boolean;
};

/**
 Decodes one line of the host read answer into the sources state.

 @param alias - SSH alias named in an error

 @param rawLine - one line of host output

 @param state - sources read before this line

 @returns sources after this line
 */
function parseHostNoteSourceLine({
  alias,
  rawLine,
  state,
}: {
  readonly alias: string;
  readonly rawLine: string;
  readonly state: HostNoteSourcesState;
},): HostNoteSourcesState {
  /**
   Line without a trailing carriage return.
   */
  const line = rawLine.endsWith('\r',) ? rawLine.slice(
    0,
    -1,
  ) : rawLine;
  if (line === '')
    return state;
  /**
   Parts of the line: its kind, then its fields.
   */
  const [
    kind,
    ...fields
  ] = line.split('\t',);
  if (kind === 'F') {
    /**
     Fields of a file line: its name, then its base64 text.
     */
    const [
      name,
      ...encoded
    ] = fields;
    if ((name === undefined) || (encoded.length === 0)) {
      throw new Error(`reading the notes on host ${alias} answered a file line this reader does not understand`,);
    }
    return {
      ...state,
      files: [
        ...state.files,
        {
          name,
          text: Buffer.from(
            encoded.join('\t',),
            'base64',
          )
            .toString('utf8',),
        },
      ],
    };
  }
  if (kind === 'L') {
    if (fields.length === 0) {
      throw new Error(`reading the notes on host ${alias} answered a legacy line this reader does not understand`,);
    }
    return {
      ...state,
      hasLegacy: true,
      legacy: Buffer.from(
        fields.join('\t',),
        'base64',
      )
        .toString('utf8',),
    };
  }
  throw new Error(`reading the notes on host ${alias} answered a line this reader does not understand`,);
}

/**
 Reads every JSON file in the notes folder and the old single notes file, when
 it stands, in one command on the host.

 @param alias - SSH alias of the host

 @param os - host operating system

 @param folder - notes folder path

 @param legacyPath - old single notes file path

 @param signal - abort signal that stops the ssh call

 @returns files in the folder, and the old file's text when it stands

 @example
 ```ts
 const { files, legacy } = await readHostNoteFiles({ alias: 'a-host', folder: '/a/notes', legacyPath: '/a/notes.json', os: 'macos' });
 ```
 */
export async function readHostNoteFiles({
  alias,
  folder,
  legacyPath,
  os,
  signal,
}: {
  readonly alias: string;
  readonly os: HostOs;
  readonly folder: string;
  readonly legacyPath: string;
  readonly signal?: AbortSignal;
},): Promise<{
  readonly files: readonly HostNoteFileText[];
  readonly legacy?: string;
}> {
  /**
   Quoted notes folder path for the host's shell.
   */
  const folderQ = shellQuote(folder,);
  /**
   Quoted old notes file path for the host's shell.
   */
  const legacyQ = shellQuote(legacyPath,);
  /**
   What the read answered.
   */
  const answer = await runOnHost({
    alias,
    ...(signal === undefined ? {} : { signal, }),
    words: scriptWords({
      macScript: `if [ -d ${folderQ} ]; then for f in ${folderQ}/*.json; do [ -f "$f" ] || continue; c=$(base64 < "$f" | tr -d '\\n\\r'); if [ -n "$c" ] || [ -f "$f" ]; then printf 'F\\t%s\\t%s\\n' "\${f##*/}" "$c"; fi; done; fi; if [ -f ${legacyQ} ]; then c=$(base64 < ${legacyQ} | tr -d '\\n\\r'); if [ -n "$c" ] || [ -f ${legacyQ} ]; then printf 'L\\t%s\\n' "$c"; fi; fi`,
      os,
      windowsScript: `if (Test-Path -LiteralPath ${powerShellQuote(folder,)} -PathType Container) { Get-ChildItem -LiteralPath ${powerShellQuote(folder,)} -File -Filter '*.json' | ForEach-Object { $f = $_; try { [Console]::Out.WriteLine('F' + [char]9 + $f.Name + [char]9 + [Convert]::ToBase64String([IO.File]::ReadAllBytes($f.FullName))) } catch { if (Test-Path -LiteralPath $f.FullName -PathType Leaf) { throw } } } }; if (Test-Path -LiteralPath ${powerShellQuote(legacyPath,)} -PathType Leaf) { try { [Console]::Out.WriteLine('L' + [char]9 + [Convert]::ToBase64String([IO.File]::ReadAllBytes(${powerShellQuote(legacyPath,)}))) } catch { if (Test-Path -LiteralPath ${powerShellQuote(legacyPath,)} -PathType Leaf) { throw } } }`,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`reading the notes on host ${alias} failed with status ${String(answer.status,)}${hostFileReadFailureDetail(answer,)}`,);
  }
  /**
   Standard output of the host read.
   */
  const { stdout, } = answer;
  /**
   Lines of the host read answer.
   */
  const lines = stdout.split('\n',);
  /**
   Sources state before any answer line was read.
   */
  const initialState: HostNoteSourcesState = {
    files: [],
    hasLegacy: false,
    legacy: '',
  };
  /**
   Sources read from every answer line.
   */
  const sources = lines.reduce<HostNoteSourcesState>(
    function parseLine(
      state,
      rawLine,
    ) {
      return parseHostNoteSourceLine({
        alias,
        rawLine,
        state,
      },);
    },
    initialState,
  );
  return {
    files: sources.files,
    ...(sources.hasLegacy ? { legacy: sources.legacy, } : {}),
  };
}

//endregion Files
