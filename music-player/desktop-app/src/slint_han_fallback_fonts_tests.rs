//! Unit tests for selecting and appending Chinese fallback families in `slint_han_fallback_fonts.rs`.
//!
//! What:
//! The tests use a font collection with no system fonts and register the bundled Roboto Flex font under
//! invented family names,
//! so they prove the selection and fallback update on any system without Windows fonts installed.
//! Why:
//! the font logic must work without a Windows machine,
//! while the startup call itself stays Windows-only.

use super::*;

/// Import `Arc` so each test font blob shares its byte buffer through the thread-safe reference counter.
/// What:
/// `Arc<T>` is a thread-safe shared-ownership pointer (sibling `Rc<T>` is single-threaded);
/// fontique's `Blob` requires its backing data to be `Send + Sync`.
/// Why:
/// `Blob::new` takes an `Arc<dyn AsRef<[u8]> + Send + Sync>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS shares objects through garbage-collected references; no Arc wrapper is needed.
/// ```
use std::sync::Arc;

/// Import fontique's collection and registration types for the synthetic collection.
/// What:
/// `fontique` is the font enumeration and fallback library behind Slint's text rendering;
/// `CollectionOptions` controls shared storage and system font loading,
/// `FontInfoOverride` replaces the family name written inside the font file,
/// and `Blob` carries the font bytes.
/// Why:
/// the test builds a collection from the bundled Roboto Flex font under the real Chinese family names,
/// so it never depends on which fonts the host has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Blob, Collection, CollectionOptions, FontInfoOverride } from "fontique";
/// ```
use slint::fontique_013::fontique::{
    Blob,
    CollectionOptions,
    FontInfoOverride,
};

/// What:
/// `BUNDLED_FONT_BYTES` is the bundled Roboto Flex font used as test data.
/// Why:
/// it is an installed file of this package,
/// so registering it gives a family identifier on every test machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bundledFontBytes = readFileSync("../../../font/roboto-flex/android-res/font/roboto_flex.ttf");
/// ```
const BUNDLED_FONT_BYTES: &[u8] =
    include_bytes!("../../../font/roboto-flex/android-res/font/roboto_flex.ttf");

/// What:
/// `register_family` registers `BUNDLED_FONT_BYTES` in `collection` under the family name `name`
/// and returns that family's identifier.
/// Why:
/// a collection without system fonts needs one real registered family per invented installed font,
/// and overriding the family name lets the bundled Latin font stand in for a Chinese family.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registerFamily(collection: Collection, name: string): FamilyId {
///   const blob = Blob.new(interFontBytes);
///   const registered = collection.registerFonts(blob, { familyName: name });
///   return registered[0][0];
/// }
/// ```
fn register_family(
    collection: &mut Collection,
    name: &str,
) -> FamilyId {
    // What:
    // `blob` is a new font blob owning a copy of the bundled font bytes;
    // `Blob::new` wraps an `Arc` in a fontique handle with a unique id.
    // Why:
    // `register_fonts` consumes a `Blob`, and each fake family needs its own registration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blob = Blob.new(new Uint8Array(interFontBytes));
    // ```
    let blob: Blob<u8> = Blob::new(Arc::new(BUNDLED_FONT_BYTES.to_vec()));
    // What:
    // `override_info` sets the family name fontique sees to `name`.
    // Why:
    // the bundled Roboto Flex font otherwise registers as Roboto Flex,
    // not as one of the Windows Chinese family names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overrideInfo = { familyName: name };
    // ```
    let override_info: FontInfoOverride<'_> = FontInfoOverride {
        family_name: Some(name),
        ..Default::default()
    };
    // What:
    // `registered` is the list of `(FamilyId, Vec<FontInfo>)` entries fontique created;
    // `.first()` takes the first entry and `.expect(...)` unwraps the present `Option` or panics with the message.
    // Why:
    // the bundled font is a single-face file,
    // so its first registration is the family the test needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const registered = collection.registerFonts(blob, overrideInfo);
    // if (registered.length === 0) throw new Error("the test font did not register");
    // ```
    let registered = collection.register_fonts(blob, Some(override_info));
    let first_entry = registered
        .first()
        .expect("the test font should register a family");
    // What:
    // `return first_entry.0;` hands back the `FamilyId` of that registered family.
    // Why:
    // the test needs the identifier to set and read fallback lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return firstEntry[0];
    // ```
    return first_entry.0;
}

