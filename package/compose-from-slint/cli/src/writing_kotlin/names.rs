//! Kotlin names made from written Slint names.
//!
//! What:
//! it turns component,
//! property,
//! callback and element ids into Kotlin identifiers while keeping the written
//! names readable beside the `.slint` file.
//! Why:
//! one rule for every name keeps state fields,
//! calls and expressions naming the same Kotlin identifier.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function camel(name: string): string
//! export function pascal(name: string): string
//! ```

/// What:
/// `camel(name)` turns a kebab-case or snake-case name into lowerCamelCase.
/// Why:
/// `icon-only` becomes `iconOnly` and `m-label` becomes `mLabel`,
/// so the written name stays visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function camel(name: string): string { return name.replace(/[-_](.)/g, (_, c) => c.toUpperCase()); }
/// ```
pub fn camel(name: &str) -> String {
    // Accumulate the identifier piece by piece.
    let mut out = String::new();
    // Uppercase the next character after a separator.
    let mut uppercase_next = false;
    // Walk each character of the written name.
    for character in name.chars() {
        // Separators mark the next letter for upper-casing.
        if character == '-' || character == '_' {
            uppercase_next = true;
            continue;
        }
        // Upper-case the first letter after a separator; every other letter keeps its case.
        if uppercase_next {
            out.push(character.to_uppercase().next().unwrap_or(character));
            uppercase_next = false;
        } else {
            out.push(character);
        }
    }
    // Return the Kotlin identifier.
    return out;
}

/// What:
/// `pascal(name)` turns a kebab-case or snake-case name into PascalCase.
/// Why:
/// enum values such as `no-wrap` and `tab-list` become Kotlin enum constants `NoWrap` and `TabList`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pascal(name: string): string { return name.split(/[-_]/).map(w => w[0].toUpperCase() + w.slice(1)).join(''); }
/// ```
pub fn pascal(name: &str) -> String {
    // Accumulate the PascalCase identifier.
    let mut out = String::new();
    // Start each new word with an upper-case letter.
    let mut start_word = true;
    // Walk each character of the written name.
    for character in name.chars() {
        // Separators end the current word.
        if character == '-' || character == '_' {
            start_word = true;
            continue;
        }
        // Upper-case the first letter of each word; keep the rest.
        if start_word {
            out.push(character.to_uppercase().next().unwrap_or(character));
            start_word = false;
        } else {
            out.push(character);
        }
    }
    // Return the PascalCase identifier.
    return out;
}

/// What:
/// `type_name(component_or_type_name)` is the Kotlin class name of a component or element type.
/// Why:
/// `OpenPill` stays `OpenPill` and a kebab-case name becomes PascalCase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function typeName(name: string): string { return pascal(name); }
/// ```
pub fn type_name(name: &str) -> String {
    // Component ids are already PascalCase; kebab-case ids use pascal().
    return pascal(name);
}

/// What:
/// `state_class(component_name)` is the Kotlin state class of a written component.
/// Why:
/// the page names `OpenPill`'s state class `OpenPillState`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateClass(name: string): string { return `${typeName(name)}State`; }
/// ```
pub fn state_class(component_name: &str) -> String {
    // Append `State` to the component's Kotlin type name.
    return format!("{}State", type_name(component_name));
}

/// What:
/// `compose_name(component_name)` is the Kotlin composable name of a written component.
/// Why:
/// the page keeps `OpenPill` as the composable name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function composeName(name: string): string { return typeName(name); }
/// ```
pub fn compose_name(component_name: &str) -> String {
    // The composable keeps the component's own type name.
    return type_name(component_name);
}

/// What:
/// `property_field(property_name)` is the Kotlin field name of a written property or callback.
/// Why:
/// `icon-only` becomes `iconOnly` on the state class and item state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function propertyField(name: string): string { return camel(name); }
/// ```
pub fn property_field(property_name: &str) -> String {
    // Kebab-case property names become lowerCamelCase identifiers.
    return camel(property_name);
}
