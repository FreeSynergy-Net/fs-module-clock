//! A clock window that follows the person's language object: the compositor's pull port `Views` answered from the `LanguageWindow` of `fs-core-object-text` and
//! `Follower`. The compositor asks again on every draw, so one language change from the owner shows in the next draw (no push, no timer
//! here). The instant (time, day) is an argument of the texts, never part of them, so a language change leaves it as it is.
//!
//! Pattern: Adapter (the `Views` port over the live language view) + Observer (the window follows the owner).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod views;

pub use views::{Instant, LanguageClockViews, SOURCES, VIEW_STYLE, VIEW_TIME, VIEW_TITLE};
