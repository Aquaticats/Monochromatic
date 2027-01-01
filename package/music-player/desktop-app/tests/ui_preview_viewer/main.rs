//! What:
//!     `main.rs` is the integration test that runs the package's preview viewer as a user does,
//!     draws one picture from `.slint` markup that uses `font-variations`,
//!     and reads the picture's pixels.
//! Why:
//!     The player's markup needs the fork's `font-variations` property (D218),
//!     and the released `slint-viewer` 1.19.1 rejects that property.
//!     Drawing a picture and reading a pixel of it proves the viewer uses the player's own Slint copy
//!     and that the screenshot option really wrote the rendered frame.

/// Import the preview viewer implementation as a child module of this integration test crate.
/// What:
///     `mod viewer;` tells Rust to compile the sibling `viewer.rs` as a module.
/// Why:
///     The integration test calls the same entry function the example's `main` calls,
///     so the command-line path is exercised rather than a private helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as viewer from "./viewer.ts";
/// ```
mod viewer;

/// Import the filesystem operations used to make and clean the disposable fixture.
/// What:
///     `std::fs` is Rust's standard library module for files and folders.
/// Why:
///     The test writes `.slint` input files,
/// removes an old picture,
/// and reads the new picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from "node:fs";
/// ```
use std::fs;

/// Import owned paths.
/// What:
///     `PathBuf` is an owned filesystem path;
/// its siblings are `&Path`,
/// a borrowed path,
/// and `Path`,
/// an unsized path value.
/// Why:
///     The fixture folder and its files outlive the function calls that make them,
///     so the test needs owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// Build the disposable fixture folder under Cargo's test target folder.
/// What:
///     `fixture_directory` returns a fresh path under `CARGO_TARGET_TMPDIR`,
///     makes that folder,
/// and gives it back.
/// Why:
///     The fixture must not touch a real project or home folder,
///     and a fixed path under the build folder keeps it out of the repository tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureDirectory(): string {
///   const directory = join(process.env.CARGO_TARGET_TMPDIR!, "ui_preview_viewer_fixture");
///   fs.mkdirSync(directory, { recursive: true });
///   return directory;
/// }
/// ```
fn fixture_directory() -> PathBuf {
    // What: `PathBuf::from(..).join(..)` builds the folder path from Cargo's test target folder.
    // Why: The integration test may run beside others, so it keeps its files in the target's own temporary area.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = join(process.env.CARGO_TARGET_TMPDIR!, "ui_preview_viewer_fixture");
    // ```
    let directory: PathBuf =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("ui_preview_viewer_fixture");
    // What: `fs::create_dir_all` makes the folder and any missing parents.
    // Why: Cargo does not guarantee the leaf folder exists before the test writes its fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.mkdirSync(directory, { recursive: true });
    // ```
    fs::create_dir_all(&directory).expect("the fixture directory is writable");
    // What: The tail expression returns the owned path.
    // Why: The caller writes the fixture files and names them to the viewer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return directory;
    // ```
    return directory;
}

