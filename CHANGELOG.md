# Changelog

Version = tag.

## 0.1.0

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the module's data: the sheet `commands.toml` (kind WorldClock: label and zone), no module settings yet (`catalog/settings.toml` is an empty list: fs-settings has no list-of-references kind, so `clock.world` waits for a card there; the look, digits or analog, is a setting of the clock component), and the English and German words (German by helper translation, to be proofread). Module data mode: no Cargo, no crate, no committed generated catalog (`commands.json` is generated at package time); `metainfo.xml` carries the version. Honest limits: the zone is stored as text and is NOT checked yet (the parse into the zone type at the write is a card, together with a zone basic in the sheet schema); a shared clock set (ClockSet) waits for the Collection kind; alarm, timer and stopwatch are not built. The module must not be served before the zone is checked at the write. **Visibility:** the list of clocks is per person and read OWNER ONLY (the sheet has no `sees` key; fail closed); every kind carries `ai_access = "no"` (host 0.3.0 enforces it; the package needs host 0.3.0 or newer).
