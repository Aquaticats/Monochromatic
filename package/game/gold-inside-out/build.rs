//! Says how to draw the art when it is missing.
//! Git holds none of it,
//! and without this the compiler names one missing file after another.

fn main() {
    // `generate.art` writes this record last, so it stands for all the art.
    let record: &str = "assets/drawn-from.json";
    println!("cargo::rerun-if-changed={record}");
    if !std::path::Path::new(record).exists() {
        println!(
            "cargo::error=The pictures and letters of the game are not drawn yet. Run `pants --no-pantsd export-codegen //package/game/gold-inside-out:generate.art` from the repository root, then build again."
        );
    }
}
