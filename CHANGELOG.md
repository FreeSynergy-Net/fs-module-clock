# Changelog

Version = tag.

## 0.1.0

- Window (written with AI help, Claude Sonnet 5.5): the crate `crates/fs-module-clock-window` (not published yet) holds `LanguageClockViews`, the compositor's `Views` port answered from the person's language object (`LanguageWindow` + `Follower`): one language change shows in the next draw, the shown time stays, a window that heard nothing or lost its owner shows English. The words `clock.title` and `clock.date` are in `texts/en.mf2` and `texts/de.mf2` (the crate reads those files). Rows w1-w5 in the crate's tests. The module is no longer data-only: it carries a workspace next to the sheet.

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the sheet carries `host = ">= 0.4"` and the rights rule `rights = "owner-only"` (the host refuses a sheet with none); the module's data: the sheet `commands.toml` (kind WorldClock: label and zone), no module settings yet (`catalog/settings.toml` is an empty list: fs-settings has no list-of-references kind, so `clock.world` waits for a card there; the look, digits or analog, is a setting of the clock component), and the English and German words (German by helper translation, to be proofread). Module data mode: no Cargo, no crate, no committed generated catalog (`commands.json` is generated at package time); `metainfo.xml` carries the version. Honest limits: the field `zone` has the sheet basic `timeZone` (an IANA name); that the host refuses an unknown zone at the write is NOT proven by a kit row yet (card at the host); a shared clock set (ClockSet) waits for the Collection kind; alarm, timer and stopwatch are not built. The module must not be served before the host's check of the zone at the write is proven. **Visibility:** the list of clocks is per person and read OWNER ONLY (the sheet has no `sees` key; fail closed); every kind carries `ai_access = "no"` (host 0.3.0 enforces it; the package needs host 0.3.0 or newer).
