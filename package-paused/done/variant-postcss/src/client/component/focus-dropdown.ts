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

   @param trigger - Trigger button whose expanded state follows the menu
   */
  #selectPreset(
    preset: string,
    textSpan: HTMLElement,
    menu: HTMLElement,
    optionButtons: readonly HTMLElement[],
    trigger: HTMLElement,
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
    trigger.setAttribute(
      'aria-expanded',
      'false',
    );
    trigger.focus();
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
     Trigger button whose expanded state follows the popover menu.
     */
    const trigger = h({
      tag: 'button',
      class: 'trigger',
      attrs: {
        'aria-haspopup': 'true',
        'aria-expanded': 'false',
      },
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
    },);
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
                  trigger,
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

    trigger.addEventListener(
      'click',
      function onTriggerClick(): void {
        menu.togglePopover();
        trigger.setAttribute(
          'aria-expanded',
          String(menu.matches(':popover-open'),),
        );
      },
    );
    /**
     Moves focus to one option, wrapping past either end of the list.

     @param index - Option index to focus
     */
    function focusOption(index: number,): void {
      /**
       Number of rendered option buttons.
       */
      const count = optionButtons.length;
      /**
       Option index wrapped into the rendered list.
       */
      const wrapped = ((index % count) + count) % count;
      optionButtons[wrapped]
        ?.focus();
    }
    trigger.addEventListener(
      'keydown',
      function onTriggerKeyDown(event: KeyboardEvent): void {
        if ((event.key !== 'ArrowDown') && (event.key !== 'ArrowUp'))
          return;
        event.preventDefault();
        if (!menu.matches(':popover-open')) {
          menu.togglePopover();
          trigger.setAttribute(
            'aria-expanded',
            'true',
          );
        }
        /**
         Index of the selected preset in the rendered options.
         */
        const selectedIndex = optionButtons.findIndex(
          function isSelected(option: HTMLElement): boolean {
            return option.dataset
              .preset
              === selectedValue;
          },
        );
        /**
         First option index for the pressed arrow direction.
         */
        const startIndex = Math.max(
          selectedIndex,
          0,
        );
        focusOption(
          (event.key === 'ArrowDown')
            ? startIndex
            : startIndex - 1,
        );
      },
    );
    optionButtons.forEach(function attachOptionKeyDown(
      option,
      index,
    ) {
      option.addEventListener(
        'keydown',
        function handleOptionKeyDown(event: KeyboardEvent): void {
          if (event.key === 'ArrowDown') {
            event.preventDefault();
            focusOption(index + 1,);
            return;
          }
          if (event.key === 'ArrowUp') {
            event.preventDefault();
            focusOption(index - 1,);
            return;
          }
          if (event.key === 'Home') {
            event.preventDefault();
            focusOption(0,);
            return;
          }
          if (event.key === 'End') {
            event.preventDefault();
            focusOption(optionButtons.length - 1,);
            return;
          }
          if (event.key === 'Escape') {
            event.preventDefault();
            menu.hidePopover();
            trigger.setAttribute(
              'aria-expanded',
              'false',
            );
            trigger.focus();
          }
        },
      );
    },);
    menu.addEventListener(
      'toggle',
      function onMenuToggle(event: Event): void {
        /**
         Popover state carried by the native `toggle` event.
         */
        const newState: unknown = Reflect.get(
          event,
          'newState',
        );
        trigger.setAttribute(
          'aria-expanded',
          String(newState === 'open'),
        );
      },
    );

    this.#shadow
      .replaceChildren(
      h({
        tag: 'style',
        text: FOCUS_DROPDOWN_STYLES,
      },),
      trigger,
      menu,
      );
  }
}

customElements.define(
  'focus-dropdown',
  FocusDropdown,
);
