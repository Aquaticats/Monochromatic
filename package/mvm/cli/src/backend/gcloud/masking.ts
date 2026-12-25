/**
 Masking what a `gcloud` command prints: provider links, addresses, UUIDs,
 numeric identifiers, account names and tokens out, and the project id reduced
 to its first two characters and an ellipsis, as `bl...`.

 Machine names beginning `mvm-`, zone names and machine type names stay readable
 so a diagnostic names what it is about, and the project id is masked wherever
 it appears, bare or inside a resource path.

 @module
 */

import { excerptOfCommandOutput, } from '../command-output-excerpt.ts';
import {
  looksMaskedWhole,
  maskProviderTokens,
} from '../mask-provider-identifiers.ts';

//region Constants

/**
 Prefix of project resource paths maskable as one token's project segment.
 */
const PROJECT_PATH_PREFIX = 'projects/';

//endregion Constants

//region Masking

/**
 Reduces a project id to its masked form: its first two characters and an
 ellipsis, as `bl...`.

 @param project - project id to mask

 @returns the masked form

 @example
 ```ts
 shortProjectForm('blue-example-project'); // 'bl...'
 ```
 */
export function shortProjectForm(project: string,): string {
  if (project === '')
    return '';
  return `${project.slice(
    0,
    2,
  )}...`;
}

/**
 Replaces what looks like a provider's link, address, identifier or account in
 one line of the command's output with `<masked>`, and every occurrence of the
 project id with its masked form.

 The scanner makes one linear pass over the text: URLs are masked whole, every
 other token is masked when it has an address, UUID, email, numeric identifier
 or long opaque token shape, and the project id is reduced to its first two
 characters and an ellipsis wherever it appears.

 Every message that quotes the command takes its words from here, so a long text
 is also cut to its two ends here ({@link excerptOfCommandOutput}), after masking.
 What matches words in a command's output reads the streams themselves.

 @param project - project id to mask, or empty text when none is known

 @param text - text the command printed

 @returns the same text with such tokens masked, a long one cut to its ends

 @example
 ```ts
 maskGcloudText({ project: 'blue-example', text: 'error near 203.0.113.7 in blue-example' });
 // 'error near <masked> in bl...'
 ```
 */
export function maskGcloudText({
  project,
  text,
}: {
  readonly project?: string;
  readonly text: string;
},): string {
  /**
   Project id as the local value, empty when the caller knew none.
   */
  const projectId = project ?? '';
  /**
   Masked form of the project id.
   */
  const shortProject = shortProjectForm(projectId,);
  return excerptOfCommandOutput(maskProviderTokens({
    rewriteToken: function maskedProjectToken(token,): string {
      if (token.startsWith(PROJECT_PATH_PREFIX,)) {
        /**
         Project id the path names, for a caller that knew none, and the rest of the path.
         */
        const [
          named = '',
          ...segments
        ] = token.slice(PROJECT_PATH_PREFIX.length,)
          .split('/',);
        return (projectId === '')
          ? [
            `${PROJECT_PATH_PREFIX}${shortProjectForm(named,)}`,
            ...segments,
          ].join('/',)
          : token.split(projectId,)
            .join(shortProject,);
      }
      if (looksMaskedWhole(token,))
        return '<masked>';
      return (projectId === '') ? token : token.split(projectId,)
        .join(shortProject,);
    },
    text,
  },),);
}

//endregion Masking
