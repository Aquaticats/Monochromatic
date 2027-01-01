/**
 What a line an add prints says: whether it is a sign of work, which step of the add it names, and which of the wrapper's two quiet
 windows that step runs under.

 The wrapper prints two kinds of line while an add runs, and neither is printed because something moved
 (`package/git-policy/cli/src/native/worktree/add_standing_notice.rs`,
 `package/git-policy/cli/src/native/push/wait_progress.rs`):

 - its standing notice, one every `ADD_STANDING_NOTICE_REPEAT` while the add runs, naming the step the add is in and how long the
   add has run;
 - its notice of a Git child it waits for, one every `CLI_GIT_WAIT_NOTICE_SECONDS` while that child runs, naming the child, its
   class and how long that wait has lasted.

 Both are printed by a clock, so neither may keep a wedged add alive: a copy that stopped moving prints the same standing notice
 for ever. What they do carry is the step, and both the step and the seconds restart when a new step or a new wait begins, so a
 notice whose step or child changed, or whose count went back, is a line the add printed because something moved. Every other line
 is one too: Git's own `Updating files: 12% (3221/26836)` meter, the note that a worktree was not made as a snapshot, and every
 report the wrapper writes when a step ends.

 @module
 */

import {
  classOfAGitRun,
  type GitStepClass,
} from './quiet-windows-of-the-git-wrapper.ts';

//region The two notices the wrapper prints from a clock

/**
 The head of the warning the wrapper's standing notice starts with, quoted from `notice_line_on_route` in
 `add_standing_notice.rs`.
 */
const STANDING_NOTICE_HEAD = 'monochromatic-git-policy-cli: `git worktree add` is still running after ';

/**
 The head of the notice of a Git child the wrapper waits for, quoted from `child_wait_line` in `wait_progress.rs`.
 */
const CHILD_NOTICE_HEAD = 'monochromatic-git-policy-cli: still waiting for ';

/**
 The words between a notice's elapsed figure and the rest of its sentence, which end the step phrase of a standing notice.
 */
const STANDING_STEP_ENDS_AT = '. Nothing here waits';

/**
 The `; ` that separates a notice's elapsed figure from what it says next.
 */
const FIGURE_ENDS_AT = '; ';

/**
 The words before the process number of the child a notice waits for.
 */
const CHILD_PROCESS_HEAD = ' (process ';

/**
 The words a child's class follows in its notice, which the wrapper takes from `ChildClass::label`.
 */
const QUICK_CLASS_WORDS = 'a quick query step';

/**
 The words a Git run's step sentence puts before the subcommand, from `step_sentence` in
 `add_standing_notice_step_words.rs`.
 */
const GIT_STEP_HEAD = "it is in Git's own `git ";

/**
 The character that closes the backtick a Git run's name sits in.
 */
const BACKTICK = '`';

/**
 The first character a digit can be.
 */
const FIRST_DIGIT = '0';

/**
 The last character a digit can be.
 */
const LAST_DIGIT = '9';

/**
 A figure a line does not hold, as a symbol so no figure can be mistaken for it.
 */
const NO_FIGURE: unique symbol = Symbol('the line holds no such figure',);

/**
 A line that is no timer notice, as a symbol so no notice can be mistaken for one.
 */
const NOT_A_TIMER_NOTICE: unique symbol = Symbol('this line is not a timer notice from the wrapper clock',);

/**
 What a notice says happened, when the line is one of the two the wrapper prints from a clock.

 `identity` is what the notice is about, without its elapsed figure: the step phrase of a standing notice, or the child and its
 class in a child notice. `seconds` is how long that step or child has lasted, as the notice counts it.
 */
type TimerNotice = {
  /**
   What the notice names, with its own elapsed figure taken out.
   */
  readonly identity: string;

  /**
   How long the step or the wait the notice names has lasted, in whole seconds as the notice prints it.
   */
  readonly seconds: number;

  /**
   The step phrase of a standing notice, kept so the ending line can name what the add was doing.
   */
  readonly stepWords?: string;

  /**
   The kind of step a notice names, when the sentence says it is one Git run.
   */
  readonly stepClass?: GitStepClass;
};

/**
 Reads the whole number a text starts with.

 @param text - what follows a phrase the figure comes after

 @returns the figure, and where it ends, or nothing when no digit starts the text

 @example
 ```ts
 const figure = digitsAtTheStart({ text: '300 seconds with no sign of work', });
 ```
 */
