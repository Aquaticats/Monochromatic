/**
 What one drawing side reports for one example in one variant: every named element's place, size, and what a
 screen reader gets. Slint and Compose both write this shape, and the comparison reads nothing else.
 */

/**
 One named element as one side measured it. Places and sizes are in logical pixels from the window's top left.
 */
export type ElementMeasurement = {
  /**
   The element's name: the Slint id's local part, and the Compose test tag.
   */
  readonly name: string;
  /**
   The drawing element's kind, used to choose the tolerance between text and a box.
   */
  readonly kind: string;
  /**
   Left edge in logical pixels.
   */
  readonly x: number;
  /**
   Top edge in logical pixels.
   */
  readonly y: number;
  /**
   Width in logical pixels.
   */
  readonly width: number;
  /**
   Height in logical pixels.
   */
  readonly height: number;
  /**
   Normalized screen-reader role, absent when it has none.
   */
  readonly role?: string;
  /**
   Screen-reader name, the label or the text for plain text; absent when it has none.
   */
  readonly label?: string;
  /**
   Screen-reader value, when the element has one.
   */
  readonly value?: string;
  /**
   Screen-reader description, when it has one.
   */
  readonly description?: string;
  /**
   Checked state, when the element can be checked.
   */
  readonly checked?: boolean;
  /**
   Whether the element accepts input; a screen reader treats an unset state as enabled.
   */
  readonly enabled: boolean;
  /**
   Selected state, when the element can be selected.
   */
  readonly selected?: boolean;
  /**
   Screen-reader actions the element offers, sorted.
   */
  readonly actions: readonly string[];
};

/**
 One side's whole report for one example in one variant.
 */
export type SideMeasurement = {
  /**
   Example name: the folder name under the examples directory.
   */
  readonly example: string;
  /**
   Variant name, as {@link variantName} makes it.
   */
  readonly variant: string;
  /**
   Window width in logical pixels.
   */
  readonly width: number;
  /**
   Window height in logical pixels.
   */
  readonly height: number;
  /**
   Named elements in tree order: the screen reader's order.
   */
  readonly elements: readonly ElementMeasurement[];
  /**
   How long this side took to draw this example in this variant, in milliseconds.
   */
  readonly elapsedMs: number;
};

/**
 One entry of a case file: the example folder's `case.json`.
 */
export type CaseFile = {
  /**
   Exported Slint component to draw.
   */
  readonly component: string;
  /**
   Width of the window in logical pixels.
   */
  readonly width: number;
  /**
   Height of the window in logical pixels.
   */
  readonly height: number;
  /**
   Whether the example asks for right-to-left as an extra set of variants.
   */
  readonly rtl?: boolean;
  /**
   Slint source, relative to the case file; defaults to the folder name plus `.slint`.
   */
  readonly slint?: string;
  /**
   Slint source the Compose window is generated from, when it differs from the drawn Slint wrapper.
   */
  readonly generateSlint?: string;
  /**
   Exported Slint component the Compose window is generated for.
   */
  readonly generateComponent?: string;
  /**
   Compose file, relative to the case file, when it is not the folder's `<name>.kt`.
   */
  readonly kotlin?: string;
  /**
   Name in the Compose example registry that draws this screen.
   */
  readonly entry: string;
  /**
   Whether the Compose window Kotlin is generated from the Slint file by compose-from-slint.
   */
  readonly generated?: boolean;
  /**
   Variant names the case file asks for, or undefined for every variant.
   */
  readonly variants?: readonly string[];
  /**
   Slint language edition the viewer uses, or undefined for the viewer's default.
   */
  readonly edition?: string;
  /**
   Experimental Slint features the viewer enables for this case.
   */
  readonly experimentalFeatures?: readonly string[];
  /**
   Optional state the example asks the bench to put the screen into before drawing.
   */
  readonly state?: {
    /**
     The asked state.
     */
    readonly kind: 'pressed' | 'hovered' | 'focused';
    /**
     Named element the state is applied to.
     */
    readonly element: string;
  };
};
