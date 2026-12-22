//! `fs-clock-catalog`: the module fs-module-clock. Today the crate carries the module's data: the catalog of the sheet
//! (`commands.toml` -> `catalog/commands.json`, byte-equal copy in `data/`) and the settings keys (`data/settings.toml`). The kind `WorldClock` is
//! served by the object host from the catalog; the clock component lives in fs-kernel-components, the program fs-clock holds forms only.
//!
//! Pattern: Facade - this file only holds the data text; every rule of the kind is data in the sheet.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

/// The generated catalog of the module (JSON text): a byte-equal copy of `catalog/commands.json`, so the crate can be packaged.
pub const CATALOG: &str = include_str!("../data/commands.json");

/// The settings keys of the module (TOML text): `clock.world` (the look of the clock is a setting of the clock component, not of the module).
pub const SETTINGS: &str = include_str!("../data/settings.toml");
