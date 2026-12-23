//! The open run's legend (screen.rs): one dim row above the URL row naming the keys that act, `l log` (`l stages` in the log's view),
//! `c stop` while the run runs or waits, `r restart` when it is over, `← back`, joined by two blanks. As `select/act/plan.rs` decides
//! what `r` and `c` do (the run as the list last had it, `gone` or not, a command and a URL the command is given), so nothing is named
//! that would only say why it does nothing; with no `@tabrail_ci_ctl` there is `← back` alone. It is the first row to give way.
use super::screen::row;
use super::{url_ok, Open};

/// The panel's `height` as (rows for the stages or the log, whether the legend has its row): a panel of four rows or fewer has the
/// run's line, its body and the URL row only.
pub fn body(height: usize) -> (usize, bool) {
    let legend = height >= 5;
    (height.saturating_sub(2 + usize::from(legend)), legend)
}

fn keys(o: &Open) -> String {
    let mut keys = Vec::new();
    if o.has_cmd() {
        keys.push(if o.log { "l stages" } else { "l log" });
        if url_ok(&o.run.url) {
            keys.push(if o.run.state.live() { "c stop" } else { "r restart" });
        }
    }
    keys.push("← back");
    keys.join("  ")
}

/// The legend's row, cut to `width` like every row; none where there is no column.
pub fn legend(o: &Open, width: usize) -> Option<String> {
    (width > 0).then(|| row(width, "dim", &format!("  {}", keys(o))))
}

#[cfg(test)]
mod tests;