/// What:
/// `wanted_families_are_kept_in_order_and_missing_ones_are_left_out` checks the pure selection.
/// Why:
/// the function must return installed wanted families in wanted order and drop absent names
/// without producing an error or message.
#[test]
fn wanted_families_are_kept_in_order_and_missing_ones_are_left_out() {
    // What:
    // `available` is a made-up family list in no particular wanted order.
    // Why:
    // the test proves output order follows `CHINESE_FONT_FAMILIES`, not input order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const available = ["Arial", "SimSun", "Microsoft YaHei UI"];
    // ```
    let available: [String; 4] = [
        "Arial".to_owned(),
        "SimSun".to_owned(),
        "Microsoft YaHei UI".to_owned(),
        "Noto Sans".to_owned(),
    ];
    // What:
    // `selected` is the selection of `CHINESE_FONT_FAMILIES` from `available`.
    // Why:
    // only installed families should be returned, in wanted order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selected = familiesToAdd(available, CHINESE_FONT_FAMILIES);
    // ```
    let selected: Vec<String> = families_to_add(&available, &CHINESE_FONT_FAMILIES);
    // What:
    // `assert_eq!` compares the selection with the two installed wanted names in wanted order.
    // Why:
    // this catches both a wrong order and an absent family slipping through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(selected, ["Microsoft YaHei UI", "SimSun"]);
    // ```
    assert_eq!(
        selected,
        vec!["Microsoft YaHei UI".to_owned(), "SimSun".to_owned(),]
    );
    // What:
    // `families_to_add(&[], ...)` with an empty available list should select nothing.
    // Why:
    // a machine with no wanted Chinese font must leave every name out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(familiesToAdd([], CHINESE_FONT_FAMILIES), []);
    // ```
    let empty: Vec<String> = families_to_add(&[], &CHINESE_FONT_FAMILIES);
    assert!(empty.is_empty());
}

