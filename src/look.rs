//! How a Claude chat looks: its class and the mark that says it (class.rs), the text of its line in the agents block (text.rs), and the settings keys that pick the mark's form and show
//! the block. The status text of a row (status.rs) is not touched; the agents panel draws the mark in front of its row, the sidebar's block (draw/block.rs) in front of its entry.
pub(crate) mod class;
pub(crate) mod text;

use crate::settings::file::File;

/// The settings file's key of the `Status marks` row (settings/rows.rs): `dots` or `shapes`.
pub const KEY: &str = "marks";

/// The key of the `Agents list` row (settings/rows.rs): `on` unless the file says `off`.
pub const AGENTS: &str = "agents";

/// The environment variable that hides the agents block whatever the file says, as `TABRAIL_SETTINGS` moves the file for a test: `test/tabrail-test-lib` sets it to `off` (the block
/// would list a Claude tab a second time in every sidebar a test reads), and a test of the block or a perf run with the block on unsets it. Only the text `off` does anything.
pub const FORCE: &str = "TABRAIL_AGENTS";

/// Whether the agents block shows at the top of the sidebar: on where the line is missing or reads anything but `off`, as the page reads a feature, unless `force` (`FORCE`'s value) is `off`.
pub fn agents(file: &File, force: Option<&str>) -> bool {
    force != Some("off") && file.get(AGENTS) != Some("off")
}

/// Whether the file asks for a glyph of its own per class: the value `shapes`, as the settings page reads it; any other text, or none, is the dots.
pub fn shapes(file: &File) -> bool {
    file.get(KEY) == Some("shapes")
}
