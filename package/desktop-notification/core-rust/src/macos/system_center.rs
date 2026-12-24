//! The real `UNUserNotificationCenter`,
//! and the delegate object through which macOS reports what the person did.
//! Nothing here is reached outside an app bundle.

/// Imports the channel a completion handler answers through,
/// and a press is sent through.
use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
};
/// Imports the bound on a wait.
use std::time::Duration;
/// Imports the pointer that is never null,
/// which the settings arrive as.
use std::ptr::NonNull;

/// Imports Objective-C blocks:
/// `RcBlock` makes one of a Rust closure,
/// `DynBlock` is one handed to us.
use block2::{
    DynBlock,
    RcBlock,
};
/// Imports what declaring and calling an Objective-C class takes.
use objc2::{
    AnyThread,
    DefinedClass,
    define_class,
    msg_send,
    sel,
};
/// Imports the owned reference to an Objective-C object and the view of one as a protocol.
use objc2::rc::Retained;
/// Imports the view of an object as a protocol (an interface).
use objc2::runtime::{
    Bool,
    ProtocolObject,
};
/// Imports the Foundation types the calls take.
use objc2_foundation::{
    NSArray,
    NSBundle,
    NSError,
    NSObject,
    NSObjectProtocol,
    NSSet,
    NSString,
};
/// Imports the classes of the notification framework.
use objc2_user_notifications::{
    UNAuthorizationOptions,
    UNAuthorizationStatus,
    UNErrorCode,
    UNErrorDomain,
    UNMutableNotificationContent,
    UNNotification,
    UNNotificationAction,
    UNNotificationActionOptions,
    UNNotificationCategory,
    UNNotificationCategoryOptions,
    UNNotificationDefaultActionIdentifier,
    UNNotificationDismissActionIdentifier,
    UNNotificationInterruptionLevel,
    UNNotificationPresentationOptions,
    UNNotificationRequest,
    UNNotificationResponse,
    UNNotificationSettings,
    UNNotificationSound,
    UNUserNotificationCenter,
    UNUserNotificationCenterDelegate,
};

/// Imports the seam and its values.
use crate::macos::center::{
    Arrival,
    Category,
    Center,
    Request,
};
/// Imports what is reported of a notification.
use crate::macos::board::Heard;
/// Imports the sound choice and the permission.
use crate::what_every_system_shares::notice::{
    Permission,
    Sound,
};
/// Imports the reason a call can fail with.
use crate::what_every_system_shares::notification_error::NotificationError;

/// How long the system has to answer a call:
/// the same three seconds a D-Bus step has on Linux (`src/linux/dbus_step_bound.rs`).
/// It also bounds the wait for the person's answer to the permission question;
/// an answer given later is read by the next `permission`.
const ANSWER_BOUND: Duration = Duration::from_secs(3);

/// What the delegate sends on:
/// which notification,
/// and what was done with it.
pub type Answer = (String, Heard);

