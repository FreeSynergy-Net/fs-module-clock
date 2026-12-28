//! Rows of the language-following clock window (rows cl1-cl3 of the language-object card, window side): the real compositor draws the clock description
//! through the fakes of the kits; the views are `LanguageClockViews`. One change from the owner shows in the next draw, the instant stays,
//! a window that heard nothing shows English (not a language it never had), and a window that missed an update says so by showing English.
//!
//! Pattern: Conformance rows over the real compositor and fakes of the other ports.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor::compose::ComposeSettings;
use fs_core_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_compositor::windows::{Compositor, CompositorLimits, Connection, Parts, PortSet};
use fs_core_compositor_contract::{
    ActorRef, Engine, FrontendRef, LookRef, OpenWindow, Size, SizeCeiling, Target,
};
use fs_core_compositor_kit::{
    FakeActionSink, FakeClock, FakeDescriptionSource, FakeDoor, FakeModuleLink, FakeNonceSource,
    RecordingDraw, SharedLink,
};
use fs_core_engine_contract::{BlockName, ConnectionAudience, SlotName, SlotValue};
use fs_core_engine_kit::FakeEngineDraw;
use fs_core_object_text::{LanguageChoice, LanguageOwner};
use fs_core_registry::live::{Applied, Owner, Revision};
use fs_core_value::{PartyKind, PersonRef, Reference};
use fs_module_clock_window::{Instant, LanguageClockViews};
use fs_object_language_tag::Language;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const DESCRIPTION: &str = r#"
schema = 4
kind = "frontend"
id = "clock-window"
extends = "net.freesynergy.Clock"
title = "clock-title"

[[page]]
elem = "page:main"
page = "main"
frame = "app-window"
navigation = "single"

[[page.place]]
elem = "block:main/title"
at = "title"
block = "text"

[[page.place.bind]]
elem = "bind:title/1"
slot = "text"
nth = 0
view = "clock-title"

[[page.place]]
elem = "block:main/time"
at = "time"
block = "text"

[[page.place.bind]]
elem = "bind:time/1"
slot = "text"
nth = 0
view = "time-now"

[[message]]
elem = "message:title"
key = "clock-title"
lang = "en"
text = "Clock"
"#;

const BLOCKS: [&str; 2] = ["app-window", "text"];

type Draw = Connection<RecordingDraw<FakeEngineDraw>>;
type Ports = PortSet<
    FakeDescriptionSource,
    FakeDoor,
    FakeClock,
    Draw,
    SharedLink,
    FakeActionSink,
    FakeNonceSource,
    Shared,
>;

/// The window's views are shared with the test so it can feed the owner's updates while the compositor holds them.
struct Shared(Arc<LanguageClockViews>);

impl fs_core_compositor::windows::Views for Shared {
    fn text(
        &self,
        caller: &fs_core_compositor_sources::Caller,
        view: &fs_core_compositor::description::Name,
    ) -> Option<String> {
        self.0.text(caller, view)
    }
}

fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

fn anna() -> PersonRef {
    PersonRef {
        id: reference("urn:uuid:0190a000-0000-7000-8000-000000000001"),
        kind: PartyKind::Person,
        frozen_copy: None,
    }
}

fn me() -> Owner {
    Owner::new("fs-object-host")
}

fn choice(tag: &str) -> LanguageChoice {
    LanguageChoice::new(Language::parse(tag).unwrap(), "auto")
}

struct Rig {
    compositor: Compositor<Ports>,
    engine: FakeEngineDraw,
    views: Arc<LanguageClockViews>,
    ms: Arc<AtomicU64>,
}

fn rig(max_silence_ms: Option<u64>) -> Rig {
    let frontend = FrontendRef(reference("urn:fs:frontend:clock:1"));
    let known = KnownBlocks::from_names(BLOCKS).unwrap();
    let description = read_description(DESCRIPTION, &known, ReadLimits::default()).unwrap();
    let source = FakeDescriptionSource::new().with(frontend, description);
    let engine = FakeEngineDraw::new();
    let blocks = BLOCKS
        .iter()
        .map(|b| BlockName::parse(b).unwrap())
        .collect();
    let draw = RecordingDraw::new(engine.clone(), blocks);
    let ms = Arc::new(AtomicU64::new(0));
    let reader = Arc::clone(&ms);
    // the test is the host: it hands in the resolved setting `module.clock.time-style` (the default of the sheet row)
    let style = "mono".to_owned();
    let views = Arc::new(LanguageClockViews::new(
        me(),
        max_silence_ms,
        style,
        move || reader.load(Ordering::SeqCst),
    ));
    views.set_instant(Instant {
        time: "12:30".into(),
        day: "27.12.".into(),
    });
    let parts = Parts {
        descriptions: source,
        door: FakeDoor::new(),
        clock: FakeClock::new(),
        draw: Connection::new(draw, ConnectionAudience::Compositor),
        link: SharedLink(Arc::new(FakeModuleLink::new())),
        sink: FakeActionSink::new(),
        ids: FakeNonceSource::new(),
        views: Shared(Arc::clone(&views)),
    };
    Rig {
        compositor: Compositor::new(
            parts,
            CompositorLimits::standard(),
            ComposeSettings::standard(),
        ),
        engine,
        views,
        ms,
    }
}

