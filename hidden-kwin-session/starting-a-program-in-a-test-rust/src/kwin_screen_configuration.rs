//! KWin's output configuration for the session's virtual screen:
//! its physical size and refresh rate,
//! the `kwinoutputconfig.json` written for a chosen scale,
//! and the size and scale arguments KWin is started with.

/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     the sibling of `PathBuf`.
/// Why:
///     The session's settings folder is only named and joined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;

/// The width of the session's virtual screen,
/// in physical pixels.
const SCREEN_WIDTH: u32 = 1280;

/// The height of the session's virtual screen,
/// in physical pixels.
const SCREEN_HEIGHT: u32 = 800;

/// The refresh rate of the session's virtual screen,
/// in millihertz.
const SCREEN_REFRESH_RATE_MILLIHERTZ: u32 = 60_000;

/// What:
///     KWin's output configuration for one virtual screen at a chosen scale,
///     with placeholders for the screen's numbers and scale.
/// Why:
///     KWin 6's virtual backend reads the screen's scale from `kwinoutputconfig.json`;
///     its `--scale` option only multiplies the pixel size and leaves the scale at 1.
///     KWin 5 applies `--scale` directly and ignores this file,
///     so the started compositor gets both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OUTPUT_CONFIGURATION_TEMPLATE = '[{"data":[{"connectorName":"Virtual-0", ... }]}]';
/// ```
const OUTPUT_CONFIGURATION_TEMPLATE: &str = r#"[
  {
    "data": [
      {
        "abmLevel": 0,
        "allowDdcCi": true,
        "allowSdrSoftwareBrightness": true,
        "autoBrightnessCurve": [[0, 1]],
        "autoRotation": "InTabletMode",
        "automaticBrightness": false,
        "brightness": 1,
        "colorPowerTradeoff": "PreferEfficiency",
        "colorProfileSource": "sRGB",
        "connectorName": "Virtual-0",
        "detectedDdcCi": false,
        "edrPolicy": "always",
        "hdrColorProfileSource": "EDID",
        "hdrIccProfilePath": "",
        "highDynamicRange": false,
        "iccProfilePath": "",
        "maxBitsPerColor": 0,
        "mode": {
          "basic": {
            "height": __HEIGHT__,
            "refreshRate": __REFRESH__,
            "width": __WIDTH__
          },
          "flags": 1
        },
        "overscan": 0,
        "rgbRange": "Automatic",
        "scale": __SCALE__,
        "sdrBrightness": 200,
        "sdrGamutWideness": 0,
        "sharpness": 0,
        "transform": "Normal",
        "vrrPolicy": "Automatic",
        "wideColorGamut": false
      }
    ],
    "name": "outputs"
  },
  {
    "data": [
      {
        "lidClosed": false,
        "outputs": [
          {
            "enabled": true,
            "outputIndex": 0,
            "position": {"x": 0, "y": 0},
            "priority": 0,
            "replicationSource": ""
          }
        ]
      }
    ],
    "name": "setups"
  }
]
"#;

/// What:
///     The text with every `placeholder` replaced by `value`.
/// Why:
///     KWin's output configuration is JSON with braces,
///     which a format string would need escaped on every line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fill = (text, placeholder, value) => text.replaceAll(placeholder, value);
/// ```
fn filled(
    text: &str,
    placeholder: &str,
    value: &str,
) -> String {
    return text.replace(placeholder, value);
}

/// What:
///     `write_output_configuration` writes KWin's output configuration for one virtual screen
///     at `output_scale` into `settings`.
/// Why:
///     KWin 6 reads the screen's scale from `kwinoutputconfig.json`;
///     KWin 5 ignores the file and uses its `--scale` option,
///     so the started compositor gets both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeOutputConfiguration(settings: Path, outputScale: number): void;
/// ```
pub(crate) fn write_output_configuration(
    settings: &Path,
    scale: f64,
) {
    assert!(
        scale.is_finite() && scale > 0.0,
        "the output scale must be a positive number, got {scale}"
    );
    let with_width = filled(
        OUTPUT_CONFIGURATION_TEMPLATE,
        "__WIDTH__",
        &SCREEN_WIDTH.to_string(),
    );
    let with_height = filled(&with_width, "__HEIGHT__", &SCREEN_HEIGHT.to_string());
    let with_refresh = filled(
        &with_height,
        "__REFRESH__",
        &SCREEN_REFRESH_RATE_MILLIHERTZ.to_string(),
    );
    let configuration = filled(&with_refresh, "__SCALE__", &scale.to_string());
    std::fs::write(settings.join("kwinoutputconfig.json"), configuration)
        .expect("write KWin's output configuration");
}

/// What:
///     `screen_arguments` returns KWin's `--width`,
///     `--height` and `--scale` values
///     for the virtual screen at `output_scale`,
///     dividing the screen's physical pixels by its scale.
/// Why:
///     KWin 5 applies `--scale` directly and ignores `kwinoutputconfig.json`;
///     KWin 6 multiplies the size but keeps the scale from the configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function screenArguments(outputScale: number | undefined): [string, string, string];
/// ```
pub(crate) fn screen_arguments(output_scale: Option<f64>) -> [String; 3] {
    // What:     KWin's virtual backend treats `--width` and `--height` as logical pixels and multiplies them by
    //           `--scale`; the stored output configuration keeps the requested physical mode and scale.
    // Why:      KWin 5 applies `--scale` directly and ignores `kwinoutputconfig.json`;
    //           KWin 6 multiplies the size but keeps the scale from the configuration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const width = Math.round(SCREEN_WIDTH / outputScale);
    // const height = Math.round(SCREEN_HEIGHT / outputScale);
    // kwin.args(['--width', width, '--height', height, '--scale', outputScale]);
    // ```
    let output_scale_value = output_scale.unwrap_or(1.0);
    let width_pixels = (f64::from(SCREEN_WIDTH) / output_scale_value).round() as u32;
    let height_pixels = (f64::from(SCREEN_HEIGHT) / output_scale_value).round() as u32;
    let width_argument = width_pixels.to_string();
    let height_argument = height_pixels.to_string();
    let scale_argument = output_scale_value.to_string();
    return [width_argument, height_argument, scale_argument];
}