// What:     `define_class!(...)` is a macro (code that writes code) that registers a new
//           Objective-C class while the program runs. `!` marks a macro call.
//           `#[unsafe(super(NSObject))]` is its parent class, `#[name]` the name macOS
//           knows it by, `#[ivars]` the type of its one field.
// Why:      macOS reports presses only to an Objective-C object, its "delegate";
//           Rust has no other way to make one.
// Gotcha:   the compiler cannot check the method names against Apple's, which is why
//           each `unsafe` carries a `SAFETY` line saying what was checked by hand.
//
// In TS you'd write (pseudocode):
// ```ts
// class Delegate extends NSObject {
//   constructor(private answers: (answer: Answer) => void) {}
//   willPresent(center, notification, done) {}
//   didReceive(center, response, done) {}
// }
// ```
define_class!(
    // SAFETY: `NSObject` asks nothing of a subclass, and this one has no `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "MonochromaticDesktopNotificationDelegate"]
    #[ivars = Sender<Answer>]
    /// The object macOS calls;
    /// its one field is the queue the answers go into.
    struct Delegate;

    // SAFETY: `NSObjectProtocol` is what every `NSObject` does already.
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: the two signatures are those of `UNUserNotificationCenterDelegate`.
    unsafe impl UNUserNotificationCenterDelegate for Delegate {
        /// Asked while the app is in front:
        /// without an answer macOS shows nothing then.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn will_present(
            &self,
            _center: &UNUserNotificationCenter,
            notification: &UNNotification,
            completion: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            // What:     `completion` is an Objective-C "block": a callback macOS hands us,
            //           of the type `DynBlock<dyn Fn(...)>`, "some function with this shape".
            // Why:      macOS waits for it to be called with how to show the notification.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // done(quiet ? List : List | Banner);
            // ```
            let content = notification.request().content();
            let quiet = content.respondsToSelector(sel!(interruptionLevel))
                && content.interruptionLevel() == UNNotificationInterruptionLevel::Passive;
            // `|` adds flags together.
            let mut options = UNNotificationPresentationOptions::List;
            if !quiet {
                options |= UNNotificationPresentationOptions::Banner;
            }
            if content.sound().is_some() {
                options |= UNNotificationPresentationOptions::Sound;
            }
            // `(options,)` is a one-element tuple, the argument list of the block.
            completion.call((options,));
        }

        /// Told of a press or a dismissal.
        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn did_receive(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            completion: &DynBlock<dyn Fn()>,
        ) {
            let identifier = response.notification().request().identifier().to_string();
            let action = response.actionIdentifier().to_string();
            // What:     `unsafe { ... }` marks reading two constants that live in Apple's library;
            //           the compiler cannot vouch for foreign memory. `.to_string()` copies
            //           each `NSString` (Foundation's text) into a Rust `String`.
            // Why:      To tell a click and a dismissal from a button's key.
            // SAFETY: two constant strings the framework defines.
            let (body, dismissal) = unsafe {
                (
                    UNNotificationDefaultActionIdentifier.to_string(),
                    UNNotificationDismissActionIdentifier.to_string(),
                )
            };
            if action == body {
                // A click on the notification itself; no system reports it to the app.
                tracing::debug!(identifier = %identifier, "a notification was clicked");
            } else {
                let heard = if action == dismissal {
                    Heard::Dismissed
                } else {
                    Heard::Button(action)
                };
                // What:     `self.ivars()` is the object's field, the sending end of a queue
                //           (`mpsc::Sender`); `((identifier, heard))` sends a pair.
                // Why:      The press is handled on a thread of the crate's, not on macOS's.
                if self.ivars().send((identifier, heard)).is_err() {
                    tracing::debug!("answer dropped: the thread that hears presses has ended");
                }
            }
            completion.call(());
        }
    }
);

/// Why this process cannot use the center,
/// or `None` when it can.
/// `currentNotificationCenter` throws an Objective-C exception,
/// which ends the program,
/// in a process that is not inside an app bundle (`cargo run`,
/// the tests).
pub fn why_there_is_no_center() -> Option<String> {
    // What:     `NSBundle::mainBundle()` is the folder macOS thinks this program lives in;
    //           `::` calls a function of the type itself. `Option<String>` above is
    //           `string | undefined`: `Some(text)` or `None`.
    // Why:      An identifier and a path ending `.app` tell an app from a bare program.
    let bundle = NSBundle::mainBundle();
    let path = bundle.bundlePath().to_string();
    if bundle.bundleIdentifier().is_none() || !path.ends_with(".app") {
        return Some(format!("the program does not run from an app bundle: {path}"));
    }
    return None;
}

/// The system's center.
/// It holds nothing:
/// the center is one object the system hands out on demand.
pub struct SystemCenter;

