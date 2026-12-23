//! What:
//!     Answers where the input being handled came from and what kind of device sent it,
//!     as Windows' `GetCurrentInputMessageSource` reports it.
//! Why:
//!     Only input Windows calls HARDWARE may count as a person's answer,
//!     while touch and pen contacts are handled without the mouse rest rule,
//!     and touchpad stays a pointer like the mouse.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type InputDevice = 'mouse' | 'touchpad' | 'touch' | 'pen' | 'other';
//! type ClickSource = { device: InputDevice; hardware: boolean };
//! function currentClickSource(): ClickSource;
//! ```

/// What:
///     `enum InputDevice` names the kind of device that Windows attributed the input message to.
/// Why:
///     Touch and pen contacts arrive as direct contact and need no pointer rest,
///     while mouse and touchpad move a pointer and keep the rest rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputDevice = 'mouse' | 'touchpad' | 'touch' | 'pen' | 'other';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputDevice {
    /// What:
    ///     `InputDevice::Mouse` means Windows reported `IMDT_MOUSE`.
    /// Why:
    ///     A mouse pointer must rest on a button and must arrive by hardware movement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'mouse'
    /// ```
    Mouse,
    /// What:
    ///     `InputDevice::Touchpad` means Windows reported `IMDT_TOUCHPAD`.
    /// Why:
    ///     A touchpad moves the pointer,
    ///     so it stays under the mouse rest rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'touchpad'
    /// ```
    Touchpad,
    /// What:
    ///     `InputDevice::Touch` means Windows reported `IMDT_TOUCH`.
    /// Why:
    ///     A finger comes down and is a click at once,
    ///     so only the window settle applies.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'touch'
    /// ```
    Touch,
    /// What:
    ///     `InputDevice::Pen` means Windows reported `IMDT_PEN`.
    /// Why:
    ///     A pen tip comes down and is a click at once,
    ///     so only the window settle applies.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'pen'
    /// ```
    Pen,
    /// What:
    ///     `InputDevice::Other` covers unavailable or unknown device kinds.
    /// Why:
    ///     Window messages and failed calls have no device and take the pointer rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'other'
    /// ```
    Other,
}

/// What:
///     `impl InputDevice` holds the shared questions asked about a device kind.
/// Why:
///     The pointer rest,
///     direct contact and hover rules all branch on the same device facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace InputDevice { function isDirectContact(d: InputDevice): boolean; function movesPointer(d: InputDevice): boolean; }
/// ```
impl InputDevice {
    /// What:
    ///     `fn is_direct_contact(self) -> bool` says whether the device touches the screen directly.
    /// Why:
    ///     Touch and pen contacts are clicks at once and need no pointer rest or arrival.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function isDirectContact(d: InputDevice): boolean
    /// ```
    pub fn is_direct_contact(self) -> bool {
        // What: Treat only touch and pen as direct contact.
        // Why: Mouse and touchpad move a pointer and keep the rest rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return d === 'touch' || d === 'pen';
        // ```
        return matches!(self, InputDevice::Touch | InputDevice::Pen);
    }

    /// What:
    ///     `fn moves_pointer(self) -> bool` says whether the device moves a pointer with hover.
    /// Why:
    ///     Every device except touch and pen keeps the pointer rest,
    ///     including an unknown source whose hover change still marks the button unready.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function movesPointer(d: InputDevice): boolean
    /// ```
    pub fn moves_pointer(self) -> bool {
        // What: Treat every device except direct-contact touch and pen as a pointer device.
        // Why: Unknown sources still record an unready hover entry instead of being ignored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return !d.isDirectContact();
        // ```
        return !self.is_direct_contact();
    }
}

/// What:
///     `struct ClickSource` pairs the device kind with whether Windows called the input HARDWARE.
/// Why:
///     The answer author depends on the hardware origin,
///     and the readiness rule also depends on the device kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClickSource = { device: InputDevice; hardware: boolean };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClickSource {
    /// What:
    ///     `device: InputDevice` is the device kind each message reported.
    /// Why:
    ///     Direct-contact devices skip pointer rest and arrival.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // device: InputDevice
    /// ```
    pub device: InputDevice,
    /// What:
    ///     `hardware: bool` is true only when Windows reported `IMO_HARDWARE`.
    /// Why:
    ///     Only that origin may count as a person's answer instead of needing permission.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // hardware: boolean
    /// ```
    pub hardware: bool,
}