/// What:
/// `a_shared_collection_keeps_the_existing_han_fallback_first_and_appends_the_installed_families`
/// checks the collection update through a clone,
/// as Slint shares the collection across its contexts.
/// Why:
/// Slint's `shared_collection()` returns a clone sharing storage,
/// so a mutation through one clone must show in the other,
/// the existing fallback family must remain first,
/// and uninstalled wanted families must be absent.
#[test]
fn a_shared_collection_keeps_the_existing_han_fallback_first_and_appends_the_installed_families() {
    // What:
    // `collection` is a shared font collection with no system fonts.
    // Why:
    // `shared: true` mirrors Slint's shared storage, and `system_fonts: false` makes the test
    // independent of fonts installed on the host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collection = Collection.new({ shared: true, systemFonts: false });
    // ```
    let mut collection: Collection = Collection::new(CollectionOptions {
        shared: true,
        system_fonts: false,
    });
    // What:
    // `existing_id` identifies a family that already stands first in the Han fallback list.
    // Why:
    // the test checks that adding Chinese families keeps this earlier family first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const existingId = registerFamily(collection, "Existing Han Fallback");
    // ```
    let existing_id: FamilyId = register_family(&mut collection, "Existing Han Fallback");
    // What:
    // `yahei_ui_id` identifies the installed Microsoft YaHei UI family.
    // Why:
    // it is the first wanted family that should be appended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const yaheiUiId = registerFamily(collection, "Microsoft YaHei UI");
    // ```
    let yahei_ui_id: FamilyId = register_family(&mut collection, "Microsoft YaHei UI");
    // What:
    // `jhenghei_ui_id` identifies the installed Microsoft JhengHei UI family.
    // Why:
    // it is the third wanted family; Microsoft YaHei and SimSun are left unregistered to prove
    // missing fonts are skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const jhengheiUiId = registerFamily(collection, "Microsoft JhengHei UI");
    // ```
    let jhenghei_ui_id: FamilyId = register_family(&mut collection, "Microsoft JhengHei UI");
    // What:
    // `key` is the default fallback key for the Han script.
    // Why:
    // it is the key Slint's shaping reads for Han characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = new FallbackKey(Script.fromBytes("Hani"), null);
    // ```
    let key: FallbackKey = FallbackKey::new(Script::from_bytes(*b"Hani"), None);
    // What:
    // `set_fallbacks` installs `existing_id` as the first Han fallback family and returns
    // `true` because the default Hani key is tracked.
    // Why:
    // the test starts from a non-empty fallback list so it can check that the new families follow it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // collection.setFallbacks(key, [existingId]);
    // ```
    let tracked_existing: bool = collection.set_fallbacks(key, std::iter::once(existing_id));
    assert!(tracked_existing);
    // What:
    // `slint_view` is a second clone of the shared collection, standing in for Slint's font context.
    // Why:
    // mutating the first clone must be visible through this second one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slintView = collection.clone();
    // ```
    let mut slint_view: Collection = collection.clone();
    // What:
    // `added` is the list of family names `append_installed_chinese_fallbacks` appended.
    // Why:
    // it checks that installed wanted families are added in wanted order and absent ones are skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const added = appendInstalledChineseFallbacks(collection, CHINESE_FONT_FAMILIES);
    // ```
    let added: Vec<String> =
        append_installed_chinese_fallbacks(&mut collection, &CHINESE_FONT_FAMILIES);
    // What:
    // `assert_eq!` checks the added names against the two registered wanted names in wanted order.
    // Why:
    // Microsoft YaHei UI comes before Microsoft JhengHei UI,
    // and Microsoft YaHei and SimSun are absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(added, ["Microsoft YaHei UI", "Microsoft JhengHei UI"]);
    // ```
    assert_eq!(
        added,
        vec![
            "Microsoft YaHei UI".to_owned(),
            "Microsoft JhengHei UI".to_owned(),
        ]
    );
    // What:
    // `visible_families` reads the Han fallback list from the second clone of the shared collection.
    // Why:
    // Slint draws and measures through its own clone, so this proves the change reached it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const visibleFamilies = [...slintView.fallbackFamilies(key)];
    // ```
    let visible_families: Vec<FamilyId> = slint_view.fallback_families(key).collect();
    // What:
    // `assert_eq!` checks the exact list: the existing family first, then the two added families.
    // Why:
    // the order must keep the current font first and put the Chinese families after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(visibleFamilies, [existingId, yaheiUiId, jhengheiUiId]);
    // ```
    assert_eq!(
        visible_families,
        vec![existing_id, yahei_ui_id, jhenghei_ui_id]
    );
}

/// What:
/// `a_collection_without_any_wanted_family_keeps_an_empty_han_fallback_list`
/// checks that when none of the wanted families is installed nothing is added.
/// Why:
/// a missing font must be left out silently and must not create a fallback entry by itself.
#[test]
fn a_collection_without_any_wanted_family_keeps_an_empty_han_fallback_list() {
    // What:
    // `collection` is an unshared font collection with no system fonts.
    // Why:
    // the test only needs a collection with an unrelated registered family.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collection = Collection.new({ shared: false, systemFonts: false });
    // ```
    let mut collection: Collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    // What:
    // `_unrelated_id` is the identifier returned by registering an unrelated family;
    // the leading underscore keeps the binding quiet while the registration remains needed.
    // Why:
    // the collection has a real family, just none of the wanted Chinese family names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // registerFamily(collection, "Unrelated");
    // ```
    let _unrelated_id: FamilyId = register_family(&mut collection, "Unrelated");
    // What:
    // `added` is the result of the fallback update when no wanted family exists.
    // Why:
    // it must be empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const added = appendInstalledChineseFallbacks(collection, CHINESE_FONT_FAMILIES);
    // ```
    let added: Vec<String> =
        append_installed_chinese_fallbacks(&mut collection, &CHINESE_FONT_FAMILIES);
    assert!(added.is_empty());
    // What:
    // `count` is the number of Han fallback families after the update.
    // Why:
    // the early return must leave the fallback list empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = [...collection.fallbackFamilies(key)].length;
    // ```
    let key: FallbackKey = FallbackKey::new(Script::from_bytes(*b"Hani"), None);
    let count: usize = collection.fallback_families(key).count();
    assert_eq!(count, 0);
}