function digitsAtTheStart({ text, }: { readonly text: string },): {
  readonly value: number;

  /**
   Where the figures end, so the words after them can be read.
   */
  readonly end: number;
} | typeof NO_FIGURE {
  /**
   Where the digits end.
   */
  const end = countOfLeadingDigits({ text, },);
  if (end === 0) {
    return NO_FIGURE;
  }
  return {
    value: Number(text.slice(
      0,
      end,
    ),),
    end,
  };
}

/**
 Counts the digits a text starts with.

 @param text - the text to read

 @returns how many digits it starts with, which is none when it starts with anything else

 @example
 ```ts
 const digits = countOfLeadingDigits({ text: '300 seconds' });
 ```
 */
function countOfLeadingDigits({ text, }: { readonly text: string },): number {
  for (let end = 0;; end += 1) {
    /**
     The character at that place, which is empty text once the text has ended.
     */
    const character = text[end] ?? '';
    if ((character < FIRST_DIGIT) || (character > LAST_DIGIT)) {
      return end;
    }
  }
}

/**
 Reads the whole seconds a notice prints after a phrase.

 @param notice - the notice's text

 @param after - the phrase the figure follows, which holds no figure of its own

 @returns the figure, or nothing when that phrase is not there or no whole number follows it

 @example
 ```ts
 const seconds = secondsAfter({ notice, after: 'still running after ', });
 ```
 */
function secondsAfter({
  notice,
  after,
}: {
  readonly notice: string;
  readonly after: string;
},): number | typeof NO_FIGURE {
  /**
   Where the phrase ends, and so where the figure starts.
   */
  const at = notice.indexOf(after,);
  if (at === (-1)) {
    return NO_FIGURE;
  }
  /**
   The figure the text after the phrase starts with.
   */
  const figure = digitsAtTheStart({ text: notice.slice(at + after.length,), },);
  return ((typeof figure) === 'symbol') ? NO_FIGURE : figure.value;
}

/**
 Reads the step a standing notice says the add is in.

 A step the wrapper runs as one Git process says so in its own name, `git ` and the subcommand
 (`add_timing_steps::git_step_label`),
 so the class of that step is the class the wrapper gives that subcommand.
 Every other sentence names a step of the add itself, whose work is the copy this bound exists for, and the wrapper gives an add no
 quick class.

 @param stepWords - the phrase between the add's elapsed figure and the fixed end of the sentence

 @returns what the notice says of the step: its kind, and the words a reader reads

 @example
 ```ts
 const step = stepInStandingNotice({ stepWords: 'it is in Git\'s own `git ls-files`', });
 ```
 */
function stepInStandingNotice({ stepWords, }: { readonly stepWords: string },): {
  readonly stepClass: GitStepClass;

  /**
   The words the notice says of the step, which the ending line quotes.
   */
  readonly stepWords: string;
} {
  /**
   Where the subcommand of a Git run starts, when the sentence names one.
   */
  const atRun = stepWords.indexOf(GIT_STEP_HEAD,);
  /**
   The subcommand, read to the backtick that closes it.
   */
  const subcommand = (atRun === (-1))
    ? undefined
    : stepWords.slice(atRun + GIT_STEP_HEAD.length,)
      .split(BACKTICK,)[0];
  return {
    stepClass: classOfAGitRun((subcommand === undefined) ? {} : { subcommand, },),
    stepWords,
  };
}

/**
 Reads a line as one of the wrapper's two timer notices.

 @param line - the line an add printed

 @returns what the notice says, or nothing when the line is no timer notice

 @example
 ```ts
 const notice = timerNoticeIn({ line, });
 ```
 */
