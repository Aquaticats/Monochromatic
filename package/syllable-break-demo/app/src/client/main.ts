/**
 Client-side entry point for the syllable break demo.
 
 Processes user-entered text through TeX hyphenation patterns,
 inserting zero-width spaces at syllable boundaries instead of soft hyphens.
 The browser then wraps at those boundaries without showing a hyphen character.
 */
import { hyphenateSync, } from 'hyphen/en-us';

/**
 Zero-width space character used as an invisible break opportunity.
 */
const ZWS = '\u200B';

/**
 Raised when the page does not hold an element the client script requires.
 */
class MissingPageElementError extends Error {
  /**
   Selector of the element the page does not hold.
   */
  readonly selector: string;

  /**
   @param selector - CSS selector whose element the page does not hold
   */
  constructor(selector: string,) {
    super(
      `The page does not hold an element matching selector "${selector}". `
        + 'Add an element with that selector to the page, or change the selector this script looks up.',
    );
    this.name = 'MissingPageElementError';
    this.selector = selector;
  }
}

/**
 Element type returned for each selector the page must hold.
 */
type RequiredElementBySelector = {
  '#input-text': HTMLTextAreaElement;
  '#output-hyphens-auto': HTMLElement;
  '#output-plain': HTMLElement;
  '#output-zws': HTMLElement;
  '#processed-text': HTMLElement;
  '#width-label': HTMLElement;
  '#width-slider': HTMLInputElement;
};

/**
 Looks up an element the page must hold.
 
 @param selector - CSS selector for the required element
 
 @returns matching element
 
 @throws MissingPageElementError when the page holds no element matching the selector
 */
function requiredElement<const Selector extends keyof RequiredElementBySelector,>(
  selector: Selector,
): RequiredElementBySelector[Selector] {
  /**
   Element matching the selector, or null when the page holds none.
   */
  const element = document.querySelector<RequiredElementBySelector[Selector]>(selector,);
  if (element === null)
    throw new MissingPageElementError(selector,);
  return element;
}

/**
 Inserts zero-width spaces at syllable boundaries in the given text.
 
 Uses TeX hyphenation patterns (via {@link hyphenateSync}) to find syllable
 boundaries, but replaces the default soft hyphen with a {@link ZWS} so the
 browser can break there without rendering a visible hyphen.
 
 @param text - plain text to process
 
 @returns text with zero-width spaces at syllable boundaries
 
 @example
 ```ts
 insertBreakOpportunities('extraordinary');
 // 'ex\u200Btra\u200Bor\u200Bdi\u200Bnary'
 ```
 */
function insertBreakOpportunities(text: string,): string {
  return hyphenateSync(
    text,
    { hyphenChar: ZWS, },
  );
}

/**
 Updates all output containers with hyphenated (via {@link insertBreakOpportunities})
 and plain versions of the input text.
 
 @param text - raw user input
 */
function updateOutputs(text: string,): void {
  /**
   Hyphenated version of the input, computed once and shared across all output containers.
   */
  const processed = insertBreakOpportunities(text,);

  /**
   Output container that renders text with zero-width spaces inserted at syllable boundaries.
   */
  const zwsOutput = requiredElement('#output-zws',);
  /**
   Output container that renders raw text styled with CSS hyphens: auto, for comparison.
   */
  const hyphensAutoOutput = requiredElement('#output-hyphens-auto',);
  /**
   Output container that renders raw text without any break opportunities, as a control.
   */
  const plainOutput = requiredElement('#output-plain',);
  /**
   Debug view that surfaces the otherwise-invisible zero-width spaces as middle-dot markers.
   */
  const processedDisplay = requiredElement('#processed-text',);

  zwsOutput.textContent = processed;
  hyphensAutoOutput.textContent = text;
  plainOutput.textContent = text;
  /**
   Show the zero-width spaces as visible markers for debugging
   */
  processedDisplay.textContent = processed.replaceAll(
    ZWS,
    '\u00B7',
  );
}

/**
 Reads the width slider value and applies it to all output containers.
 */
function updateWidth(): void {
  /**
   Width slider that drives the inline-size of every output container.
   */
  const slider = requiredElement('#width-slider',);
  /**
   Label that mirrors the current slider value next to the slider control.
   */
  const widthLabel = requiredElement('#width-label',);

  /**
   Slider position formatted as a ch-unit length, shared by every output container and the label.
   */
  const value = `${slider.value}ch`;
  for (const selector of [
    '#output-zws',
    '#output-hyphens-auto',
    '#output-plain',
  ] as const) {
    /**
     Current output container in the iteration, resolved from its selector.
     */
    const el = requiredElement(selector,);
    el.style
      .inlineSize = value;
  }
  widthLabel.textContent = value;
}

/**
 Default sample text demonstrating scientific terminology that CSS hyphens: auto may not cover.
 */
const DEFAULT_TEXT = 'Ribulose-1,5-bisphosphate carboxylase/oxygenase';

/**
 Input textarea where the user types or pastes the text to process.
 */
const textarea = requiredElement('#input-text',);
/**
 Range slider that adjusts the width of the output containers.
 */
const slider = requiredElement('#width-slider',);

textarea.value = DEFAULT_TEXT;
textarea.addEventListener(
  'input',
  function handleInput(): void {
    // Planted cost for the red speed-test run.
    const plantedStart = performance.now();
    while ((performance.now() - plantedStart) < 100) {
      // Busy wait until the planted processor cost is spent.
    }
    updateOutputs(textarea.value,);
  },
);
slider.addEventListener(
  'input',
  function handleSlider(): void {
    updateWidth();
  },
);

updateOutputs(DEFAULT_TEXT,);
updateWidth();
