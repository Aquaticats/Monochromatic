//! The few calls into fontconfig that finding the desktop's interface font takes,
//! each behind a value that frees what it made.
//!
//! fontconfig is the C library that keeps a Linux desktop's list of fonts and its rules for choosing one.
//! Rust calls it through `extern "C"` functions,
//! which the compiler cannot check:
//! each such call stands in an `unsafe` block with the reason it is sound.

/// Text as C reads it,
/// borrowed.
/// What:
///     `CStr` is a run of bytes that ends in a zero byte,
/// which is how C writes text.
///     Its siblings are `str` (UTF-8 text with a stored length) and the owned `CString`.
/// Why:
///     fontconfig takes and returns its names and paths in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::CStr;
/// A pointer that cannot be null.
/// What:
///     `NonNull<T>` is an address of a `T` somewhere in memory,
/// known not to be zero.
///     Its siblings are the raw pointers `*const T` and `*mut T`,
/// which may be zero.
/// Why:
///     fontconfig answers zero for "could not";
/// checking once here means no later call gets zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: an object reference that is not `null`.
/// ```
use std::ptr::NonNull;

/// The raw functions of fontconfig.
/// What:
///     `fontconfig_sys` is the crate `yeslogic-fontconfig-sys`:
/// fontconfig's C functions and types declared
///     for Rust and nothing more.
/// It is what the font library under Slint,
/// `fontique`,
/// calls too.
///     `FcConfig`,
/// `FcPattern` and `FcFontSet` are fontconfig's opaque types;
///     the other names are its functions and two constants.
/// Why:
///     The calls have to be the ones `fontique` makes,
/// in its order,
/// to find the same font.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // There is no 1:1 equivalent: a native addon's functions, imported from its `.node` file.
/// import * as fontconfig from './fontconfig.node';
/// ```
use fontconfig_sys::{
    FcConfig, FcConfigBuildFonts, FcConfigDestroy, FcConfigSubstitute, FcFontRenderPrepare,
    FcFontSet, FcFontSetDestroy, FcFontSort, FcInitLoadConfig, FcMatchPattern, FcPattern,
    FcPatternAddString, FcPatternCreate, FcPatternDestroy, FcPatternGetString, FcResultMatch,
};

/// What:
///     A loaded fontconfig configuration and the font lists it read.
///     `struct` declares a record type;
///     the unnamed field holds the address fontconfig gave.
/// Why:
///     Every other call needs it,
///     and it has to be freed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Configuration { #handle: NativeHandle }
/// ```
pub(crate) struct Configuration(
    /// The address of the configuration,
    /// never zero.
    NonNull<FcConfig>,
);

/// What:
///     A list of wanted or found properties of a font:
///     its family,
///     its file and so on.
/// Why:
///     fontconfig is asked and answers in these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pattern = Map<'family' | 'file', string[]>;
/// ```
pub(crate) struct Pattern(
    /// The address of the pattern,
    /// never zero.
    NonNull<FcPattern>,
);

/// What:
///     The fonts fontconfig found for a pattern,
///     best first.
/// Why:
///     The first ones are the desktop's choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sorted = Pattern[];
/// ```
pub(crate) struct Sorted(
    /// The address of the set of fonts,
    /// never zero.
    NonNull<FcFontSet>,
);

/// What:
///     `impl Drop` names what happens when a value goes out of use:
///     Rust calls `drop` then,
///     by itself.
///     `&mut self` is `this`,
///     lent to change.
/// Why:
///     The configuration is memory of the C library,
///     which nothing else frees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// configuration[Symbol.dispose] = () => FcConfigDestroy(handle);
/// ```
impl Drop for Configuration {
    /// Frees the configuration and the font lists it read.
    fn drop(&mut self) {
        // What:     `unsafe { }` marks calls whose soundness the compiler cannot check. `.as_ptr()` is the raw
        //           address inside `NonNull`.
        // Why:      SAFETY: the address came from `FcInitLoadConfig` and is destroyed only here, once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // FcConfigDestroy(this.#handle);
        // ```
        unsafe { FcConfigDestroy(self.0.as_ptr()) };
    }
}

