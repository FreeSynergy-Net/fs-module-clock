# Changelog

Version = tag.

## 0.1.0

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the module's data: the sheet `commands.toml` (kind WorldClock: label and zone), its generated catalog, the settings keys `clock.world` (the clocks a person sees, an ordered list of references in the settings profile) (the look, digits or analog, is a setting of the clock component), and the English words. The crate `fs-clock-catalog` only carries this data. Honest limits: the zone is stored as text and is NOT checked yet (the parse into the zone type at the write is a card, together with a zone basic in the sheet schema); a shared clock set (ClockSet) waits for the Collection kind; alarm, timer and stopwatch are not built. The module must not be served before the zone is checked at the write.