/// What:
///     `impl ClickSource` builds the two origin cases for a device in tests and code.
/// Why:
///     Constructing a source stays one plain value without hidden fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace ClickSource { function hardware(d: InputDevice): ClickSource; function notHardware(d: InputDevice): ClickSource; }
/// ```
impl ClickSource {
    /// What:
    ///     `fn hardware(device: InputDevice) -> ClickSource` builds a HARDWARE source.
    /// Why:
    ///     Real hardware input of any supported device is represented by this one value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function hardware(device: InputDevice): ClickSource
    /// ```
    pub fn hardware(device: InputDevice) -> ClickSource {
        // What: Pair the given device with the hardware origin `true`.
        // Why: Tests and callers that mean real hardware input construct their source here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { device, hardware: true };
        // ```
        return ClickSource {
            device,
            hardware: true,
        };
    }

    /// What:
    ///     `fn not_hardware(device: InputDevice) -> ClickSource` builds a non-HARDWARE source.
    /// Why:
    ///     Injected input and window messages need the permission mark.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function notHardware(device: InputDevice): ClickSource
    /// ```
    pub fn not_hardware(device: InputDevice) -> ClickSource {
        // What: Pair the given device with the non-hardware origin `false`.
        // Why: Tests and callers that mean injected input construct their source here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { device, hardware: false };
        // ```
        return ClickSource {
            device,
            hardware: false,
        };
    }
}

/// Import the Windows function that reports the current input message's source.
/// What:
///     `GetCurrentInputMessageSource` fills an `INPUT_MESSAGE_SOURCE` for the message being handled.
/// Why:
///     Windows labels both the device kind and the origin,
///     which separates real touch and pen from injected input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GetCurrentInputMessageSource } from 'windows-sys/Win32/UI/Input';
/// ```
#[cfg(windows)]
use windows_sys::Win32::UI::Input::GetCurrentInputMessageSource;

/// Import the hardware-origin constant.
/// What:
///     `IMO_HARDWARE` is the origin id `INPUT_MESSAGE_SOURCE` reports for input
///     a hardware device generated.
/// Why:
///     `current_click_source` compares the message's origin with this constant
///     to set `ClickSource::hardware`,
/// which decides whether a click counts as a person's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const IMO_HARDWARE = 1;
/// ```
#[cfg(windows)]
use windows_sys::Win32::UI::Input::IMO_HARDWARE;

/// Import the mouse device constant.
/// What:
///     `IMDT_MOUSE` is the device kind `INPUT_MESSAGE_SOURCE` reports for a mouse.
/// Why:
///     `current_click_source` maps this kind to `InputDevice::Mouse`,
///     the device the pointer rest rule applies to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const IMDT_MOUSE = 2;
/// ```
#[cfg(windows)]
use windows_sys::Win32::UI::Input::IMDT_MOUSE;

/// Import the pen device constant.
/// What:
///     `IMDT_PEN` is the device kind `INPUT_MESSAGE_SOURCE` reports for a pen or stylus.
/// Why:
///     `current_click_source` maps this kind to `InputDevice::Pen`,
///     whose contact answers directly after the window settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const IMDT_PEN = 8;
/// ```
#[cfg(windows)]
use windows_sys::Win32::UI::Input::IMDT_PEN;

/// Import the touch device constant.
/// What:
///     `IMDT_TOUCH` is the device kind `INPUT_MESSAGE_SOURCE` reports for a touch screen.
/// Why:
///     `current_click_source` maps this kind to `InputDevice::Touch`,
///     whose contact answers directly after the window settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const IMDT_TOUCH = 4;
/// ```
#[cfg(windows)]
use windows_sys::Win32::UI::Input::IMDT_TOUCH;