/// Draw a fixture window and check its PNG dimensions and one solid-colour pixel.
/// What:
///     `the_viewer_draws_markup_with_the_fork_property` writes a small project whose text uses `font-variations`,
///     runs the preview viewer with `--project-root`,
/// `--component`,
/// `--screenshot` and `--size`,
///     and reads the produced picture.
/// Why:
///     A compiled or accepted property alone does not show that a picture came out;
///     reading the PNG proves the viewer drew the markup and wrote the requested frame.
#[test]
fn the_viewer_draws_markup_with_the_fork_property() {
    // What: Hold the fixture folder in an owned path.
    // Why: The test writes files there and passes its path as a string to the command-line parser.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = fixtureDirectory();
    // ```
    let directory: PathBuf = fixture_directory();

    // What: Write `slint-project.json`, the project file naming the edition and entry markup.
    // Why: The preview viewer reads edition 1.20 and project settings from this file through `--project-root`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(join(directory, "slint-project.json"), JSON.stringify({ edition: "1.20", main: "fixture.slint" }));
    // ```
    fs::write(
        directory.join("slint-project.json"),
        "{\n  \"edition\": \"1.20\",\n  \"main\": \"fixture.slint\"\n}\n",
    )
    .expect("the fixture project file is writable");

    // What: Write one exported window with a red square and a Text using `font-variations`.
    // Why: The red square gives a predictable pixel to assert, and the property is the fork-only syntax
    // that the released viewer rejects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(join(directory, "fixture.slint"), "export component PreviewFixture inherits Window { ... }");
    // ```
    fs::write(
        directory.join("fixture.slint"),
        "export component PreviewFixture inherits Window {\n    width: 80px;\n    height: 60px;\n    background: #112233;\n    Rectangle {\n        x: 10px;\n        y: 10px;\n        width: 20px;\n        height: 20px;\n        background: #ff0000;\n    }\n    Text {\n        x: 0px;\n        y: 40px;\n        text: \"Preview\";\n        font-variations: [\"'GRAD' 150\"];\n    }\n}\n",
    )
    .expect("the fixture markup is writable");

    // What: Name the output picture under the fixture folder.
    // Why: The viewer writes a PNG there and the test reads the same path afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = join(directory, "fixture.png");
    // ```
    let output: PathBuf = directory.join("fixture.png");
    // What: Remove a picture a previous test run left, ignoring a missing file.
    // Why: The test must prove this run wrote the file, not an earlier one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.rmSync(output, { force: true });
    // ```
    let _ = fs::remove_file(&output);

    // What: Turn the fixture paths into strings for the command-line argument vector.
    // Why: The viewer's parser receives command-line strings, just as the example binary receives them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directoryText = directory.toString();
    // const outputText = output.toString();
    // const fixtureText = join(directory, "fixture.slint").toString();
    // ```
    let directory_text: String = directory.to_string_lossy().into_owned();
    let output_text: String = output.to_string_lossy().into_owned();
    let fixture_text: String = directory
        .join("fixture.slint")
        .to_string_lossy()
        .into_owned();

    // What: Build the command line the example binary takes, starting with its program name.
    // Why: Calling the same entry function with the same words proves the viewer's public command path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ["ui_preview", "--project-root", directoryText, "--component", "PreviewFixture", "--screenshot", outputText, "--size", "80x60", fixtureText];
    // ```
    let arguments: Vec<String> = vec![
        String::from("ui_preview"),
        String::from("--project-root"),
        directory_text,
        String::from("--component"),
        String::from("PreviewFixture"),
        String::from("--screenshot"),
        output_text,
        String::from("--size"),
        String::from("80x60"),
        fixture_text,
    ];

    // What: Run the viewer and fail the test with its error when it cannot draw.
    // Why: The user running the screenshot command expects the picture, not an error text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await viewer.runFromArguments(arguments);
    // ```
    viewer::run_from_arguments(arguments).expect("the viewer draws the fixture");

    // What: Open the written PNG and decode it to RGBA pixels.
    // Why: The assertion reads the picture a person sees, including its size and drawn square.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const picture = image.open(output).toRgba8();
    // ```
    let picture = image::open(&output)
        .expect("the viewer wrote a readable PNG")
        .to_rgba8();

    // What: Check the picture is the requested 80 by 60 pixels.
    // Why: A screenshot command that ignores `--size` draws the wrong window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect([picture.width(), picture.height()]).toEqual([80, 60]);
    // ```
    assert_eq!(
        (picture.width(), picture.height()),
        (80, 60),
        "the picture takes the requested size"
    );

    // What: Read the centre pixel of the red square at (15, 15).
    // Why: The red square proves the markup actually drew into the PNG rather than an empty background.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pixel = picture.getPixel(15, 15);
    // ```
    let pixel = picture.get_pixel(15, 15);
    // What: Check the pixel is opaque red, the square's declared colour.
    // Why: The fixture's square has `background: #ff0000`, so a different value means the frame did not draw it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(pixel).toEqual([255, 0, 0, 255]);
    // ```
    assert_eq!(
        pixel.0,
        [255, 0, 0, 255],
        "the drawn red square has its declared colour"
    );
}
