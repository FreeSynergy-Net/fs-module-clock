# Changelog

Version = tag.

## 0.1.0

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the module's data: the sheet `commands.toml` (kind WorldClock: label and zone), its generated catalog, the settings keys `clock.world` (the clocks a person sees, an ordered list of references in the settings profile) and `clock.look` (digits or analog), and the English words. The crate `fs-clock-catalog` only carries this data. Honest limits: the zone is a text parsed into the zone type at the write until the sheet schema has a zone basic; a shared clock set (ClockSet) waits for the Collection kind; alarm, timer and stopwatch are not built.