fn draw(rig: &Rig) -> (String, String) {
    let view = rig.compositor.as_subject(anna());
    let size = Size::new(200, 100, SizeCeiling::new(4096).unwrap()).unwrap();
    let mut target = Target::of_kind(reference("urn:fs:kind:clock"));
    target.frontend = Some(FrontendRef(reference("urn:fs:frontend:clock:1")));
    view.render(target, size, LookRef(reference("urn:fs:look:default")))
        .unwrap();
    let scene = rig
        .engine
        .drawn()
        .last()
        .cloned()
        .expect("a scene was drawn");
    let text = SlotName::parse("text").unwrap();
    let of = |index: usize| match scene.root.children[index]
        .slots
        .iter()
        .find(|s| s.name == text)
        .map(|s| &s.value)
    {
        Some(SlotValue::Text(t)) => t.as_str().to_owned(),
        other => panic!("a text was expected, got {other:?}"),
    };
    (of(0), of(1))
}

fn open(rig: &Rig) {
    let who = anna();
    let mut request = OpenWindow::new(
        FrontendRef(reference("urn:fs:frontend:clock:1")),
        ActorRef(who.clone()),
    );
    let _ = &mut request;
    rig.compositor.as_subject(who).open(request).unwrap();
}

/// W-1: one change from the owner shows in the next draw: title and date line are in the new language, the instant is the same.
#[test]
fn w1_one_language_change_shows_in_the_next_draw_and_the_instant_stays() {
    let rig = rig(None);
    open(&rig);
    let mut owner = LanguageOwner::new(choice("en"), Revision(1));
    assert_eq!(rig.views.apply(&me(), owner.snapshot()), Applied::Accepted);
    assert_eq!(draw(&rig), ("Clock".into(), "It is 12:30 on 27.12.".into()));
    rig.ms.store(5, Ordering::SeqCst);
    let update = owner
        .change(choice("de"), Revision(2))
        .unwrap()
        .expect("new");
    assert_eq!(rig.views.apply(&me(), update), Applied::Accepted);
    assert_eq!(
        draw(&rig),
        ("Uhr".into(), "Es ist 12:30 Uhr am 27.12.".into())
    );
}

/// W-2: a window that heard nothing shows English (the refusal is named by the live view), and asks for a snapshot; after the snapshot it is
/// in the person's language.
#[test]
fn w2_a_window_that_heard_nothing_shows_english_then_follows_the_snapshot() {
    let rig = rig(None);
    open(&rig);
    assert!(rig.views.needs_snapshot());
    assert_eq!(draw(&rig).0, "Clock");
    let owner = LanguageOwner::new(choice("de"), Revision(1));
    assert_eq!(rig.views.apply(&me(), owner.snapshot()), Applied::Accepted);
    assert!(!rig.views.needs_snapshot());
    assert_eq!(draw(&rig).0, "Uhr");
}

/// W-3: the instant is data of the window, not of the texts: a new instant changes the line in the language that is shown.
#[test]
fn w3_a_new_instant_shows_in_the_language_that_is_shown() {
    let rig = rig(None);
    open(&rig);
    let owner = LanguageOwner::new(choice("de"), Revision(1));
    rig.views.apply(&me(), owner.snapshot());
    rig.views.set_instant(Instant {
        time: "12:31".into(),
        day: "27.12.".into(),
    });
    assert_eq!(draw(&rig).1, "Es ist 12:31 Uhr am 27.12.");
}

/// W-4: a message of another sender is not the owner: the window keeps what it had.
#[test]
fn w4_a_message_of_another_sender_changes_nothing() {
    let rig = rig(None);
    open(&rig);
    let mut owner = LanguageOwner::new(choice("en"), Revision(1));
    rig.views.apply(&me(), owner.snapshot());
    let update = owner
        .change(choice("de"), Revision(2))
        .unwrap()
        .expect("new");
    let stranger = Owner::new("somebody-else");
    assert_ne!(rig.views.apply(&stranger, update), Applied::Accepted);
    assert_eq!(draw(&rig).0, "Clock");
}

/// W-5: with a silence bound, an owner that falls silent leaves the window in English (never the old language as if current); a heartbeat
/// keeps it.
#[test]
fn w5_silence_shows_english_and_a_heartbeat_keeps_the_language() {
    let rig = rig(Some(100));
    open(&rig);
    let owner = LanguageOwner::new(choice("de"), Revision(1));
    rig.views.apply(&me(), owner.snapshot());
    rig.ms.store(90, Ordering::SeqCst);
    rig.views.heard(&me());
    rig.ms.store(150, Ordering::SeqCst);
    assert_eq!(draw(&rig).0, "Uhr", "alive owner, language kept");
    rig.ms.store(400, Ordering::SeqCst);
    assert_eq!(draw(&rig).0, "Clock", "silent owner: English");
}
