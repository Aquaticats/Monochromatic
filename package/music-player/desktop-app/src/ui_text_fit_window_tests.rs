//! Window tests that no text of the Settings pages,
//! the template editor,
//! File details,
//! the licenses and the permissions is cut or overlaps another at 100,
//! 130 and 200 percent text
//! scale,
//! in a wide and in a narrow window.
//!
//! What:
//! each case builds the real window on the software renderer,
//! sets the system text scale through the `Sp` table,
//! opens one page,
//! and walks every visible text with `assert_texts_fit`.
//! Why:
//! the system scale grows the fonts while the layout must grow its boxes with them;
//! a fixed-height box cuts its line without moving any element,
//! so the drawn picture and the boxes are checked together,
//! and every page is looked at in both window forms and with Japanese names.

/// Imports the element handle that reads a page's elements and invokes their actions.
use i_slint_backend_testing::ElementHandle;
/// Imports the text scale table setter that makes every text as large as the system asks.
use crate::ui_text_scale::set_text_scale;
/// Imports the window builder,
/// the library loader and the key helper.
use crate::ui_test_support::{
    RecordingHost,
    load_library,
    tap,
};
/// Imports the software-rendered window and its picture helper.
use crate::ui_render_support::Rendered;
/// Imports the text walker that refuses a cut or overlapping text.
use crate::ui_text_fit::{
    assert_texts_fit,
    save_picture,
};

/// The narrow window width,
/// below the two-pane breakpoint.
const NARROW_WIDTH: usize = 443;
/// The wide window width,
/// showing the Settings list beside its page.
const WIDE_WIDTH: usize = 1200;
/// A tall window so a page that grows at 200 percent still shows its whole list.
const WINDOW_HEIGHT: usize = 1800;
/// The scale factors the brief asks to check:
/// 100,
/// 130 and 200 percent.
const SCALES: [f32; 3] = [1.0, 1.3, 2.0];
/// The widths the brief asks to check:
/// a narrow and a wide window.
const WIDTHS: [usize; 2] = [NARROW_WIDTH, WIDE_WIDTH];

/// What:
/// `japanese_library` loads the window with invented Japanese folder and track names.
/// Why:
/// the Japanese fallback font has a taller line than Inter,
/// and a box sized only for Inter cuts it.
fn japanese_library(app: &crate::AppWindow) {
    use music_player::command::Update;
    let names: Vec<String> = vec![
        "ひかりの庭/01 さくらの歌.mp3".to_owned(),
        "ひかりの庭/02 かぜの道.mp3".to_owned(),
        "つきの音/01 よるのしずく.mp3".to_owned(),
    ];
    let paths: Vec<std::path::PathBuf> = names
        .iter()
        .map(|name| return std::path::PathBuf::from("/nonexistent-library").join(name))
        .collect();
    crate::ui_screen::apply_update(app, &Update::Library(paths.into()));
    crate::ui_screen::apply_update(app, &Update::Queue(names.into()));
}

/// What:
/// `open_file_details` opens the File details dialog on the shipped example file and waits until
/// its facts show.
/// Why:
/// the dialog's rows are only drawn once the background read answers.
fn open_file_details(
    rendered: &Rendered,
    host: &dyn crate::ui_host::Host,
) {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixture")
        .join("invented-matroska.mka");
    crate::ui_file_details::show_details(&rendered.app, host, "ひかりの庭.mka", &path);
    let end = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !rendered.app.get_details_open() || rendered.app.get_file_details().reading {
        assert!(
            std::time::Instant::now() < end,
            "File details never opened"
        );
        crate::ui_file_details::deliver(&rendered.app);
        std::thread::yield_now();
    }
    rendered.wait(50);
}

