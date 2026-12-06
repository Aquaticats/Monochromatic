/**
 Composes the deny-list one forbidden-strings CI scan reads, and deletes it once the scan has read it.

 Three layers feed the scanner, and only one of them is a checked-in rules file: the betterleaks-ported baseline ships
 inside the scanner binary and is activated by `--builtin-rules`, the committed shared appendix
 `forbidden-strings.append.txt` holds the non-sensitive repository-wide rules, and the per-repository secret
 `FORBIDDEN_STRINGS_LIST` holds the sensitive literals that must never enter version control.

 The composed file holds the secret's bytes, so it lives under the runner's temporary folder, is readable only by the
 account that wrote it, and is deleted before the step ends, whatever the scan found. The secret's bytes are copied
 straight from the environment into the file and never printed, which is what the workflow's `printenv` redirection
 achieved before.

 @module
 */

import {
  chmod,
  copyFile,
  rm,
  appendFile,
} from 'node:fs/promises';

/**
 The committed shared appendix at the repository root, relative to the checkout.
 */
export const SHARED_APPENDIX_PATH = 'forbidden-strings.append.txt';

/**
 Permission bits of the composed deny-list: readable and writable by its owner alone.

 The shared appendix is readable by everyone, but the composed file also holds the repository secret's bytes.
 */
const RULES_FILE_MODE = 0o600;

/**
 Text the step prints when no secret is configured, so the run's log says which layers the scan read.
 */
export const NO_SECRET_NOTICE = '::notice::FORBIDDEN_STRINGS_LIST secret not set; baseline + shared appendix scan.';

/**
 Composes the deny-list: the committed shared appendix, then the secret's bytes when the repository configures one.

 @param appendix - Path of the committed shared appendix in the checkout

 @param rulesFile - Path the composed deny-list is written to

 @param secret - The `FORBIDDEN_STRINGS_LIST` secret, empty when the repository configures none

 @returns The notice to print, or nothing when the secret was appended

 @example
 ```ts
 const notice = await composeRulesFile({ rulesFile, secret, });
 ```
 */
export async function composeRulesFile(
  {
    appendix,
    rulesFile,
    secret,
  }: {
    readonly appendix: string;
    readonly rulesFile: string;
    readonly secret: string;
  },
): Promise<RuleFileNotice> {
  await copyFile(
    appendix,
    rulesFile,
  );
  await chmod(
    rulesFile,
    RULES_FILE_MODE,
  );
  if (secret === '')
    return { notice: NO_SECRET_NOTICE, };
  // The secret is appended as the environment holds it: `>>` added no line break, so a rule whose last line has none
  // still arrives with none, and the scanner's loader reads it exactly as it reads the appendix.
  await appendFile(
    rulesFile,
    secret,
    'utf8',
  );
  return {};
}

/**
 What the step prints after composing the deny-list.
 */
export type RuleFileNotice = {
  /**
   A line to print, absent when the secret was appended.
   */
  readonly notice?: string;
};

/**
 Deletes the composed deny-list once the scan has read it.

 @param rulesFile - Path of the composed deny-list

 @example
 ```ts
 await removeRulesFile({ rulesFile, });
 ```
 */
export async function removeRulesFile({ rulesFile, }: { readonly rulesFile: string; },): Promise<void> {
  await rm(
    rulesFile,
    { force: true, },
  );
}
