/**
 Reading one file's text or many files' texts at one commit, as the checks compare the two ends of a range.

 Imports only \`node:\` builtins and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import {
  fileTextOf,
  fileTextsOf,
} from './ci-push-checks-git-file-texts.ts';
import type {
  CommitTextReader,
  CommitTextsReader,
} from './ci-push-checks-package-tests-check.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

/**
 The single-file and many-file readers of one commit's tree.

 @param runner - runs Git on the commit

 @param commit - the commit the files are read from

 @returns one reader for one path and one for many paths

 @example
 \`\`\`ts
 const { textAt, textsAt } = commitTextReadersOf({ runner, commit: head });
 \`\`\`
 */
export function commitTextReadersOf({
  runner,
  commit,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
},): {
  readonly textAt: CommitTextReader;
  readonly textsAt: CommitTextsReader;
} {
  return {
    textAt: async function textAt({ commit: at, path, },): Promise<string> {
      /**
       The file there, when there is one.
       */
      const text = await fileTextOf({
        runner,
        commit: at,
        path,
      },);
      return text.present ? text.value : '';
    },
    textsAt: async function textsAt({ commit: at, paths, },): Promise<ReadonlyMap<string, string>> {
      return await fileTextsOf({
        runner,
        commit: at,
        paths,
      },);
    },
  };
}