/// What:
/// `check_page` refuses a cut or overlapping text on the page now shown and saves its 200 percent
/// picture.
/// Why:
/// each page is checked under its own name so a failure names the page,
/// the width and the scale.
fn check_page(
    rendered: &Rendered,
    width: usize,
    scale: f32,
    page: &str,
) {
    let context = format!("{page} in {width} px at {scale} scale");
    let within = if page == "file-details" { Some("FileDetailsDialog") } else { None };
    assert_texts_fit(
        rendered,
        width as f32,
        WINDOW_HEIGHT as f32,
        &context,
        within,
    );
    if (scale - 2.0).abs() < 0.01 {
        save_picture(&rendered.frame(), &format!("{width}-{page}-200"));
    }
}

/// What:
/// `sweep_one_window` checks every requested page in one window at one width and one scale.
/// Why:
/// it runs on its own thread because a thread takes one software platform,
/// and each page is reopened from Settings so the previous page does not hold the route.
fn sweep_one_window(
    width: usize,
    scale: f32,
) {
    let rendered = Rendered::new(width, WINDOW_HEIGHT);
    set_text_scale(&rendered.app, scale);
    rendered.wait(50);
    load_library(&rendered.app);
    rendered.wait(64);
    let host = RecordingHost::default();
    open_file_details(&rendered, &host);
    check_page(&rendered, width, scale, "file-details");
    rendered.app.set_details_open(false);
    rendered.wait(50);
    japanese_library(&rendered.app);
    rendered.wait(64);

    crate::ui_settings::open_settings(&rendered.app);
    rendered.app.set_folder_write_notice_settings_line(
        "This folder cannot be written. Track levels and your place stay in this app, on this computer."
            .into(),
    );
    rendered.app.set_folder_write_notice_help_url("https://example.invalid/help".into());
    rendered.app.set_keystore_notice(
        "The system keystore is unavailable, so the session cannot be saved yet.".into(),
    );
    rendered.wait(300);
    check_page(&rendered, width, scale, "settings");
    rendered.app.set_folder_write_notice_settings_line("".into());
    rendered.app.set_keystore_notice("".into());

    crate::ui_settings::open_settings(&rendered.app);
    rendered.wait(50);
    rendered.app.invoke_settings_open_text_size();
    rendered.wait(250);
    check_page(&rendered, width, scale, "text-size");

    crate::ui_settings::open_settings(&rendered.app);
    rendered.wait(50);
    rendered.app.invoke_settings_open_memory();
    rendered.wait(250);
    check_page(&rendered, width, scale, "memory");

    crate::ui_settings::open_settings(&rendered.app);
    rendered.wait(50);
    rendered.app.invoke_settings_open_permissions();
    rendered.wait(250);
    rendered.app.set_notifications_row(true);
    rendered.app.set_notifications_status("Allowed".into());
    rendered.wait(100);
    check_page(&rendered, width, scale, "permissions");

    crate::ui_settings::open_settings(&rendered.app);
    rendered.wait(50);
    rendered.app.invoke_settings_open_licenses();
    rendered.wait(250);
    check_page(&rendered, width, scale, "licenses");

    crate::ui_settings::open_settings(&rendered.app);
    rendered.wait(50);
    rendered.app.invoke_settings_open_template(0);
    rendered.wait(250);
    check_page(&rendered, width, scale, "template-editor");

    // An edit offers Reset and grows the header's action beside the title.
    crate::ui_settings::open_settings(&rendered.app);
    rendered.wait(50);
    rendered.app.invoke_settings_open_template(0);
    rendered.wait(200);
    rendered.app.set_editor_can_reset(true);
    rendered.wait(100);
    check_page(&rendered, width, scale, "template-editor-reset");
}

/// What:
/// `the_pages_keep_every_text_whole_at_every_scale_and_width` runs every width and scale pair.
/// Why:
/// the same check must pass in a narrow window where rows stack and a wide window where they sit
/// side by side,
/// at 100,
/// 130 and 200 percent.
#[test]
fn the_pages_keep_every_text_whole_at_every_scale_and_width() {
    for width in WIDTHS {
        for scale in SCALES {
            std::thread::spawn(move || return sweep_one_window(width, scale))
                .join()
                .unwrap_or_else(|_| return panic!("the sweep at {width} px and {scale} scale failed"));
        }
    }
}
