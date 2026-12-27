//! What:
//! Names whose values lead a connection to another place or change who it trusts.
//! Why:
//! A downloaded project could have a key or a certificate check sent to itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function whatItLeads(name: string): string | undefined
//! ```

/// Import the entry type and its shapes.
/// What:
/// `ListedName` is one row of a list and `Shape` says how its text is matched.
/// Why:
/// This module checks both lists with the same matcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListedName, Shape } from './mod';
/// ```
use crate::names_with_extra_power::{
    ListedName,
    Shape,
};

/// Names that change a proxy or a certificate list.
pub mod proxies_and_certificates;

/// Names that change a registry,
/// git configuration,
/// cloud endpoint or emulator host.
pub mod services_and_endpoints;

/// What:
/// Finds what a name does when it leads a connection elsewhere.
/// Why:
/// The decision asks this list after the names that run code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatItLeads(name: string): string | undefined {
///   for (const listed of [...PROXIES, ...SERVICES]) if (fits(listed, name)) return listed.what;
///   return undefined;
/// }
/// ```
pub fn what_it_leads(name: &str) -> Option<&'static str> {
    for listed in proxies_and_certificates::LISTED {
        if fits(listed, name) {
            return Some(listed.what);
        }
    }
    for listed in services_and_endpoints::LISTED {
        if fits(listed, name) {
            return Some(listed.what);
        }
    }
    return None;
}

/// What:
/// Whether a listed entry covers a name.
/// Why:
/// The three shapes are checked in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fits = (listed: ListedName, name: string) =>
///   listed.shape === 'exact' ? name === listed.text : listed.shape === 'prefix' ? name.startsWith(listed.text) : name.endsWith(listed.text);
/// ```
fn fits(
    listed: &ListedName,
    name: &str,
) -> bool {
    return match listed.shape {
        Shape::Exact => name == listed.text,
        Shape::Prefix => name.starts_with(listed.text),
        Shape::Suffix => name.ends_with(listed.text),
    };
}