/// Wait for what a completion handler sends.
///
/// What:
///     `<Answered>` is a type parameter,
///     `&Receiver` a borrowed receiving end of a queue.
/// Why:
///     macOS answers on a thread of its own,
///     at a later time;
///     the caller's call is synchronous and bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answered = <Answered>(p: Promise<Answered>) => Promise.race([p, rejectAfter(3000)]);
/// ```
fn answered<Answered>(receiver: &Receiver<Answered>) -> Result<Answered, NotificationError> {
    return receiver
        .recv_timeout(ANSWER_BOUND)
        .map_err(|error| return NotificationError::NoAnswer(error.to_string()));
}

/// The system's words for a failure,
/// sorted into what a caller can act on.
///
/// What:
///     `*mut NSError` is a raw pointer,
///     as C has them:
///     it may be null ("no error"),
///     which the type does not say.
///     `Result<(), E>` is success with nothing,
///     or an `E`.
/// Why:
///     This is the shape in which Apple's handlers report a failure.
fn explain(error: *mut NSError) -> Result<(), NotificationError> {
    // SAFETY: the framework hands null or an error that lives as long as the handler runs.
    let Some(failure) = (unsafe { error.as_ref() }) else {
        return Ok(());
    };
    let words = failure.localizedDescription().to_string();
    // SAFETY: a constant string the framework defines.
    let ours = unsafe { UNErrorDomain }.is_some_and(|domain| return failure.domain().to_string() == domain.to_string());
    if ours && failure.code() == UNErrorCode::NotificationsNotAllowed.0 {
        return Err(NotificationError::Refused(words));
    }
    return Err(NotificationError::Other(words));
}

/// Methods of `SystemCenter`.
impl SystemCenter {
    /// Take the delegate's seat,
    /// so presses are reported into `answers`.
    /// Call once,
    /// and only where `why_there_is_no_center` answers `None`.
    pub fn connect(answers: Sender<Answer>) -> SystemCenter {
        let allocated = Delegate::alloc().set_ivars(answers);
        // SAFETY: `init` of `NSObject` takes nothing and returns the object.
        let delegate: Retained<Delegate> = unsafe { msg_send![super(allocated), init] };
        UNUserNotificationCenter::currentNotificationCenter()
            .setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        // The center holds its delegate weakly; `forget` keeps it for the life of the process.
        // `mem::forget` drops the variable without freeing the object.
        std::mem::forget(delegate);
        return SystemCenter;
    }
}

/// The calls on the system.
impl Center for SystemCenter {
    /// Reads the notification settings.
    fn permission(&self) -> Result<Permission, NotificationError> {
        // What:     `mpsc::channel` makes a queue's two ends. `RcBlock::new(move |..| {..})`
        //           wraps a Rust closure as an Objective-C block; `move` gives the closure
        //           its own `sender`. `NonNull<T>` is a pointer that is never null.
        // Why:      macOS hands the settings to a callback; the queue carries them back here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const settings = await new Promise((resolve) => center.getSettings(resolve));
        // ```
        let (sender, receiver) = mpsc::channel::<Permission>();
        let block = RcBlock::new(move |settings: NonNull<UNNotificationSettings>| {
            // SAFETY: the framework hands a live settings object to the handler.
            let status = unsafe { settings.as_ref() }.authorizationStatus();
            let permission = if status == UNAuthorizationStatus::NotDetermined {
                Permission::NotAsked
            } else if status == UNAuthorizationStatus::Denied {
                Permission::Refused
            } else {
                Permission::Allowed
            };
            // A send fails only when the wait was given up.
            if sender.send(permission).is_err() {
                tracing::debug!("the permission arrived after the wait was given up");
            }
        });
        UNUserNotificationCenter::currentNotificationCenter().getNotificationSettingsWithCompletionHandler(&block);
        return answered(&receiver);
    }