/// Frees a pattern.
impl Drop for Pattern {
    /// Frees the pattern.
    fn drop(&mut self) {
        // SAFETY: the pattern was made or handed over to this value, and is destroyed only here.
        unsafe { FcPatternDestroy(self.0.as_ptr()) };
    }
}

/// Frees a list of found fonts.
impl Drop for Sorted {
    /// Frees the set of fonts.
    fn drop(&mut self) {
        // SAFETY: `FcFontSort` hands the set to the caller, and it is destroyed only here.
        unsafe { FcFontSetDestroy(self.0.as_ptr()) };
    }
}

/// What:
///     `impl Configuration` gives the type its methods.
/// Why:
///     Each call that needs a configuration is a method of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Configuration { static load(); sorted(pattern, trim); }
/// ```
impl Configuration {
    /// What:
    ///     Reads fontconfig's configuration and font lists,
    ///     from its caches where it can.
    ///     `Option<Self>` is "a configuration or nothing";
    ///     `Self` is this type.
    /// Why:
    ///     A system whose fontconfig cannot be read starts the picker the way it did before.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static load(): Configuration | undefined
    /// ```
    pub(crate) fn load() -> Option<Self> {
        // What:     `NonNull::new(address)` is "nothing" for a zero address; `?` then returns nothing at once.
        //           SAFETY: `FcInitLoadConfig` takes no argument and returns a new configuration or zero.
        // Why:      A new configuration, not the one other code of this process shares.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = FcInitLoadConfig(); if (handle === null) return undefined;
        // ```
        let configuration = Self(NonNull::new(unsafe { FcInitLoadConfig() })?);
        // SAFETY: the address is the live configuration `configuration` owns.
        let built = unsafe { FcConfigBuildFonts(configuration.0.as_ptr()) };
        // What:     `(built != 0).then_some(configuration)` is "the configuration when the condition holds, else
        //           nothing"; C writes "true" as a number that is not zero.
        // Why:      Without font lists there is nothing to choose from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return built ? configuration : undefined;
        // ```
        return (built != 0).then_some(configuration);
    }

    /// What:
    ///     The fonts for the family `family`,
    ///     best first,
    ///     the way `fontique` asks:
    ///     a pattern with only that family,
    ///     completed by the configuration's rules and not by `FcDefaultSubstitute`,
    ///     then sorted.
    ///     `&CStr` is borrowed C text;
    ///     `trim` leaves out fonts that add no new characters.
    ///     `Option<(Pattern, Sorted)>` is "the completed pattern and the list,
    ///     or nothing".
    /// Why:
    ///     The pattern is needed again to read each found font.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sorted(family: string, trim: boolean): [Pattern, Pattern[]] | undefined
    /// ```
    pub(crate) fn sorted(
        &self,
        family: &CStr,
        trim: bool,
    ) -> Option<(Pattern, Sorted)> {
        // SAFETY: `FcPatternCreate` takes no argument and returns a new pattern or zero.
        let pattern = Pattern(NonNull::new(unsafe { FcPatternCreate() })?);
        // What:     `fontconfig_sys::constants::FC_FAMILY` is the property's name, "family".
        //           `.as_ptr().cast()` is the raw address of the text, retyped from C's `char` to
        //           fontconfig's unsigned `FcChar8`.
        //           SAFETY: both texts end in a zero byte and live past the call, which copies what it keeps.
        // Why:      This is the whole question: which fonts stand for this family name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pattern.add('family', family);
        // ```
        let added = unsafe {
            FcPatternAddString(
                pattern.0.as_ptr(),
                fontconfig_sys::constants::FC_FAMILY.as_ptr(),
                family.as_ptr().cast(),
            )
        };
        if added == 0 {
            return None;
        }
        // SAFETY: the configuration and the pattern are live; the call changes the pattern in place.
        unsafe { FcConfigSubstitute(self.0.as_ptr(), pattern.0.as_ptr(), FcMatchPattern) };
        // What:     `let mut result` is a number the call writes into; `&raw mut result` is its address.
        //           `i32::from(trim)` is C's 1 or 0. `std::ptr::null_mut()` is the zero address: no character
        //           set is wanted back.
        //           SAFETY: all addresses are live; the returned set is owned by the caller.
        // Why:      The sort is the desktop's order of preference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [fonts, result] = FcFontSort(configuration, pattern, trim);
        // ```
        let mut result = FcResultMatch;
        let found = unsafe {
            FcFontSort(
                self.0.as_ptr(),
                pattern.0.as_ptr(),
                i32::from(trim),
                std::ptr::null_mut(),
                &raw mut result,
            )
        };
        let sorted = Sorted(NonNull::new(found)?);
        if result != FcResultMatch {
            return None;
        }
        // `Some((a, b))` is "there is a value": the pair.
        return Some((pattern, sorted));
    }

