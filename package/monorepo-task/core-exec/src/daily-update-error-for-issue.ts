/**
 Select diagnostic text to publish without changing the local journal or check results.

 @module
 */

import { isHexText, } from './fetch-rust-dependencies-lock-file.ts';
import { isDigits, } from './daily-update-first-error.ts';
import type {
  CheckResult,
  FirstError,
} from './daily-update-package-check-types.ts';

/**
 A Pants collision can print competing files, beginning with a digest and a byte count.
 The bounded tail can start in the digest, as in the December 22 run of issue 7190.

 @param line - one line kept in the bounded excerpt

 @returns whether the next lines contain file contents
 */
function startsFileDump(line: string,): boolean {
  if (!line.endsWith(':',)) return false;
  /**
   Label Pants prints after each file number.
   */
  const header = 'file digest=';
  /**
   Text separating the digest from the byte count.
   */
  const separator = ' size=';
  /**
   Start of the byte count label in this header candidate.
   */
  const size = line.lastIndexOf(separator,);
  if (size === (-1)) return false;
  if (!isDigits(line.slice(
    size + separator.length,
    -1,
  ),)) return false;
  /**
   Position of the label, absent when the retained output starts within the digest.
   */
  const prefix = line.lastIndexOf(
    header,
    size,
  );
  /**
   Full or truncated digest between the labels.
   */
  const digest = line.slice(
    (prefix === (-1)) ? 0 : (prefix + header.length),
    size,
  );
  return (digest !== '') && isHexText(digest,);
}

/**
 Leave binary data, undecodable bytes and file contents in the local log.
 A bare output tail may start midway through a file, so do not publish a prefix of such a tail.

 @param text - error field or output tail being considered for publication

 @returns whether publishing this text could copy a file dump
 */
function needsLocalInspection(text: string,): boolean {
  if (text.includes('\0',) || text.includes('\uFFFD',)) return true;
  return text.split('\n',)
    .some(startsFileDump,);
}

/**
 A readable explanation when the tool printed file contents in place of a diagnostic.
 */
const LOCAL_OUTPUT = 'The check printed non-text data or file contents. Inspect the local journal for the original output.';

/**
 First error to show for a check that did not pass, with a stand-in when it printed no error line.

 @param result - the failed or stopped result

 @returns the error

 @example
 ```ts
 const error = errorOf(result,);
 ```
 */
export function errorOf(result: CheckResult,): FirstError {
  /**
   An identified diagnostic takes precedence over the unclassified output tail.
   */
  const { firstError, } = result;
  if (firstError !== undefined) {
    if (needsLocalInspection(firstError.message,) || needsLocalInspection(firstError.code,)) {
      return {
        code: needsLocalInspection(firstError.code,) ? '' : firstError.code,
        message: 'the diagnostic contains file data',
        excerpt: LOCAL_OUTPUT,
      };
    }
    if (!needsLocalInspection(firstError.excerpt,)) return firstError;
    /**
     First compiler line, which may still be readable when the continuation holds file contents.
     */
    const { excerpt, } = firstError;
    /**
     Only retain the initial line of a diagnostic whose continuation cannot be included.
     */
    const [firstLine = '',] = excerpt.split(
      '\n',
      1,
    );
    return {
      ...firstError,
      excerpt: needsLocalInspection(firstLine,) ? LOCAL_OUTPUT : `${firstLine}\n${LOCAL_OUTPUT}`,
    };
  }
  /**
   The bounded tail of the check's own output, empty when none was kept.
   */
  const outputTail = result.outputTail ?? '';
  if (outputTail !== '') {
    return {
      code: '',
      message: 'the check failed without printing a line that starts with error',
      excerpt: needsLocalInspection(outputTail,) ? LOCAL_OUTPUT : outputTail,
    };
  }
  return {
    code: '',
    message: 'the check failed without printing a line that starts with error',
    excerpt: 'the check failed without printing a line that starts with error; run the command below for its output',
  };
}
