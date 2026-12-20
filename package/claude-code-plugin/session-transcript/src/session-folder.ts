/**
 Derivation of the session folder that holds a session's `subagents` and
 `tool-results` folders from the path of the session or subagent JSONL file.

 @module
 */

import {
  basename,
  dirname,
  resolve,
} from 'node:path';

/**
 Name of the folder that holds subagent transcript files.
 */
const SUBAGENTS_FOLDER_NAME = 'subagents';

/**
 Extension of session transcript files.
 */
const TRANSCRIPT_EXTENSION = '.jsonl';

/**
 Folder that holds the `subagents` and `tool-results` folders of one session.

 A root file sits at `<session-folder>/<session-id>.jsonl`; a subagent's file
 sits at `<session-folder>/subagents/agent-<id>.jsonl`, as the probes show.

 @param transcriptPath - root session file or a subagent file under `subagents`

 @returns absolute path of the session folder

 @example
 ```ts
 sessionFolderOfTranscript({ transcriptPath: '/projects/p/abc.jsonl' }); // '/projects/p/abc'
 ```
 */
function sessionFolderOfTranscript({ transcriptPath, }: { readonly transcriptPath: string; },): string {
  /**
   Absolute form of the transcript path.
   */
  const resolved = resolve(transcriptPath,);
  /**
   Folder holding the transcript file.
   */
  const directory = dirname(resolved,);
  if (basename(directory,) === SUBAGENTS_FOLDER_NAME) return dirname(directory,);
  if (resolved.endsWith(TRANSCRIPT_EXTENSION,)) {
    return resolved.slice(
      0,
      -TRANSCRIPT_EXTENSION.length,
    );
  }
  return directory;
}

export {
  SUBAGENTS_FOLDER_NAME,
  TRANSCRIPT_EXTENSION,
  sessionFolderOfTranscript,
};
