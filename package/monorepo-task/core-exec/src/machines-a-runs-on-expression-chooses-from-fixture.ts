/**
 Reads which machines a job's `runs-on` expression chooses from, for the tests that ask what system a job runs on.

 The workflows write such a choice in one form: a condition in parentheses, then the machine when it holds, then the
 machine when it does not. A machine is one label, or `fromJSON` of a list whose first label names it and whose other
 labels say what it brings.

 @module
 */

/**
 What GitHub Actions starts an expression with.
 */
const EXPRESSION_START = '${{';

/**
 What GitHub Actions ends an expression with.
 */
const EXPRESSION_END = '}}';

/**
 The texts that stand between the two machines of a choice, in the order of the form.
 */
const BETWEEN_THE_MACHINES: ReadonlySet<string> = new Set([
  '&& | || |',
  '&& fromJSON(|) || |',
  '&& | || fromJSON(|)',
  '&& fromJSON(|) || fromJSON(|)',
],);

/**
 What ends the condition. Neither machine holds it, so its last place in the expression is the one that counts.
 */
const END_OF_CONDITION = ') && ';

/**
 The label that names a machine.

 @param written - one label, or a JSON list of labels

 @returns the label, empty when the list holds none

 @example
 ```ts
 machineOf('["a-machine", "its-cache"]'); // 'a-machine'
 ```
 */
function machineOf(written: string,): string {
  if (!written.startsWith('[',)) return written;
  /**
   The labels of the list.
   */
  const labels: unknown = JSON.parse(written,);
  if (!Array.isArray(labels,)) return '';
  /**
   The first of them.
   */
  const first: unknown = labels[0];
  return (typeof first) === 'string' ? first : '';
}

/**
 The machines a `runs-on` expression chooses from.

 @param expression - the value of `runs-on`, with its `${{ }}`

 @returns the label that names each machine, none when the expression has another form

 @example
 ```ts
 machinesChosenBy("${{ (a == 'b') && 'ubuntu-latest' || 'macos-latest' }}"); // ['ubuntu-latest', 'macos-latest']
 ```
 */
export function machinesChosenBy(expression: string,): readonly string[] {
  /**
   The expression without the white space around it.
   */
  const trimmed = expression.trim();
  if ((!trimmed.startsWith(EXPRESSION_START,)) || (!trimmed.endsWith(EXPRESSION_END,))) return [];
  /**
   What stands inside the braces.
   */
  const inner = trimmed.slice(
    EXPRESSION_START.length,
    -EXPRESSION_END.length,
  )
    .trim();
  if ((!inner.startsWith('(',)) || (!inner.includes(END_OF_CONDITION,))) return [];
  /**
   Where the condition's closing parenthesis stands.
   */
  const conditionEnd = inner.lastIndexOf(END_OF_CONDITION,);
  /**
   The texts after the condition, cut at each quote: those with an odd position stood inside quotes.
   */
  const pieces = inner.slice(conditionEnd + 1,)
    .trim()
    .split("'",);
  /**
   What stands outside the quotes, with a bar for each quoted text.
   */
  const form = pieces.filter(function isOutside(
    _piece,
    at,
  ): boolean {
    return (at % 2) === 0;
  },)
    .join('|',);
  if (!BETWEEN_THE_MACHINES.has(form,)) return [];
  return pieces.filter(function isQuoted(
    _piece,
    at,
  ): boolean {
    return (at % 2) === 1;
  },)
    .map(machineOf,);
}
