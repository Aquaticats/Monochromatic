//! The real `UNUserNotificationCenter`,
//! and the delegate object through which macOS reports what the person did.
//! Nothing here is reached outside an app bundle.

/// Import the queue between threads.
/// What:
///     `mpsc` ("many producers,
/// single consumer") is the standard library's queue:
/// any number of senders,
/// one receiver.
/// Why:
///     macOS calls back on threads of its own,
/// and the answer has to reach the caller's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1, port2 } = new MessageChannel();
/// ```
use std::sync::mpsc;

/// Import the receiving end of a queue.
/// What:
///     `Receiver<T>` takes values of type `T` out of the queue;
/// its partner is `Sender<T>`.
/// Why:
///     The bounded wait is written once,
/// over this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// port2: MessagePort
/// ```
use std::sync::mpsc::Receiver;

/// Import the sending end of a queue.
/// What:
///     `Sender<T>` puts values into the queue and may be moved to another thread.
/// Why:
///     The delegate keeps one for the presses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// port1: MessagePort
/// ```
use std::sync::mpsc::Sender;

/// Import the length of time.
/// What:
///     `Duration` is a span of time that knows its unit;
/// a bare number would not.
/// Why:
///     The wait for the system is bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_BOUND_MS = 3000; // TS uses plain milliseconds
/// ```
use std::time::Duration;

/// Import the never-null pointer.
/// What:
///     `NonNull<T>` is a raw pointer,
/// as C has them,
/// that is promised not to be null.
///     Its sibling `*mut T` may be null.
/// Why:
///     The settings arrive as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No counterpart: TS has no pointers.
/// ```
use std::ptr::NonNull;

/// What:
///     `block2` is the crate that brings Objective-C "blocks" (Apple's callbacks) to Rust.
///     `DynBlock<dyn Fn(..)>` is a block of some such shape that somebody else made.
/// Why:
///     macOS hands the delegate a block to call when it is done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DynBlock } from 'block2';
/// ```
use block2::DynBlock;

/// What:
///     `RcBlock` is a block this program makes out of a Rust closure,
///     shared by reference counting:
///     macOS keeps a copy as long as it needs it.
/// Why:
///     The completion handlers passed to macOS are made here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RcBlock } from 'block2';
/// ```
use block2::RcBlock;

/// What:
///     `objc2` is the crate that lets Rust talk to the Objective-C runtime,
///     the object system of macOS.
///     `AnyThread` marks a class whose objects may be made on any thread,
///     and gives it `alloc()`.
///     Its sibling is `MainThreadOnly`,
///     which needs a `MainThreadMarker`,
///     a proof of being on the main thread.
///     No marker is needed anywhere in this file:
///     Apple lets the notification center and this delegate be
///     used from any thread,
///     and the bindings ask for none.
/// Why:
///     The delegate is made on the app's notifier thread,
///     not the main one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnyThread } from 'objc2';
/// ```
use objc2::AnyThread;

/// What:
///     `DefinedClass` is the trait of classes declared by `define_class!`;
///     it gives `self.ivars()`,
///     the object's fields.
/// Why:
///     The delegate reads the queue it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DefinedClass } from 'objc2';
/// ```
use objc2::DefinedClass;

/// What:
///     `define_class!` is the macro that registers a new Objective-C class from Rust.
/// Why:
///     The delegate is such a class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { define_class } from 'objc2';
/// ```
use objc2::define_class;

/// What:
///     `msg_send!` sends an Objective-C message,
///     that is,
///     calls a method by its name while the program runs.
/// Why:
///     The new object's parent initializer has no ready-made Rust method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { msg_send } from 'objc2';
/// ```
use objc2::msg_send;

/// What:
///     `sel!` makes a "selector":
///     the value that names a method,
///     like the string key of a method in TS.
/// Why:
///     To ask an object whether it has a method before calling it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sel } from 'objc2';
/// ```
use objc2::sel;

