//! The views of the clock window: `LanguageClockViews` answers the compositor's pull port `Views` from the `LanguageWindow` of `fs-core-object-text` and `Follower`
//! (the texts follow the person's language object), and `Instant` is the time and day the window shows, an argument of the texts and never
//! part of them.
//!
//! Pattern: Adapter (the `Views` port over the live language view) + Observer (the window follows the owner).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor::description::Name;
use fs_core_compositor::windows::Views;
use fs_core_compositor_sources::Caller;
use fs_core_object_text::{Args, Follower, LanguageChoice, LanguageWindow, TextId, Words};
use fs_core_object_text_icu::{Mf2Texts, Source};
use fs_core_registry::live::{Applied, Owner, Update};
use fs_object_language_tag::Language;
use std::sync::{Arc, Mutex, PoisonError};

/// The names of the views of the clock window (data of the clock description).
pub const VIEW_TITLE: &str = "clock-title";
/// The view that shows the line with the instant.
pub const VIEW_TIME: &str = "time-now";
/// The view that shows the style of the time text. Like the other view names it is the name the clock description binds to a slot; the
/// style word it answers is data (the text `clock.time-style` of the module's texts), not a literal of the code.
pub const VIEW_STYLE: &str = "time-style";

/// The texts of the clock in the languages the module ships: the files `texts/en.mf2` and `texts/de.mf2` of the module, read at build time
/// (one source of the words, no second copy).
pub const SOURCES: &[Source] = &[
    Source {
        language: "en",
        text: include_str!("../../../sheet/texts/en.mf2"),
    },
    Source {
        language: "de",
        text: include_str!("../../../sheet/texts/de.mf2"),
    },
];

/// The instant the window shows: the time and the day as the clock module gave them (already formatted by the clock's own view).
#[derive(Clone, Debug, Default)]
pub struct Instant {
    /// The time of day.
    pub time: String,
    /// The day.
    pub day: String,
}

/// The views of one clock window.
pub struct LanguageClockViews {
    window: LanguageWindow,
    follower: Follower<Mf2Texts>,
    now_ms: Box<dyn Fn() -> u64 + Send + Sync>,
    instant: Arc<Mutex<Instant>>,
}

impl LanguageClockViews {
    /// A window that follows the language object served by `owner` (the verified identity of the object host that holds the person's
    /// `me` object); `now_ms` is the monotonic clock the live view asks; `max_silence_ms` is the bound of the host, none for never.
    pub fn new(
        owner: Owner,
        max_silence_ms: Option<u64>,
        now_ms: impl Fn() -> u64 + Send + Sync + 'static,
    ) -> Self {
        Self {
            window: LanguageWindow::new(owner, max_silence_ms),
            follower: Follower::new(|language: &Language| Mf2Texts::new(SOURCES, language)),
            now_ms: Box::new(now_ms),
            instant: Arc::new(Mutex::new(Instant::default())),
        }
    }

    /// Takes one message of the owner (`from` is the sender the door client verified): the language change, or a snapshot.
    pub fn apply(&self, from: &Owner, update: Update<LanguageChoice>) -> Applied {
        self.window.apply(from, update, (self.now_ms)())
    }

    /// The owner is alive (a heartbeat): the silence clock restarts.
    pub fn heard(&self, from: &Owner) {
        self.window.heard(from, (self.now_ms)());
    }

    /// True while the window has no usable language and should ask the owner for a snapshot.
    pub fn needs_snapshot(&self) -> bool {
        self.window.needs_snapshot()
    }

    /// The instant the window shows from now on.
    pub fn set_instant(&self, instant: Instant) {
        *self.instant.lock().unwrap_or_else(PoisonError::into_inner) = instant;
    }
}

impl Views for LanguageClockViews {
    fn text(&self, _caller: &Caller, view: &Name) -> Option<String> {
        let texts = self.follower.current(&self.window, (self.now_ms)());
        let say = |id: &str, args: &Args| texts.say(&TextId::new(id), args).text().to_owned();
        match view.as_str() {
            VIEW_TITLE => Some(say("clock.title", &Args::new())),
            VIEW_TIME => {
                let instant = self.instant.lock().unwrap_or_else(PoisonError::into_inner);
                let args = Args::new()
                    .text("time", &instant.time)
                    .text("day", &instant.day);
                Some(say("clock.date", &args))
            }
            VIEW_STYLE => Some(say("clock.time-style", &Args::new())),
            _ => None,
        }
    }
}