/// Import the touchpad device constant.
/// What:
///     `IMDT_TOUCHPAD` is the device kind `INPUT_MESSAGE_SOURCE` reports for a touchpad.
/// Why:
///     `current_click_source` maps this kind to `InputDevice::Touchpad`,
///     which moves a pointer and so keeps the mouse pointer rest rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const IMDT_TOUCHPAD = 16;
/// ```
#[cfg(windows)]
use windows_sys::Win32::UI::Input::IMDT_TOUCHPAD;

/// Import the structure the call fills with device type and origin.
/// What:
///     `INPUT_MESSAGE_SOURCE` holds the `deviceType` and `originId` fields
///     `GetCurrentInputMessageSource` writes.
/// Why:
///     `current_click_source` declares one on its stack as the place the call writes its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputMessageSource = { deviceType: number; originId: number };
/// ```
#[cfg(windows)]
use windows_sys::Win32::UI::Input::INPUT_MESSAGE_SOURCE;

/// What:
///     `fn current_click_source() -> ClickSource` asks Windows for the device and origin
///     of the input message currently being handled.
/// Why:
///     Buttons,
///     choices and list rows all use this one reading to apply the origin and device rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentClickSource(): ClickSource
/// ```
#[cfg(windows)]
pub fn current_click_source() -> ClickSource {
    // What: Prepare zeroed storage for the call's answer.
    // Why: A failed call must not read uninitialised values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let source = { deviceType: 0, originId: 0 };
    // ```
    let mut source = INPUT_MESSAGE_SOURCE {
        deviceType: 0,
        originId: 0,
    };
    // What: Ask Windows to fill the source for the message being handled now.
    // Why: The answer describes the message currently being dispatched.
    // Gotcha: This is an unsafe foreign call; the pointer must stay valid for the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = unsafe { GetCurrentInputMessageSource(&mut source) };
    // ```
    let ok = unsafe { GetCurrentInputMessageSource(&mut source) };
    // What: Map the device constant into the kind this crate uses.
    // Why: Touch and pen are direct contact while touchpad stays a pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const device = deviceFromConstant(source.deviceType);
    // ```
    let device = match source.deviceType {
        // What: Recognise a mouse.
        // Why: Mouse keeps the pointer rest rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // IMDT_MOUSE => InputDevice::Mouse
        // ```
        IMDT_MOUSE => InputDevice::Mouse,
        // What: Recognise a touchpad.
        // Why: A touchpad moves a pointer like the mouse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // IMDT_TOUCHPAD => InputDevice::Touchpad
        // ```
        IMDT_TOUCHPAD => InputDevice::Touchpad,
        // What: Recognise touch.
        // Why: Touch is direct contact and skips pointer rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // IMDT_TOUCH => InputDevice::Touch
        // ```
        IMDT_TOUCH => InputDevice::Touch,
        // What: Recognise pen.
        // Why: Pen is direct contact and skips pointer rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // IMDT_PEN => InputDevice::Pen
        // ```
        IMDT_PEN => InputDevice::Pen,
        // What: Treat every other device value as other.
        // Why: Unavailable and window-message input have no device and take the pointer rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // _ => InputDevice::Other
        // ```
        _ => InputDevice::Other,
    };
    // What: Treat a successful call with origin HARDWARE as hardware input.
    // Why: Injected and system input must not count as a person's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hardware = ok !== 0 && source.originId === IMO_HARDWARE;
    // ```
    let hardware = ok != 0 && source.originId == IMO_HARDWARE;
    // What: Return the device and origin together.
    // Why: Readiness and the answer author both need them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { device, hardware };
    // ```
    if hardware {
        return ClickSource::hardware(device);
    }
    return ClickSource::not_hardware(device);
}

/// What:
///     `fn current_click_source() -> ClickSource` is the non-Windows stub used by Linux builds and tests.
/// Why:
///     The pure logic compiles on Linux;
///     no Linux window exists to produce any input source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentClickSource(): ClickSource { return { device: 'other', hardware: false }; }
/// ```
#[cfg(not(windows))]
pub fn current_click_source() -> ClickSource {
    // What: Return an unknown device with a non-hardware origin.
    // Why: Tests pass ClickSource values directly to the pure logic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { device: 'other', hardware: false };
    // ```
    return ClickSource {
        device: InputDevice::Other,
        hardware: false,
    };
}
