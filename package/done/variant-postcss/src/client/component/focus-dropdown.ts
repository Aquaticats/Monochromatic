/**
 `\<focus-dropdown\>`: popover-based dropdown for selecting a focus preset.
 Reads initial value from the `value` attribute and dispatches `change`
 events with `\{ value \}` when a preset is selected.
 */
import { hDom as h, } from '@monochromatic-dev/hyperscript-core/ts';
import { FOCUS_DROPDOWN_STYLES, } from './focus-dropdown-styles.ts';

/**
 Default focus preset options.
 */
const DEFAULT_PRESETS = [
  'Adulting tasks first',
  'Quick wins only',
  'Deep work focus',
];

/**
 `\<focus-dropdown\>` web component for selecting a focus preset.
 */
class FocusDropdown extends HTMLElement {
  /**
   Shadow root for encapsulated rendering.
   */
  readonly #shadow: ShadowRoot;

  /**
   Currently selected preset value.
   */
  #value: string;

  /**
   Initializes the shadow root with empty value.
   */
  constructor() {
    super();
    this.#shadow = this.attachShadow({ mode: 'open', },);
    this.#value = '';
  }

  /**
   Reads initial value from attribute and renders the dropdown.
   */
  connectedCallback(): void {
    this.#value = this.getAttribute('value',)
      ?? 'Select focus...';
    this.#render();
  }

  /**
   Selects a preset, marks it current, updates the display, and dispatches a change event.
   
   @param preset - Preset label
   
   @param textSpan - Text element to update
   
   @param menu - Popover menu to hide
   
   @param optionButtons - Rendered option buttons whose current state is updated
   */
  #selectPreset(
    preset: string,
    textSpan: HTMLElement,
    menu: HTMLElement,
    optionButtons: readonly HTMLElement[],
  ): void {
    this.#value = preset;
    textSpan.textContent = preset;
    for (const option of optionButtons) {
      /**
       Preset value carried by the option's data attribute; absent on options outside the presets list.
       */
      const optionPreset = option
        .dataset
        .preset;
      if (optionPreset === preset) {
        option.setAttribute(
          'aria-current',
          'true',
        );
      }
      else {
        option.removeAttribute(
          'aria-current',
        );
      }
    }
    menu.hidePopover();
    this.dispatchEvent(
      new CustomEvent(
        'change',
        {
          bubbles: true,
          detail: { value: preset, },
        },
      ),
    );
  }

  /**
   Renders the trigger button and popover menu with preset options.
   */
  #render(): void {
    /**
     Pre-bound selector so each option click fires with the correct `this`.
     */
    const selectFn = this.#selectPreset
      .bind(this,);
    /**
     Trigger label span captured so option clicks can update it in place.
     */
    const textSpan = h({
      tag: 'span',
      class: 'text',
      text: this.#value,
    },);
    /**
     Selected value snapshotted so each rendered option knows its current state.
     */
    const selectedValue = this.#value;
    /**
     Rendered option buttons whose `aria-current` follows the selected preset.
     */
    const optionButtons: HTMLElement[] = [];
    /**
     Popover menu captured so option clicks can call `hidePopover()` after selection.
     */
    const menu = h({
      tag: 'ul',
      class: 'menu',
      attrs: { popover: 'auto', },
      children: DEFAULT_PRESETS.map(
        function buildOption(preset: string,): HTMLElement {
          /**
           Attributes for one option button, with `aria-current` when it is the selected preset.
           */
          const attrs: Record<string, string> = {
            type: 'button',
            'data-preset': preset,
          };
          if (preset === selectedValue)
            attrs['aria-current'] = 'true';
          /**
           Native button option so Enter, Space, and Tab act without extra handlers.
           */
          const option = h({
            tag: 'button',
            class: 'option',
            attrs,
            text: preset,
            on: {
              click: function handleOptionClick(): void {
                selectFn(
                  preset,
                  textSpan,
                  menu,
                  optionButtons,
                );
              },
            },
          },);
          optionButtons.push(option,);
          return h({
            tag: 'li',
            children: [option,],
          },);
        },
      ),
    },);

    this.#shadow
      .replaceChildren(
      h({
        tag: 'style',
        text: FOCUS_DROPDOWN_STYLES,
      },),
      h({
        tag: 'button',
        class: 'trigger',
        children: [
          textSpan,
          h({
            tag: 'span',
            class: 'divider',
          },),
          h({
            tag: 'span',
            text: '\u25BC',
          },),
        ],
        on: { click: function onTriggerClick(): void {
          menu.togglePopover();
        }, },
      },),
      menu,
      );
  }
}

customElements.define(
  'focus-dropdown',
  FocusDropdown,
);
