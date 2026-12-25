/**
 Reading what one `gcloud` command printed as JSON, or saying why it could not
 be read: the command was ended, it refused, or its text is no whole JSON.

 @module
 */

import { maskGcloudText, } from './masking.ts';
import type { GcloudAnswer, } from './runner.ts';

//region Reading an answer

/**
 An answer that did not arrive whole: the command was ended before it finished,
 or its JSON stops in the middle. Asking again may bring the whole of it, which
 asking again about a refusal would not.
 */
export class GcloudAnswerNotWholeError extends Error {
  /**
   Name a log prints beside the words.
   */
  override readonly name = 'GcloudAnswerNotWholeError';
}

/**
 Whether text that did not parse begins as a JSON list or object does, so that it
 was cut or damaged rather than never JSON.

 @param stdout - what the command printed on standard output

 @returns whether it begins with a bracket or a brace
 */
function beginsAsJson(stdout: string,): boolean {
  /**
   The output without leading space.
   */
  const text = stdout.trimStart();
  return text.startsWith('[',) || text.startsWith('{',);
}

/**
 Parses the JSON the command printed, or throws the command's own error with
 the project id masked.

 @param answer - what one run of the command answered

 @param project - project id to mask in the error words, or empty text

 @param what - operation named in the error, such as `instances list`

 @returns the parsed JSON value

 @throws {@link GcloudAnswerNotWholeError} when the deadline or a signal ended the
 command, or its JSON stops in the middle

 @throws Error when the answer's status is nonzero or its standard output is not
 JSON, naming the operation and the command's masked words, a long output cut to
 its ends

 @example
 ```ts
 const records = parseGcloudJson({ answer, project, what: 'instances list' });
 ```
 */
export function parseGcloudJson({
  answer,
  project,
  what,
}: {
  readonly answer: GcloudAnswer;
  readonly project?: string;
  readonly what: string;
},): unknown {
  /**
   The command's words from both streams as the end of a message, masked, or
   nothing when it wrote none. Only a refusal reads them: masking a listing of
   megabytes that then parses would be work for nothing.

   @param lead - what stands between the message and the words

   @returns the words behind the lead, or empty text
   */
  function quoted(lead: string,): string {
    /**
     The words as a message quotes them.
     */
    const said = maskGcloudText({
      ...(project === undefined ? {} : { project, }),
      text: `${answer.stderr}${answer.stdout}`.trim(),
    },);
    return (said === '') ? '' : `${lead}${said}`;
  }
  if (answer.apiUnanswered === true) {
    throw new GcloudAnswerNotWholeError(
      `the gcloud command for ${what} got no answer${quoted('; it said: ',)}`,
    );
  }
  if (answer.timedOut) {
    throw new GcloudAnswerNotWholeError(
      `the gcloud command for ${what} did not finish before its deadline and was ended${
        (answer.deadlineMs === undefined) ? '' : `; that deadline was ${String(answer.deadlineMs,)}ms`
      }${quoted('; it said: ',)}`,
    );
  }
  if (answer.signalName !== undefined) {
    throw new GcloudAnswerNotWholeError(
      `the gcloud command for ${what} was ended by ${answer.signalName} before it finished${quoted('; it said: ',)}`,
    );
  }
  if ((answer.status !== undefined) && (answer.status !== 0)) {
    throw new Error(
      `the gcloud command for ${what} exited ${String(answer.status,)}${quoted(': ',)}`,
    );
  }
  try {
    return JSON.parse(answer.stdout,);
  }
  catch (error) {
    if (beginsAsJson(answer.stdout,)) {
      throw new GcloudAnswerNotWholeError(
        `the gcloud command for ${what} printed JSON that is cut off or damaged${quoted('; it said: ',)}`,
        { cause: error, },
      );
    }
    throw new Error(
      `the gcloud command for ${what} printed no JSON${quoted('; it said: ',)}`,
      { cause: error, },
    );
  }
}

//endregion Reading an answer
