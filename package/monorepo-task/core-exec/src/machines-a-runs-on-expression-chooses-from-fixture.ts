/**
 Reads which machines a job's `runs-on` expression chooses from, for the tests that ask what system a job runs on.

 The workflows write such a choice in one form: a condition in parentheses, then the machine when it holds, then the
 machine when it does not. A machine is one label, or `fromJSON` of a list whose first label names it and whose other
 labels say what it brings. A job with a matrix chooses the same way between two keys of the matrix.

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
 The label that names a machine a matrix writes as plain text or as JSON.

 @param written - a label, or the JSON of a label or of a list of labels

 @returns the label, empty when the list holds none

 @example
 ```ts
 labelOfWrittenMachine('"ubuntu-24.04-arm"'); // 'ubuntu-24.04-arm'
 ```
 */
export function labelOfWrittenMachine(written: string,): string {
  if (!written.startsWith('"',)) return machineOf(written,);
  /**
   The label without its quotes.
   */
  const label: unknown = JSON.parse(written,);
  return (typeof label) === 'string' ? label : '';
}

/**
 What stands before the key in an expression that takes a value from the matrix.
 */
const MATRIX_PREFIX = 'matrix.';

/**
 What a choice between two machines says after its condition.

 @param expression - the value of `runs-on`, with its `${{ }}`

 @returns the text from the `&&` on, empty when the expression has another form

 @example
 ```ts
 choiceAfterTheCondition("${{ (a) && 'ubuntu-latest' || 'macos-latest' }}"); // "&& 'ubuntu-latest' || 'macos-latest'"
 ```
 */
function choiceAfterTheCondition(expression: string,): string {
  /**
   The expression without the white space around it.
   */
  const trimmed = expression.trim();
  if ((!trimmed.startsWith(EXPRESSION_START,)) || (!trimmed.endsWith(EXPRESSION_END,))) return '';
  /**
   What stands inside the braces.
   */
  const inner = trimmed.slice(
    EXPRESSION_START.length,
    -EXPRESSION_END.length,
  )
    .trim();
  if ((!inner.startsWith('(',)) || (!inner.includes(END_OF_CONDITION,))) return '';
  return inner.slice(inner.lastIndexOf(END_OF_CONDITION,) + 1,)
    .trim();
}

/**
 The matrix keys a `runs-on` expression chooses between.

 @param expression - the value of `runs-on`, with its `${{ }}`

 @returns both keys, none when the expression has another form

 @example
 ```ts
 matrixKeysChosenBetween('${{ (a) && matrix.runner || fromJSON(matrix.preferred) }}'); // ['runner', 'preferred']
 ```
 */
export function matrixKeysChosenBetween(expression: string,): readonly string[] {
  /**
   What the expression says after its condition.
   */
  const choice = choiceAfterTheCondition(expression,);
  if (!choice.startsWith('&& ',)) return [];
  /**
   The two machines as the expression writes them.
   */
  const machines = choice.slice('&& '.length,)
    .split(' || ',);
  if (machines.length !== 2) return [];
  /**
   The key each of them takes from the matrix, empty for a machine from elsewhere.
   */
  const keys = machines.map(function keyOf(machine,): string {
    /**
     What stands inside `fromJSON()`, or the machine itself.
     */
    const source = (machine.startsWith('fromJSON(',) && machine.endsWith(')',))
      ? machine.slice(
        'fromJSON('.length,
        -1,
      )
      : machine;
    return source.startsWith(MATRIX_PREFIX,) ? source.slice(MATRIX_PREFIX.length,) : '';
  },);
  return keys.includes('',) ? [] : keys;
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
   The texts after the condition, cut at each quote: those with an odd position stood inside quotes.
   */
  const pieces = choiceAfterTheCondition(expression,)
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
