/**
 Takes apart one line of an `strace -f -tt -T -y -Y` log by looking for its marks in order.

 This file imports nothing: the guest of the imitated storage run gets this folder alone.

 @packageDocumentation
 */

/**
 Stands for a line that does not have the asked form.
 */
export const NOT_THAT_FORM: unique symbol = Symbol('strace log text that lacks the parts a reader looks for',);

/**
 The parts every line of the log begins with, and what follows them.
 */
export type TraceLine = {
  readonly id: string;
  readonly thread: string;
  readonly hours: string;
  readonly minutes: string;
  readonly seconds: string;
  readonly rest: string;
};

/**
 What a finished call returned and how long it took, both as written.
 */
export type CallEnd = {
  readonly result: string;
  readonly duration: string;
};

/**
 What a resumed call's line begins with, before the call's name.
 */
const RESUMED = '<... ';

/**
 The other characters of a system call's name beside digits.
 */
const NAME_LETTERS = '_abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ';

/**
 Digits of an hour or a minute in a time of day.
 */
const CLOCK_DIGITS = 2;

/**
 Tells whether a character is one of the ten digits.

 @param character - one character, or the empty string past a text's end

 @returns whether it is a digit
 */
function isDigit(character: string,): boolean {
  return (character !== '') && '0123456789'.includes(character,);
}

/**
 Tells whether a character is a space.

 @param character - one character, or the empty string past a text's end

 @returns whether it is a space
 */
function isSpace(character: string,): boolean {
  return character === ' ';
}

/**
 Tells whether a character can be part of a system call's name.

 @param character - one character, or the empty string past a text's end

 @returns whether it is a letter, a digit or an underscore
 */
function isNameCharacter(character: string,): boolean {
  return isDigit(character,) || ((character !== '') && NAME_LETTERS.includes(character,));
}

/**
 Gives where a run of characters of one kind ends.

 @param text - text to look in

 @param from - where the run begins

 @param belongs - whether a character is of the kind

 @returns index of the first character after the run
 */
function runEnd(
  {
    text,
    from,
    belongs,
  }: {
    readonly text: string;
    readonly from: number;
    readonly belongs: (character: string,) => boolean;
  },
): number {
  for (let at = from;; at += 1) {
    if (!belongs(text.charAt(at,),))
      return at;
  }
}

/**
 Gives where a run of digits ends.

 @param text - text to look in

 @param from - where the run begins

 @returns index of the first character after the digits
 */
function digitsEnd({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number
},): number {
  return runEnd({
    text,
    from,
    belongs: isDigit,
  },);
}

/**
 Takes apart a line such as `7<main> 10:00:00.000000 fsync(3</mnt/d/a>) = 0 <0.001000>`: the thread's id and name, the
 time of day, and the rest.

 @param line - one line of the log

 @returns the parts, or {@link NOT_THAT_FORM} when the line does not begin that way

 @example
 ```ts
 traceLine('7<main> 10:00:00.000000 +++ exited with 0 +++',);
 ```
 */
