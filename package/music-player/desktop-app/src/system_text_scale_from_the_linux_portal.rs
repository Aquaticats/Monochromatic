//! What Linux asks for as the system's text size factor,
//! through the desktop's settings portal
//! (`org.freedesktop.portal.Settings`,
//! <https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html>):
//! GNOME's `text-scaling-factor` and KDE's General `font` size,
//! multiplied,
//! because KDE's portal answers both and GNOME's reads 1 there.
//!
//! The portal is asked once and then listened to on a thread of its own,
//! which sleeps until either setting changes.
//! A missing setting,
//! a setting the portal does not answer,
//! or a KDE font size that is missing,
//! zero or nonsense counts as 100%.
//! Every factor handed on stays inside the font scale range Android's SettingsProvider accepts
//! (0.25 to 5),
//! so the `Sp` table never receives a value outside Google's conversion.

/// The next message of a D-Bus signal stream.
use futures_util::StreamExt;
/// A D-Bus value of any type.
use zbus::OwnedVariant;
/// The bus connection,
/// its match rules and its messages.
use zbus::{
    Connection,
    MatchRule,
    MessageStream,
};

/// What:
///     The portal's bus name.
/// Why:
///     All settings of the desktop portal live under this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PORTAL = "org.freedesktop.portal.Desktop";
/// ```
const PORTAL: &str = "org.freedesktop.portal.Desktop";

/// What:
///     The portal's object path.
/// Why:
///     The Settings interface is served at this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH = "/org/freedesktop/portal/desktop";
/// ```
const PATH: &str = "/org/freedesktop/portal/desktop";

/// What:
///     The settings interface of the portal.
/// Why:
///     `ReadOne` and `SettingChanged` both live on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTINGS = "org.freedesktop.portal.Settings";
/// ```
const SETTINGS: &str = "org.freedesktop.portal.Settings";

/// What:
///     GNOME's text scale namespace.
/// Why:
///     GNOME and other desktops answer the text scale under this namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GNOME_NAMESPACE = "org.gnome.desktop.interface";
/// ```
const GNOME_NAMESPACE: &str = "org.gnome.desktop.interface";

/// What:
///     GNOME's text scale key.
/// Why:
///     It holds the system's text scaling factor as a double.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GNOME_KEY = "text-scaling-factor";
/// ```
const GNOME_KEY: &str = "text-scaling-factor";

/// What:
///     KDE's General font namespace.
/// Why:
///     On KDE the portal answers the General font string under this namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KDE_NAMESPACE = "org.kde.kdeglobals.General";
/// ```
const KDE_NAMESPACE: &str = "org.kde.kdeglobals.General";

/// What:
///     KDE's General font key.
/// Why:
///     Its second field is the General font size in points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KDE_KEY = "font";
/// ```
const KDE_KEY: &str = "font";

/// What:
///     The KDE General font size in points that counts as 100%.
/// Why:
///     The owner chose "Font 10 = 100%,
///     12 = 120%,
///     15 = 150%".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KDE_DEFAULT_FONT_POINT_SIZE = 10.0;
/// ```
const KDE_DEFAULT_FONT_POINT_SIZE: f64 = 10.0;

/// What:
///     The factor that changes nothing.
/// Why:
///     A setting with no answer counts as 100%,
///     and a zero or nonsense KDE font size falls back to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_SCALE = 1.0;
/// ```
const NO_SCALE: f64 = 1.0;

/// What:
///     The smallest factor the table accepts.
/// Why:
///     Android's SettingsProvider accepts font scales from 0.25 to 5
///     (AOSP commit 459f6cbe7537,
///     "extend font size scale range").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SMALLEST_FONT_SCALE = 0.25;
/// ```
const SMALLEST_FONT_SCALE: f64 = 0.25;

/// What:
///     The largest factor the table accepts.
/// Why:
///     Android's SettingsProvider accepts font scales from 0.25 to 5
///     (AOSP commit 459f6cbe7537,
///     "extend font size scale range").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGEST_FONT_SCALE = 5.0;
/// ```
const LARGEST_FONT_SCALE: f64 = 5.0;