/// Import the owned reference to an Objective-C object.
/// What:
///     `Retained<T>` holds one count of an Objective-C object's reference count and gives it back when it goes
///     out of use.
/// Its siblings:
/// `&T` borrows an object without a count of its own,
/// `Option<Retained<T>>`
///     may be empty (Objective-C's `nil`),
/// and `Weak<T>` holds no count and empties itself when the object goes.
/// Why:
///     Objects made here must stay alive while used and be freed after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference in TS is kept alive by the garbage collector.
/// ```
use objc2::rc::Retained;

/// What:
///     `Bool` is Objective-C's true-or-false,
///     which is not the same in memory as Rust's `bool`.
/// Why:
///     The permission handler is given one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bool } from 'objc2::runtime';
/// ```
use objc2::runtime::Bool;

/// What:
///     `ProtocolObject<dyn P>` is an object seen only as "something that follows protocol `P`";
///     a protocol is
///     Objective-C's interface.
/// Why:
///     The center accepts its delegate in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProtocolObject } from 'objc2::runtime';
/// ```
use objc2::runtime::ProtocolObject;

/// Import `NSArray`.
/// What:
///     `objc2-foundation` declares Apple's Foundation framework,
/// the base classes every Apple program uses.
/// `NSArray` is its list.
/// Why:
///     The center takes identifiers and actions as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TS has its own strings, arrays, sets and errors.
/// ```
use objc2_foundation::NSArray;

/// Import `NSBundle`.
/// What:
///     `objc2-foundation` declares Apple's Foundation framework,
/// the base classes every Apple program uses.
/// `NSBundle` is a folder holding a program and its description;
/// an `.app` is one.
/// Why:
///     To find out whether this program runs from an app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TS has its own strings, arrays, sets and errors.
/// ```
use objc2_foundation::NSBundle;

/// Import `NSError`.
/// What:
///     `objc2-foundation` declares Apple's Foundation framework,
/// the base classes every Apple program uses.
/// `NSError` is its error object:
/// a domain,
/// a number and words.
/// Why:
///     macOS reports failures with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TS has its own strings, arrays, sets and errors.
/// ```
use objc2_foundation::NSError;

/// Import `NSObject`.
/// What:
///     `objc2-foundation` declares Apple's Foundation framework,
/// the base classes every Apple program uses.
/// `NSObject` is the root class of Objective-C objects.
/// Why:
///     The delegate is a subclass of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TS has its own strings, arrays, sets and errors.
/// ```
use objc2_foundation::NSObject;

/// Import `NSObjectProtocol`.
/// What:
///     `objc2-foundation` declares Apple's Foundation framework,
/// the base classes every Apple program uses.
/// `NSObjectProtocol` lists what every object answers to.
/// Why:
///     The delegate protocol requires it,
/// and `respondsToSelector` comes from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TS has its own strings, arrays, sets and errors.
/// ```
use objc2_foundation::NSObjectProtocol;

/// Import `NSSet`.
/// What:
///     `objc2-foundation` declares Apple's Foundation framework,
/// the base classes every Apple program uses.
/// `NSSet` is its set.
/// Why:
///     Categories are registered as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TS has its own strings, arrays, sets and errors.
/// ```
use objc2_foundation::NSSet;

/// Import `NSString`.
/// What:
///     `objc2-foundation` declares Apple's Foundation framework,
/// the base classes every Apple program uses.
/// `NSString` is its text;
/// a Rust `String` has to be copied into one and back.
/// Why:
///     Every text handed to macOS is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TS has its own strings, arrays, sets and errors.
/// ```
use objc2_foundation::NSString;

/// Import `UNAuthorizationOptions`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// The kinds of notification an app may ask to use,
/// as flags.
/// Why:
///     The question asks for banners and sounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNAuthorizationOptions;

/// Import `UNAuthorizationStatus`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// What the person answered.
/// Why:
///     `permission` sorts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNAuthorizationStatus;