    /// Puts the permission question for banners and sounds.
    fn request_authorization(&self) -> Result<(), NotificationError> {
        let (sender, receiver) = mpsc::channel::<Result<(), NotificationError>>();
        let block = RcBlock::new(move |_granted: Bool, error: *mut NSError| {
            if sender.send(explain(error)).is_err() {
                tracing::debug!("the permission answer arrived after the wait was given up");
            }
        });
        UNUserNotificationCenter::currentNotificationCenter().requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &block,
        );
        return answered(&receiver)?;
    }

    /// Hands every set of buttons over as categories.
    fn set_categories(
        &self,
        categories: &[Category],
    ) {
        // What:     `.iter().map(|x| ...).collect()` is `array.map(...)`. `Retained<T>` is an
        //           owned reference to an Objective-C object, freed when it goes out of use.
        //           `&NSString::from_str(..)` lends a copy of a Rust text to macOS.
        // Why:      macOS takes its own objects, not ours.
        let registered: Vec<Retained<UNNotificationCategory>> = categories
            .iter()
            .map(|category| {
                let actions: Vec<Retained<UNNotificationAction>> = category
                    .buttons
                    .iter()
                    .map(|button| {
                        return UNNotificationAction::actionWithIdentifier_title_options(
                            &NSString::from_str(&button.key),
                            &NSString::from_str(&button.label),
                            UNNotificationActionOptions::empty(),
                        );
                    })
                    .collect();
                let options = if category.reports_dismissal {
                    UNNotificationCategoryOptions::CustomDismissAction
                } else {
                    UNNotificationCategoryOptions::empty()
                };
                return UNNotificationCategory::categoryWithIdentifier_actions_intentIdentifiers_options(
                    &NSString::from_str(&category.identifier),
                    &NSArray::from_retained_slice(&actions),
                    &NSArray::new(),
                    options,
                );
            })
            .collect();
        UNUserNotificationCenter::currentNotificationCenter()
            .setNotificationCategories(&NSSet::from_retained_slice(&registered));
    }

    /// Delivers a request with no trigger,
    /// so at once.
    fn add(
        &self,
        request: &Request,
    ) -> Result<(), NotificationError> {
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(&request.title));
        content.setBody(&NSString::from_str(&request.body));
        if request.sound == Sound::Allowed {
            content.setSound(Some(&UNNotificationSound::defaultSound()));
        }
        if let Some(category) = request.category.as_ref() {
            content.setCategoryIdentifier(&NSString::from_str(category));
        }
        // macOS 12 brought interruption levels; asking first keeps macOS 11 from throwing.
        if content.respondsToSelector(sel!(setInterruptionLevel:)) {
            content.setInterruptionLevel(match request.arrival {
                Arrival::Quiet => UNNotificationInterruptionLevel::Passive,
                Arrival::Shown => UNNotificationInterruptionLevel::Active,
            });
        }
        let delivery = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSString::from_str(&request.identifier),
            &content,
            // `None`: no trigger, so it is delivered now.
            None,
        );
        let (sender, receiver) = mpsc::channel::<Result<(), NotificationError>>();
        let block = RcBlock::new(move |error: *mut NSError| {
            if sender.send(explain(error)).is_err() {
                tracing::debug!("the delivery was answered after the wait was given up");
            }
        });
        UNUserNotificationCenter::currentNotificationCenter()
            .addNotificationRequest_withCompletionHandler(&delivery, Some(&block));
        return answered(&receiver)?;
    }

    /// Takes the notification down,
    /// whether pending or delivered.
    fn remove(
        &self,
        identifier: &str,
    ) {
        let identifiers = NSArray::from_retained_slice(&[NSString::from_str(identifier)]);
        let center = UNUserNotificationCenter::currentNotificationCenter();
        center.removePendingNotificationRequestsWithIdentifiers(&identifiers);
        center.removeDeliveredNotificationsWithIdentifiers(&identifiers);
    }
}

/// Test of the bounded wait.
#[cfg(test)]
#[path = "system_center_tests.rs"]
mod tests;
