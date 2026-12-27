# Checklist: fs-module-clock

- [x] (2026-12-22) Look first: which existing kinds already cover it (calendar events and their alerts, planning, the JSCalendar values moving into fs-types); the clock module extends them and builds nothing twice.
- [ ] Kinds as sheets on the object layer: Alarm (extends the shared alert/event), Timer, Stopwatch; one Clock module, every action a workflow. WorldClock is built (label, zone stored as text, NOT yet checked); a shared `ClockSet` collection (+ `clock.set`) waits for the Collection kind and a set that must be shared beyond a profile's audience.
- [ ] Components (fs-kernel-components, one component per value kind): analog clock and digital clock showing a time value in a zone; owner is the components lane, listed there.
- [ ] Alarm delivery through the notification module (sound, message, snooze); never the module itself.
- [ ] Time source: the shared Clock port of fs-types (one 'now'), so tests set the time.
- [ ] Zone basic in the sheet schema (the `zone` field is stored as text and NOT checked until then: the parse into the fs-types zone at the write is the card; an unknown zone is accepted today); settings value of a reference list (`clock.world`) needs the settings module's format (card there).
- [ ] The clock component (`fs-components-clock`, one crate, two looks `digits` and `analog` behind `ClockLook`, look = component setting `fs.clock.look`) and its optional `DayPart` input (the shared `fs_types::DayPart`, in fs-types 0.2.2; computed by `place.day-part` of fs-module-place from C10; the clock never computes it).
- [ ] The settings module checks the `clock.world` references with `sees` before profiles are shared (advisor card).
- [ ] Before the module is served (and before any tag): a kit row at the host proves that an unknown zone is refused at the write (the sheet field has the basic `timeZone` since 23.12.; whether the host validates it is not proven).

- [ ] fs-settings: a list-of-references setting kind (`clock.world`, the clocks a person sees); then declare it in `catalog/settings.toml` (today an empty list, the schema list has no reference kind). Card for the settings owner.
- [ ] The crate `fs-module-clock-window` builds only with a local patch file today (the compositor 0.1.0 crates and fs-core-object-text(-icu) 0.9.0 are not in the registry index yet; no `Cargo.lock` is committed); after the index has them: drop the patch, commit the lock, set `publish`, and the texts must not be read through a path outside the crate (`include_str!` of `../../../texts`) once the crate is packaged on its own (move the sources into the crate or pass them in).
- [ ] The release and check workflows were written for a data-only module: confirm with the tool owner that a Cargo workspace next to the sheet passes the commands gate and the package step (stop rule 3 concerns a `target/` folder in the sheet workspace) before the next push.
- [ ] The clock's `time-now` text takes its time and day as already formatted strings from the clock's own view (`set_instant`); the formatting through the person's language (date names) is a later row with the object-text date names.