    /// What:
    ///     The font at place `place` of `sorted`,
    ///     completed with what `pattern` asked for.
    ///     `usize` is the type lists are indexed with (not `i32`,
    ///     which C counts in).
    ///     Nothing when there is no such place.
    /// Why:
    ///     The family name and the file are read from the completed font,
    ///     as `fontique` reads them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prepared(pattern: Pattern, sorted: Pattern[], place: number): Pattern | undefined
    /// ```
    pub(crate) fn prepared(
        &self,
        pattern: &Pattern,
        sorted: &Sorted,
        place: usize,
    ) -> Option<Pattern> {
        // What:     `sorted.0.as_ref()` reads the C record behind the address: `nfont` is how many fonts it
        //           holds and `fonts` the address of the first. `usize::try_from(...).ok()?` converts C's
        //           number, or returns nothing for a negative one.
        //           SAFETY: the set is live and fontconfig filled those two fields.
        // Why:      Reading past the end would read someone else's memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (place >= fonts.length) return undefined;
        // ```
        let set = unsafe { sorted.0.as_ref() };
        if place >= usize::try_from(set.nfont).ok()? {
            return None;
        }
        // What:     `set.fonts.add(place)` is the address `place` entries further on, and `*` reads the entry
        //           there, itself the address of a pattern.
        //           SAFETY: `place` is less than `nfont`, as the `if` made sure.
        // Why:      This is how C indexes an array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const font = fonts[place];
        // ```
        let font = unsafe { *set.fonts.add(place) };
        // SAFETY: all three are live; the call returns a new pattern the caller owns, or zero.
        let prepared = unsafe { FcFontRenderPrepare(self.0.as_ptr(), pattern.0.as_ptr(), font) };
        return Some(Pattern(NonNull::new(prepared)?));
    }
}

/// Methods of a pattern.
impl Pattern {
    /// What:
    ///     The first text the pattern holds for the property `object`,
    ///     or nothing.
    ///     `Option<&CStr>` borrows the text from the pattern itself;
    ///     it stays valid as long as `self` does,
    ///     which Rust checks.
    /// Why:
    ///     The family name and the file path are such properties.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// first(object: string): string | undefined
    /// ```
    pub(crate) fn first_text(
        &self,
        object: &CStr,
    ) -> Option<&CStr> {
        // `std::ptr::null_mut()` is the zero address, which the call overwrites with the text's address.
        let mut text = std::ptr::null_mut();
        // SAFETY: the pattern is live, `object` ends in a zero byte, and `text` is a place the call may write.
        let result = unsafe { FcPatternGetString(self.0.as_ptr(), object.as_ptr(), 0, &raw mut text) };
        if result != FcResultMatch {
            return None;
        }
        let found = NonNull::new(text)?;
        // What:     `CStr::from_ptr` reads C text up to its zero byte; `.cast()` retypes the address.
        //           SAFETY: fontconfig answered a match, so the address is zero-terminated text owned by the
        //           pattern, which outlives the returned borrow.
        // Why:      The text is read, not copied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return text;
        // ```
        return Some(unsafe { CStr::from_ptr(found.as_ptr().cast_const().cast()) });
    }
}