function timerNoticeIn({ line, }: { readonly line: string },): TimerNotice | typeof NOT_A_TIMER_NOTICE {
  if (line.startsWith(STANDING_NOTICE_HEAD,)) {
    /**
     How long the add has run, which every standing notice of one add counts up.
     */
    const seconds = secondsAfter({
      notice: line,
      after: STANDING_NOTICE_HEAD,
    },);
    if ((typeof seconds) === 'symbol') {
      return NOT_A_TIMER_NOTICE;
    }
    /**
     Where the phrase the add is in begins, past the figure and the `; ` that follows the word seconds.
     */
    const atStepWords = line.indexOf(
      FIGURE_ENDS_AT,
      STANDING_NOTICE_HEAD.length,
    );
    /**
     The step phrase, which ends where the sentence's fixed ending begins.
     */
    const stepWords = (atStepWords === (-1))
      ? undefined
      : line.slice(atStepWords + FIGURE_ENDS_AT.length,)
        .split(STANDING_STEP_ENDS_AT,)[0]
        ?.trim();
    if ((stepWords === undefined) || (stepWords === '')) {
      return NOT_A_TIMER_NOTICE;
    }
    return {
      identity: stepWords,
      seconds,
      ...stepInStandingNotice({ stepWords, },),
    };
  }
  if (line.startsWith(CHILD_NOTICE_HEAD,)) {
    /**
     Where the child's own words end: the wrapper names its class there, and the process after it.
     */
    const endOfTheChild = line.indexOf(CHILD_PROCESS_HEAD,);
    if (endOfTheChild === (-1)) {
      return NOT_A_TIMER_NOTICE;
    }
    /**
     How long the wait the notice names has lasted, which the sentence says past the child's words.
     */
    const seconds = secondsAfter({
      notice: line.slice(endOfTheChild,),
      after: ' after ',
    },);
    if ((typeof seconds) === 'symbol') {
      return NOT_A_TIMER_NOTICE;
    }
    /**
     The child and its class, which is what the wait is about.
     */
    const identity = line.slice(
      CHILD_NOTICE_HEAD.length,
      endOfTheChild,
    );
    return {
      identity,
      seconds,
      // A step the wrapper never ends keeps no window, and the launcher is then the only bound such a step has, so it is read as
      // the longer of the two.
      stepClass: identity.includes(QUICK_CLASS_WORDS,) ? 'quick-query' : 'bulk',
    };
  }
  // The wrapper's own wait for the commit service to make a snapshot ahead prints once, and names the seconds it has waited: it
  // is no repeating timer, and the next line of any kind is read on its own.
  return NOT_A_TIMER_NOTICE;
}

//endregion The two notices the wrapper prints from a clock

//region What a reader keeps between lines

/**
 What the lines of one add have said so far, which the next line is read against.
 */
export type ReadingOfAnAdd = {
  /**
   The notice about the same step or the same child as the last one, when the last timer notice named it.
   */
  readonly lastNotice?: TimerNotice;

  /**
   Which of the wrapper's windows holds now, which follows the step the add last said it is in.
   */
  readonly stepClass: GitStepClass;

  /**
   What the add last said it is doing, for the line a launcher writes when it ends the add.
   */
  readonly stepWords?: string;
};

/**
 A fresh reading, before the add printed anything: no notice yet, and the window of the add's own work.

 An add whose first line has not come is either starting or in the copy of the checkout's ignored state, and neither is a Git run
 the wrapper gives the quick window to: the copy is the work this bound exists for, and the wrapper gives a step it does not know
 the longer window (`class_of` in `child_class.rs`).

 @returns the reading an add starts with

 @example
 ```ts
 const reading = aFreshReading();
 ```
 */
export function aFreshReading(): ReadingOfAnAdd {
  return { stepClass: classOfAGitRun({},), };
}

/**
 What one line of an add says.
 */
export type LineMeaning = {
  /**
   Whether the line is a sign the add is working: a step or a child it was not in before, one whose count restarted, or a line
   the wrapper prints for something that happened rather than for the clock.
   */
  readonly signOfWork: boolean;

  /**
   What the lines say after this one.
   */
  readonly reading: ReadingOfAnAdd;
};

/**
 Reads one line of an add against what its lines said before it.

 @param reading - what the add's lines said before this one

 @param line - the line the add printed, without its line break

 @returns whether that line is a sign of work, and what the lines say after it

 @example
 ```ts
 const meaning = meaningOfALine({ reading, line: 'monochromatic-git-policy-cli: still waiting for git ls-files, a bulk step (process 930303) after 10 seconds; ...', });
 ```
 */
export function meaningOfALine({
  reading,
  line,
}: {
  readonly reading: ReadingOfAnAdd;
  readonly line: string;
},): LineMeaning {
  /**
   The text of the line, without what carries it back to the start of its own line.
   */
  const text = line.trim();
  /**
   The timer notice this line is, when it is one.
   */
  const notice = timerNoticeIn({ line: text, },);
  if ((typeof notice) === 'symbol') {
    // Anything the wrapper or Git prints that is no timer notice is printed because something happened: a meter that moved, a
    // step that ended, a check that found something. Such a line says nothing of the step the add is in, so it keeps the reading
    // the lines had.
    return {
      signOfWork: (text !== ''),
      reading,
    };
  }
  /**
   What the notice before this one said, when it was about the same kind of thing.
   */
  const before = reading.lastNotice;
  /**
   Whether this notice is about something other than the last one, or counts less than it did, which only a new wait does.
   */
  const moved = (before?.identity !== notice.identity) || (notice.seconds < (before?.seconds ?? 0));
  return {
    signOfWork: moved,
    reading: {
      lastNotice: notice,
      stepClass: notice.stepClass ?? reading.stepClass,
      ...(notice.stepWords === undefined ? {} : { stepWords: notice.stepWords, }),
    },
  };
}

//endregion What a reader keeps between lines