/// What:
///     The factor GNOME's `text-scaling-factor` asks for.
/// Why:
///     GNOME's setting is the desktop's text scale directly;
///     a missing,
///     wrong-typed,
///     zero or negative answer counts as no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function factorFromGnome(value: OwnedVariant): number | undefined {
///   const scale = value as number;
///   if (typeof scale !== "number" || !Number.isFinite(scale) || scale <= 0) return undefined;
///   return Math.min(Math.max(scale, SMALLEST_FONT_SCALE), LARGEST_FONT_SCALE);
/// }
/// ```
fn factor_from_gnome(value: &OwnedVariant) -> Option<f64> {
    // What:     `f64::try_from(value)` extracts a double from the D-Bus variant,
    //           or returns an error when the value is another type.
    // Why:      GNOME's schema declares text-scaling-factor as a double.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scale: number | undefined = typeof value === "number" ? value : undefined;
    // ```
    let Ok(scale) = f64::try_from(value) else {
        return None;
    };
    if !scale.is_finite() || scale <= 0.0 {
        // What:     `return None` yields the absent variant of Option<f64>.
        // Why:      The caller treats it as no answer, which is 100%.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     `Some(...)` wraps the clamped factor in the present variant of Option<f64>.
    // Why:      The caller distinguishes an answer from a missing one for the log line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(Math.max(scale, SMALLEST_FONT_SCALE), LARGEST_FONT_SCALE);
    // ```
    return Some(scale.clamp(SMALLEST_FONT_SCALE, LARGEST_FONT_SCALE));
}

/// What:
///     The factor KDE's General font asks for.
/// Why:
///     This half is kept in a function of its own so KDE's font can be dropped in one step
///     if the player should ever count GNOME's setting alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function factorFromKdeGeneralFont(value: OwnedVariant): number {
///   if (typeof value !== "string") return NO_SCALE;
///   const sizeText = value.split(",")[1]?.trim();
///   if (sizeText === undefined) return NO_SCALE;
///   const points = Number(sizeText);
///   if (!Number.isFinite(points) || points <= 0) return NO_SCALE;
///   return clamp(points / KDE_DEFAULT_FONT_POINT_SIZE, SMALLEST_FONT_SCALE, LARGEST_FONT_SCALE);
/// }
/// ```
fn factor_from_kde_general_font(value: &OwnedVariant) -> f64 {
    // What:     `&str::try_from(value)` borrows the font string out of the D-Bus variant,
    //           or returns an error when the value is another type.
    // Why:      The portal answers the font as a string like
    //           `Inter Variable,10,-1,5,400,0,0,0,0,0,0,0,0,0,0,1,,0,0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof value !== "string") return NO_SCALE;
    // ```
    let Ok(font) = <&str>::try_from(value) else {
        // What:     `return NO_SCALE` hands back 100% as a plain number.
        // Why:      A wrongly typed setting means KDE asks for no scaling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NO_SCALE;
        // ```
        return NO_SCALE;
    };
    // What:     `font.split(',').nth(1)` reads the second comma-separated field,
    //           the font size in points, or None when the string has only one field.
    // Why:      The KDE General font value is the font's full description,
    //           with its point size second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sizeField = font.split(",")[1];
    // ```
    let Some(size_field) = font.split(',').nth(1) else {
        // What:     `return NO_SCALE` hands back 100% when the size field is missing.
        // Why:      A font description without a point size asks for no scaling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NO_SCALE;
        // ```
        return NO_SCALE;
    };
    // What:     `size_field.trim().parse::<f64>()` reads the size as a decimal number,
    //           or returns an error for nonsense text.
    // Why:      KDE may write a whole or decimal point size, and none of it may become a bad factor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const points = Number(sizeField.trim());
    // if (!Number.isFinite(points)) return NO_SCALE;
    // ```
    let Ok(points) = size_field.trim().parse::<f64>() else {
        // What:     `return NO_SCALE` hands back 100% for a nonsense size field.
        // Why:      A malformed font size must not reach the `Sp` table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NO_SCALE;
        // ```
        return NO_SCALE;
    };
    if !points.is_finite() || points <= 0.0 {
        // What:     `return NO_SCALE` hands back 100% for a zero or negative size.
        // Why:      A zero or negative font size is nonsense and must not scale text to nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NO_SCALE;
        // ```
        return NO_SCALE;
    }
    // What:     `(points / KDE_DEFAULT_FONT_POINT_SIZE).clamp(...)` turns points into a factor
    //           and keeps it inside Google's table bounds.
    // Why:      Font 10 pt is 100%, 12 pt is 120%, 15 pt is 150%,
    //           and an extreme size still lands on a usable factor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return clamp(points / KDE_DEFAULT_FONT_POINT_SIZE, SMALLEST_FONT_SCALE, LARGEST_FONT_SCALE);
    // ```
    return (points / KDE_DEFAULT_FONT_POINT_SIZE).clamp(SMALLEST_FONT_SCALE, LARGEST_FONT_SCALE);
}

/// What:
///     The latest answer from each setting,
///     absent where the portal gave none.
/// Why:
///     A change tells only the changed setting's value,
///     so the listener keeps the other setting's last answer to multiply with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answers = { gnome?: number; kde?: number };
/// ```
#[derive(Default)]
struct Answers {
    /// What:
    ///     GNOME's clamped factor,
    ///     or `None` when GNOME gave no answer.
    /// Why:
    ///     It multiplies with KDE's factor and names the log's source.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gnome?: number;
    /// ```
    gnome: Option<f64>,
    /// What:
    ///     KDE's clamped factor,
    ///     or `None` when KDE gave no answer.
    /// Why:
    ///     It multiplies with GNOME's factor and names the log's source.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kde?: number;
    /// ```
    kde: Option<f64>,
}

/// Methods of both answers together.
impl Answers {
    /// What:
    ///     The one factor both settings ask for,
    ///     with each missing answer counted as 100%.
    /// Why:
    ///     KDE's portal answers GNOME's setting with 1 too,
    ///     so the player multiplies both instead of stopping at the first answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function factor(answers: Answers): number {
    ///   const gnome = answers.gnome ?? NO_SCALE;
    ///   const kde = answers.kde ?? NO_SCALE;
    ///   return clamp(gnome * kde, SMALLEST_FONT_SCALE, LARGEST_FONT_SCALE);
    /// }
    /// ```
    fn factor(&self) -> f64 {
        // What:     `unwrap_or(NO_SCALE)` reads the answer or substitutes 100%.
        // Why:      A setting with no answer changes nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gnome = this.gnome ?? NO_SCALE;
        // const kde = this.kde ?? NO_SCALE;
        // ```
        let gnome: f64 = self.gnome.unwrap_or(NO_SCALE);
        let kde: f64 = self.kde.unwrap_or(NO_SCALE);
        return (gnome * kde).clamp(SMALLEST_FONT_SCALE, LARGEST_FONT_SCALE);
    }

    /// What:
    ///     Where the factor came from,
    ///     naming the portal settings that answered.
    /// Why:
    ///     The log line must say both the factor and which setting gave it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function source(answers: Answers): string { ... }
    /// ```
    fn source(&self) -> String {
        if self.gnome.is_some() && self.kde.is_some() {
            return format!("{GNOME_NAMESPACE} {GNOME_KEY} and {KDE_NAMESPACE} {KDE_KEY}");
        }
        if self.gnome.is_some() {
            return format!("{GNOME_NAMESPACE} {GNOME_KEY}");
        }
        if self.kde.is_some() {
            return format!("{KDE_NAMESPACE} {KDE_KEY}");
        }
        return "no answer from the settings portal".to_owned();
    }
}

/// What:
///     Asks the portal for one setting's value.
/// Why:
///     Either setting may be absent on a desktop,
///     and a refusal must leave that half at 100% rather than stop the other half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readOne(connection: Connection, namespace: string, key: string): Promise<OwnedVariant | undefined> {
///   try { return await connection.callMethod(PORTAL, PATH, SETTINGS, "ReadOne", [namespace, key]); }
///   catch { return undefined; }
/// }
/// ```
async fn read_one(
    connection: &Connection,
    namespace: &str,
    key: &str,
) -> Option<OwnedVariant> {
    // What:     `call_method(...).await` sends the D-Bus `ReadOne` call and awaits its reply.
    // Why:      It is how the portal answers one setting's value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reply = await connection.callMethod(PORTAL, PATH, SETTINGS, "ReadOne", [namespace, key]);
    // ```
    let reply = match connection
        .call_method(
            Some(PORTAL),
            PATH,
            Some(SETTINGS),
            "ReadOne",
            &(namespace, key),
        )
        .await
    {
        Ok(reply) => reply,
        Err(error) => {
            // What:     `tracing::debug!(%error, ...)` logs the caught error value,
            //           naming the setting the portal refused.
            // Why:      A missing setting is normal on another desktop,
            //           and the main status line names the resulting source.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // log.debug({ error, namespace, key }, "the settings portal did not answer");
            // return undefined;
            // ```
            tracing::debug!(%error, namespace, key, "the settings portal did not answer");
            return None;
        }
    };
    // What:     `reply.body().deserialize::<OwnedVariant>()` reads the D-Bus variant out of the reply body.
    // Why:      The value's type depends on the setting, so it is kept as one owned variant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value: OwnedVariant = reply.body.deserialize();
    // ```
    let read: zbus::Result<OwnedVariant> = reply.body().deserialize();
    match read {
        Ok(value) => {
            // What:     `Some(value)` wraps the present variant of Option<OwnedVariant>.
            // Why:      The caller knows the portal answered this setting.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return value;
            // ```
            return Some(value);
        }
        Err(error) => {
            // What:     `%error` logs the deserialization error by its Display text.
            // Why:      A reply the listener cannot read counts as no answer without stopping the other setting.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // log.debug({ error, namespace, key }, "the settings portal's answer did not read");
            // return undefined;
            // ```
            tracing::debug!(%error, namespace, key, "the settings portal's answer did not read");
            return None;
        }
    }
}

/// What:
///     Tells the listener the current factor and logs it,
///     but only when it differs from the factor told last.
/// Why:
///     A signal about a font family change or an unchanged value must not rebuild the `Sp` table,
///     and every factor the listener meets appears in the log with its source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellIfChanged(tell: (factor: number) => void, told?: number, answers: Answers): number | undefined {
///   const factor = answers.factor();
///   if (told === factor) return told;
///   log.info({ factor, source: answers.source() }, "the system's text scale");
///   tell(factor);
///   return factor;
/// }
/// ```
fn tell_if_changed(
    tell: &impl Fn(f32),
    told: &mut Option<f32>,
    answers: &Answers,
) {
    let factor: f32 = answers.factor() as f32;
    // What:     `==` compares the two Option<f32> values, including their presence.
    // Why:      Only a changed factor is handed on and logged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (told === factor) return;
    // ```
    if *told == Some(factor) {
        return;
    }
    *told = Some(factor);
    // What:     `tracing::info!(factor, source = %..., ...)` logs the factor and where it came from.
    // Why:      A reader of the log can reconstruct which setting set the text size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // log.info({ factor, source: answers.source() }, "the system's text scale");
    // ```
    let source: String = answers.source();
    tracing::info!(factor, source = %source, "the system's text scale");
    tell(factor);
}

/// What:
///     Tells 100% when there is no portal connection at all.
/// Why:
///     No answer means 100%,
///     and the listener still needs one factor and a status line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellNoAnswer(tell: (factor: number) => void): void {
///   const factor = 1.0;
///   log.info({ factor, source: "no answer from the settings portal" }, "the system's text scale");
///   tell(factor);
/// }
/// ```
fn tell_no_answer(tell: &impl Fn(f32)) {
    let factor: f32 = NO_SCALE as f32;
    tracing::info!(
        factor,
        source = "no answer from the settings portal",
        "the system's text scale"
    );
    tell(factor);
}

/// What:
///     Tells `tell` what the portal behind `connection` asks for,
///     now and at every change,
///     until the connection ends.
/// Why:
///     Both settings are read once and then followed through the portal's `SettingChanged` signals,
///     with the two answers multiplied.
///
/// # Errors
///
/// The bus refuses to be listened to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listen(connection: Connection, tell: (factor: number) => void): Promise<void> { ... }
/// ```
pub(crate) async fn listen(
    connection: &Connection,
    tell: impl Fn(f32) + 'static,
) -> zbus::Result<()> {
    // What:     `MatchRule::builder().msg_type(Signal)...build()?` builds the rule for the portal's signals.
    //           The `?` operator returns the error if the rule cannot be built.
    // Why:      Listening begins before the first question, so a change in between is not lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = matchRule({ msgType: "signal", interface: SETTINGS, member: "SettingChanged", path: PATH });
    // ```
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(SETTINGS)
        .member("SettingChanged")
        .path(PATH)
        .build()?;
    // What:     `MessageStream::for_match_rule(...).await?` starts a stream of signals that match the rule.
    // Why:      Every setting change arrives through it while `listen` runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changes = await messageStreamForMatchRule(rule, connection);
    // ```
    let mut changes = MessageStream::for_match_rule(rule, connection, None).await?;
    let mut answers = Answers::default();
    let gnome_value: Option<OwnedVariant> = read_one(connection, GNOME_NAMESPACE, GNOME_KEY).await;
    // What:     `Option::as_ref` lends the variant without taking it,
    //           and `and_then` runs the GNOME parser only when present.
    // Why:      A missing GNOME answer stays None for the source line and counts as 100% in the product.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answers.gnome = gnomeValue === undefined ? undefined : factorFromGnome(gnomeValue);
    // ```
    answers.gnome = gnome_value.as_ref().and_then(factor_from_gnome);
    let kde_value: Option<OwnedVariant> = read_one(connection, KDE_NAMESPACE, KDE_KEY).await;
    // What:     `Option::as_ref` lends the variant,
    //           and `map` runs the KDE font parser only when present.
    // Why:      A missing KDE setting stays None for the source line and counts as 100% in the product.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answers.kde = kdeValue === undefined ? undefined : factorFromKdeGeneralFont(kdeValue);
    // ```
    answers.kde = kde_value.as_ref().map(factor_from_kde_general_font);
    let mut told: Option<f32> = None;
    tell_if_changed(&tell, &mut told, &answers);
    // What:     `while let Some(change) = changes.next().await` loops over each message until the stream ends.
    //           The `?` operator returns an error if the connection fails mid-stream.
    // Why:      The thread sleeps until a setting changes and then updates the factor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for await (const change of changes) { ... }
    // ```
    while let Some(change) = changes.next().await {
        let message = change?;
        let body = message.body();
        // What:     `(String, String, OwnedVariant)` is the signal's tuple of namespace, key and new value.
        // Why:      `SettingChanged` carries all three, and only the two settings we watch matter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [namespace, key, value]: [string, string, OwnedVariant] = message.body.deserialize();
        // ```
        let (namespace, key, value): (String, String, OwnedVariant) = body.deserialize()?;
        if namespace == GNOME_NAMESPACE && key == GNOME_KEY {
            answers.gnome = factor_from_gnome(&value);
        } else if namespace == KDE_NAMESPACE && key == KDE_KEY {
            answers.kde = Some(factor_from_kde_general_font(&value));
        } else {
            continue;
        }
        tell_if_changed(&tell, &mut told, &answers);
    }
    return Ok(());
}

/// What:
///     Nothing is kept:
///     the listening thread holds all it needs.
/// Why:
///     The setting stays followed until the program ends,
///     as `system_motion` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Followed = {};
/// ```
pub(super) struct Followed;

/// What:
///     Follows the portal's settings on a thread of its own and calls `tell` with each factor.
/// Why:
///     The window starts without waiting for the bus,
///     and hears each change on any thread through `tell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function follow(tell: (factor: number) => void): Followed {
///   thread.spawn(() => { const connection = await session(); listen(connection, tell); });
///   return {};
/// }
/// ```
pub(super) fn follow(tell: impl Fn(f32) + Send + 'static) -> Followed {
    // What:     `std::thread::Builder::new().name(...).spawn(...)` starts a named thread,
    //           returning a Result the code checks.
    // Why:      zbus's blocking driver runs on that thread so the window thread never waits for the portal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = threadBuilder().name("system-text-scale").spawn(() => { ... });
    // ```
    let started = std::thread::Builder::new()
        .name("system-text-scale".to_owned())
        .spawn(move || {
            // What:     `zbus::block_on(Connection::session())` opens the session bus on this thread.
            // Why:      The portal is asked over the desktop's session bus.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let connection;
            // try { connection = await Connection.session(); }
            // catch (error) { log...; tellNoAnswer(tell); return; }
            // ```
            let connection = match zbus::block_on(Connection::session()) {
                Ok(connection) => connection,
                Err(error) => {
                    tracing::info!(%error, "the settings portal does not answer the system's text scale");
                    tell_no_answer(&tell);
                    return;
                }
            };
            let outcome = zbus::block_on(listen(&connection, tell));
            if let Err(error) = outcome {
                tracing::info!(%error, "the settings portal stopped saying the system's text scale");
            }
        });
    if let Err(error) = started {
        tracing::warn!(%error, "the thread that follows the text scale did not start");
    }
    return Followed;
}

/// Tests against a portal on a connection of their own.
#[cfg(test)]
#[path = "system_text_scale_from_the_linux_portal_tests.rs"]
mod tests;