/// Import `UNErrorCode`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// The numbers of the framework's errors.
/// Why:
///     To know a refusal from other failures without typing its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNErrorCode;

/// Import `UNErrorDomain`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// The name under which the framework's errors are numbered.
/// Why:
///     A number means something only within its domain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNErrorDomain;

/// Import `UNMutableNotificationContent`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// The words and settings of a notification,
/// changeable until sent.
/// Why:
///     `add` fills one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNMutableNotificationContent;

/// Import `UNNotification`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// A notification that is being or was delivered.
/// Why:
///     The delegate is handed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotification;

/// Import `UNNotificationAction`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// One button.
/// Why:
///     Categories are built of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationAction;

/// Import `UNNotificationActionOptions`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// Flags of a button.
/// Why:
///     No flag is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationActionOptions;

/// Import `UNNotificationCategory`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// A named set of buttons.
/// Why:
///     A notification picks its buttons by the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationCategory;

/// Import `UNNotificationCategoryOptions`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// Flags of a category.
/// Why:
///     One asks to be told of dismissals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationCategoryOptions;

/// Import `UNNotificationDefaultActionIdentifier`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// The action name of a click on the notification itself.
/// Why:
///     Such a click is not a button.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationDefaultActionIdentifier;

/// Import `UNNotificationDismissActionIdentifier`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// The action name of a dismissal.
/// Why:
///     A dismissal is reported as such.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationDismissActionIdentifier;

/// Import `UNNotificationInterruptionLevel`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// How much a notification intrudes.
/// Why:
///     Quiet ones are `Passive`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationInterruptionLevel;

/// Import `UNNotificationPresentationOptions`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// Flags saying how to show a notification while the app is in front.
/// Why:
///     `will_present` answers with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationPresentationOptions;

/// Import `UNNotificationRequest`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// Content plus identifier plus when.
/// Why:
///     It is what the center is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationRequest;

/// Import `UNNotificationResponse`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// What the person did.
/// Why:
///     `did_receive` is handed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationResponse;

/// Import `UNNotificationSettings`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// The person's settings for this app.
/// Why:
///     The permission is in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationSettings;

/// Import `UNNotificationSound`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// A sound.
/// Why:
///     An audible request carries the default one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNNotificationSound;

/// Import `UNUserNotificationCenter`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// The system's service for notifications.
/// Why:
///     Every call here goes to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNUserNotificationCenter;

/// Import `UNUserNotificationCenterDelegate`.
/// What:
///     `objc2-user-notifications` is the part of the `objc2` family of crates that declares Apple's
///     UserNotifications framework to Rust,
/// generated from Apple's headers.
/// The protocol of the object that is told of presses.
/// Why:
///     The delegate follows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No library: a browser's `Notification` is the nearest thing TS has to this framework.
/// ```
use objc2_user_notifications::UNUserNotificationCenterDelegate;

/// What:
///     `Heard` is what the person did.
/// Why:
///     The delegate sends it on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Heard } from './board';
/// ```
use crate::macos::board::Heard;

/// What:
///     `Arrival` says whether a request is quiet.
/// Why:
///     It becomes the interruption level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arrival } from './center';
/// ```
use crate::macos::center::Arrival;

/// What:
///     `Category` is a set of buttons.
/// Why:
///     It becomes a `UNNotificationCategory`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Category } from './center';
/// ```
use crate::macos::center::Category;

/// What:
///     `Center` is the interface to the system.
/// Why:
///     This file implements it with the real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Center } from './center';
/// ```
use crate::macos::center::Center;

/// What:
///     `Request` is one notification.
/// Why:
///     It becomes a `UNNotificationRequest`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Request } from './center';
/// ```
use crate::macos::center::Request;

/// What:
///     `Permission` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     Reading the settings answers with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Permission } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Permission;

/// What:
///     `Sound` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     It decides whether a sound is attached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sound } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Sound;