export function traceLine(line: string,): TraceLine | typeof NOT_THAT_FORM {
  /**
   Where the thread id ends.
   */
  const idEnd = digitsEnd({
    text: line,
    from: 0,
  },);
  /**
   Where the thread's name ends.
   */
  const nameEnd = line.indexOf(
    '>',
    idEnd,
  );
  if ((idEnd === 0) || (line.charAt(idEnd,) !== '<')
    || (nameEnd === (-1)))
    return NOT_THAT_FORM;
  /**
   Where the hours begin.
   */
  const hoursAt = runEnd({
    text: line,
    from: nameEnd + 1,
    belongs: isSpace,
  },);
  /**
   Where the minutes begin.
   */
  const minutesAt = hoursAt + CLOCK_DIGITS
    + 1;
  /**
   Where the seconds begin.
   */
  const secondsAt = minutesAt + CLOCK_DIGITS
    + 1;
  /**
   Where the fraction of a second begins.
   */
  const fractionAt = secondsAt + CLOCK_DIGITS
    + 1;
  /**
   Where the time of day ends.
   */
  const timeEnd = digitsEnd({
    text: line,
    from: fractionAt,
  },);
  if ((hoursAt === (nameEnd
    + 1))
    || (digitsEnd({
      text: line,
      from: hoursAt,
    },) !== (hoursAt
      + CLOCK_DIGITS))
    || (line.charAt(minutesAt - 1,) !== ':')
    || (digitsEnd({
      text: line,
      from: minutesAt,
    },) !== (minutesAt
      + CLOCK_DIGITS))
    || (line.charAt(secondsAt - 1,) !== ':')
    || (digitsEnd({
      text: line,
      from: secondsAt,
    },) !== (secondsAt
      + CLOCK_DIGITS))
    || (line.charAt(fractionAt - 1,) !== '.')
    || (timeEnd === fractionAt)
    || (line.charAt(timeEnd,) !== ' '))
    return NOT_THAT_FORM;
  return {
    id: line.slice(
      0,
      idEnd,
    ),
    thread: line.slice(
      idEnd + 1,
      nameEnd,
    ),
    hours: line.slice(
      hoursAt,
      minutesAt - 1,
    ),
    minutes: line.slice(
      minutesAt,
      secondsAt - 1,
    ),
    seconds: line.slice(
      secondsAt,
      timeEnd,
    ),
    rest: line.slice(timeEnd + 1,),
  };
}

/**
 Gives the name of the call that begins or resumes a line.

 @param whole - a call's text, without thread and time

 @returns the name, or the empty string when the text begins with none

 @example
 ```ts
 callName('<... read resumed>) = 60 <0.500000>',);
 ```
 */
export function callName(whole: string,): string {
  /**
   Where the name begins.
   */
  const from = whole.startsWith(RESUMED,) ? RESUMED.length : 0;
  return whole.slice(
    from,
    runEnd({
      text: whole,
      from,
      belongs: isNameCharacter,
    },),
  );
}

/**
 Reads the end of a finished call, such as `= 60 <0.500000>`: the first number after an equals sign, and the time in the
 angle brackets that close the line.

 @param whole - a call's text, without thread and time

 @returns both, or {@link NOT_THAT_FORM} when the call has no such end

 @example
 ```ts
 callEnd('fsync(3</mnt/d/a>) = 0 <0.001000>',);
 ```
 */
export function callEnd(whole: string,): CallEnd | typeof NOT_THAT_FORM {
  /**
   Where the duration's bracket opens.
   */
  const open = whole.lastIndexOf('<',);
  /**
   What stands in the last brackets.
   */
  const duration = whole.slice(
    open + 1,
    -1,
  );
  /**
   Where the whole seconds of the duration end.
   */
  const point = digitsEnd({
    text: duration,
    from: 0,
  },);
  if ((!whole.endsWith('>',))
    || (open === (-1))
    || (point === 0)
    || (duration.charAt(point,) !== '.')
    || ((point + 1) === duration.length)
    || (digitsEnd({
      text: duration,
      from: point + 1,
    },) !== duration.length))
    return NOT_THAT_FORM;
  for (let equals = whole.indexOf('= ',); equals !== (-1); equals = whole.indexOf(
    '= ',
    equals + 1,
  )) {
    /**
     Where the returned number begins.
     */
    const from = equals + '= '.length;
    /**
     Where its digits begin, after a minus sign.
     */
    const digits = whole.charAt(from,) === '-' ? from + 1 : from;
    /**
     Where they end.
     */
    const end = digitsEnd({
      text: whole,
      from: digits,
    },);
    if ((end > digits) && (end <= open))
      return {
        result: whole.slice(
          from,
          end,
        ),
        duration,
      };
  }
  return NOT_THAT_FORM;
}
