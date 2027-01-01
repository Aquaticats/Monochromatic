//! Window tests of the shared text scale table:
//! the table the Rust side writes into the `Sp` global,
//! a theme text that grows with it,
//! and folder names measured at the same scaled size.

/// Imports the element handle used to read drawn elements and geometry.
use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
/// Imports the engine update that tells the window no folder is open.
use music_player::command::Update;
/// Imports the component handle that reaches globals of the window.
use slint::ComponentHandle;
/// Imports the model trait that reads the table properties of the global.
use slint::Model;

/// Imports the window under test.
use crate::AppWindow;
/// Imports the generated text scale global.
use crate::Sp;
/// Imports the window builders and key helpers shared by window tests.
use crate::ui_test_support::{
    fresh_window_at,
    load_library,
    settle,
};
/// Imports the function that writes a factor into the table.
use crate::ui_text_scale::set_text_scale;

/// What:
/// `table_of` reads the `to` side of the `Sp` global as a list of numbers.
/// Why:
/// the Rust side fills this table from one factor,
/// so a test of the table checks what the window actually received.
fn table_of(app: &AppWindow) -> Vec<f32> {
    return app.global::<Sp>().get_to().iter().collect();
}

/// What:
/// `headline_height` gives the tallest drawn first-run headline of the window.
/// Why:
/// the headline has no fixed height,
/// so its height follows the font size a listener sees.
fn headline_height(app: &AppWindow) -> f32 {
    return ElementHandle::find_by_element_type_name(app, "EvenHeadline")
        .map(|headline| return headline.size().height)
        .fold(0.0_f32, f32::max);
}

/// What:
/// `folder_name_box` gives the clickable box of the folder with `name`.
/// Why:
/// the picker's row width is the text width the Rust side measured,
/// so a wider box at a larger scale shows the measurement followed the table.
fn folder_name_box(
    app: &AppWindow,
    name: &str,
) -> (f32, f32, f32, f32) {
    let found = ElementHandle::find_by_accessible_label(app, name)
        .find(|element| return element.accessible_role() == Some(AccessibleRole::ListItem))
        .expect("the folder name has a list item");
    let position = found.absolute_position();
    let size = found.size();
    return (position.x, position.y, size.width, size.height);
}

/// The Rust side writes Android's table into the `Sp` global,
/// and a theme text drawn by the window grows with it,
/// then returns to its old height at 100 percent.
#[test]
fn the_sp_table_follows_the_system_scale_and_grows_a_theme_text() {
    let (app, _host) = fresh_window_at(900.0, 600.0);
    crate::ui_screen::apply_update(&app, &Update::SourceRoot(None));
    app.set_first_run_state(1);
    app.set_first_run_title("Choose your music".into());
    app.set_first_run_body("Pick the folder that holds it.".into());
    settle();
    assert_eq!(
        table_of(&app),
        [8.0, 10.0, 12.0, 14.0, 18.0, 20.0, 24.0, 30.0, 100.0],
        "at 100 percent the table is the identity"
    );
    let before = headline_height(&app);
    assert!(before > 0.0, "the headline is laid out");
    set_text_scale(&app, 2.0);
    settle();
    assert_eq!(
        table_of(&app),
        [16.0, 20.0, 24.0, 26.0, 30.0, 34.0, 36.0, 38.0, 100.0],
        "at 200 percent the table is Android's 2.0 row"
    );
    let after = headline_height(&app);
    assert!(
        after > before * 1.4,
        "the 22 px headline grew from {before} to {after} at 200 percent"
    );
    set_text_scale(&app, 1.0);
    settle();
    assert_eq!(
        headline_height(&app),
        before,
        "100 percent restores the old headline height"
    );
}

/// At 200 percent the picker measures folder names at the scaled size,
/// so the clickable target of a name grows with its drawn text.
#[test]
fn folder_names_are_measured_with_the_same_scaled_size() {
    let (app, _host) = fresh_window_at(1200.0, 900.0);
    load_library(&app);
    let names = vec!["Invention/01 Song.mp3".to_owned()];
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(&app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(&app, &Update::Queue(names.into()));
    settle();
    let wide_at_100 = folder_name_box(&app, "Invention").2;
    set_text_scale(&app, 2.0);
    crate::ui_screen::project(&app);
    settle();
    let wide_at_200 = folder_name_box(&app, "Invention").2;
    assert!(
        wide_at_200 > wide_at_100 * 1.4,
        "the name target grew from {wide_at_100} to {wide_at_200} at 200 percent"
    );
}