/// What:
///     `NotificationError` is this crate's closed set of reasons a notification could not be had.
/// Why:
///     The calls in this file fail with one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotificationError } from '../what_every_system_shares/notification_error';
/// ```
use crate::what_every_system_shares::notification_error::NotificationError;

/// How long the system has to answer a call:
/// the same three seconds a D-Bus step has on Linux (`src/linux/dbus_step_bound.rs`).
/// It also bounds the wait for the person's answer to the permission question;
/// an answer given later is read by the next `permission`.
///
/// What:
///     `const` is a value fixed when the program is built;
///     `Duration::from_secs(3)` is three seconds.
/// Why:
///     No call may hold the app's thread without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_BOUND_MS = 3000;
/// ```
const ANSWER_BOUND: Duration = Duration::from_secs(3);

/// What the delegate sends on:
/// which notification,
/// and what was done with it.
///
/// What:
///     `type` gives a name to a type.
///     `(String, Heard)` is a tuple:
///     two values side by side.
/// Why:
///     The delegate and the thread that hears presses agree on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = [string, Heard];
/// ```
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
    // What:
    //     `impl P for T` says `T` follows the trait or protocol `P`. `unsafe` is the programmer's promise for
    //     what the compiler cannot check; `{}` is empty because `NSObject` already does it all.
    // Why:
    //     The delegate protocol requires it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // class Delegate extends NSObject implements NSObjectProtocol {}
    // ```
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: the two signatures are those of `UNUserNotificationCenterDelegate`.
    unsafe impl UNUserNotificationCenterDelegate for Delegate {
        /// Asked while the app is in front:
        /// without an answer macOS shows nothing then.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        // What:
        //     `#[unsafe(method(a:b:c:))]` ties this Rust method to the Objective-C selector of that name; each colon
        //     is one argument. `&Type` lends an object for the length of the call: no count is taken.
        //     `_center` with `_` is an argument that is not used.
        // Why:
        //     macOS calls the method by the selector, not by the Rust name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // willPresent(center: Center, notification: Notification, done: (options: number) => void) {}
        // ```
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
            // What:
            //     `sel!(interruptionLevel)` names the method; `respondsToSelector` asks whether this object has it
            //     (macOS 11 has not). `::` picks a constant of a type.
            // Why:
            //     Calling a method that is not there ends the program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const quiet = 'interruptionLevel' in content && content.interruptionLevel === 'passive';
            // ```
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
            // A block that takes nothing: "done".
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
                // macOS brings the app to the front by itself; the app is told so it can show a window that is down.
                tracing::debug!(identifier = %identifier, "a notification was clicked");
                crate::what_every_system_shares::body_clicks::clicked();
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
            // `()` is the empty argument list.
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
        return Some(format!(
            "the program does not run from an app bundle: {path}"
        ));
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
        // What:
        //     `recv_timeout` waits for a value at most so long. It returns a `Result`; `.map_err(f)` turns its error
        //     into ours, and `|error| ...` is an arrow function.
        // Why:
        //     A silent system ends as `NoAnswer`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Promise.race([answer, timeout]).catch((error) => { throw new NoAnswer(String(error)); });
        // ```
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
    // What:
    //     `.as_ref()` turns a raw pointer into `Option<&NSError>`: `None` for null. `let ... else` leaves at once
    //     when there is no error. `Ok(())` is success with nothing.
    // Why:
    //     Null means the call succeeded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error === null) return;
    // ```
    let Some(failure) = (unsafe { error.as_ref() }) else {
        return Ok(());
    };
    let words = failure.localizedDescription().to_string();
    // SAFETY: a constant string the framework defines.
    let ours = unsafe { UNErrorDomain }
        .is_some_and(|domain| return failure.domain().to_string() == domain.to_string());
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
    // What:
    //     `Sender<Answer>` is taken by value: the delegate owns it from here on. A `Sender` may cross threads
    //     (Rust calls that `Send`), which matters because macOS calls the delegate on a queue of its choosing
    //     and the value was made on ours. The compiler cannot see Apple's queues; `Sender<(String, Heard)>`
    //     being `Send` and `Sync` is what makes it sound.
    // Why:
    //     Presses have to get from macOS's thread to ours.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // connect(answers: (answer: Answer) => void)
    // ```
    pub fn connect(answers: Sender<Answer>) -> SystemCenter {
        // What:
        //     Objective-C makes an object in two steps: `alloc` reserves it, `init` sets it up. `set_ivars` puts the
        //     fields in between.
        // Why:
        //     The queue must be there before macOS can call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const delegate = new Delegate(answers);
        // ```
        let allocated = Delegate::alloc().set_ivars(answers);
        // SAFETY: `init` of `NSObject` takes nothing and returns the object.
        let delegate: Retained<Delegate> = unsafe { msg_send![super(allocated), init] };
        UNUserNotificationCenter::currentNotificationCenter()
            // What:
            //     `&*delegate` reaches through the `Retained` to the object and lends it; `from_ref` views it as the
            //     protocol; `Some` because the setter also accepts "none".
            // Why:
            //     From now on macOS tells this object of presses.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // center.delegate = delegate;
            // ```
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
        UNUserNotificationCenter::currentNotificationCenter()
            .getNotificationSettingsWithCompletionHandler(&block);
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
        UNUserNotificationCenter::currentNotificationCenter()
            .requestAuthorizationWithOptions_completionHandler(
                // `|` joins two flags.
                UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
                &block,
            );
        // The answer is itself a `Result`; `?` takes off the outer one, the wait's.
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
                    // What:
                    //     `|button|` is an arrow function called for each button. `&` lends the new `NSString` to macOS, which
                    //     copies or retains what it keeps.
                    // Why:
                    //     One action per button.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // category.buttons.map((button) => new Action(button.key, button.label))
                    // ```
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
                    // An empty list: no "intents", a feature not used.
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
        // What:
        //     `::new()` makes a new object and hands it back as a `Retained`, freed at the end of this function
        //     unless somebody else keeps it.
        // Why:
        //     The request is filled field by field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const content = new MutableContent();
        // ```
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(&request.title));
        content.setBody(&NSString::from_str(&request.body));
        if request.sound == Sound::Allowed {
            content.setSound(Some(&UNNotificationSound::defaultSound()));
        }
        // Only a notification with buttons names a category.
        if let Some(category) = request.category.as_ref() {
            content.setCategoryIdentifier(&NSString::from_str(category));
        }
        // macOS 12 brought interruption levels; asking first keeps macOS 11 from throwing.
        if content.respondsToSelector(sel!(setInterruptionLevel:)) {
            // What:
            //     `match` here is a value: it picks the level for the arrival.
            // Why:
            //     A quiet request shows no banner.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // content.interruptionLevel = request.arrival === 'quiet' ? 'passive' : 'active';
            // ```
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
            // `Some(&block)`: the handler is optional in Apple's method, and given here.
            .addNotificationRequest_withCompletionHandler(&delivery, Some(&block));
        return answered(&receiver)?;
    }

    /// Takes the notification down,
    /// whether pending or delivered.
    fn remove(
        &self,
        identifier: &str,
    ) {
        // `&[x]` lends a list of one.
        let identifiers = NSArray::from_retained_slice(&[NSString::from_str(identifier)]);
        let center = UNUserNotificationCenter::currentNotificationCenter();
        center.removePendingNotificationRequestsWithIdentifiers(&identifiers);
        center.removeDeliveredNotificationsWithIdentifiers(&identifiers);
    }
}

/// Test of the bounded wait.
///
/// What:
///     `#[cfg(test)]` compiles the next item only for tests;
///     `mod` declares a module.
/// Why:
///     The test reaches the private wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // system_center.test.ts imports from './system_center'
/// ```
#[cfg(test)]
#[path = "system_center_tests.rs"]
mod tests;
