//! The CI panel's times (screen.rs): how long a run has run, how old the data is.

/// `3m12s`, `45s`, `1h02m`: the time a run has run.
pub fn elapsed(s: i64) -> String {
    let s = s.max(0);
    match s {
        0..=59 => format!("{s}s"),
        60..=3599 => format!("{}m{:02}s", s / 60, s % 60),
        _ => format!("{}h{:02}m", s / 3600, s % 3600 / 60),
    }
}

/// `45s`, `2m`, `3h`: how old data is.
pub fn ago(s: i64) -> String {
    match s.max(0) {
        s @ 0..=59 => format!("{s}s"),
        s @ 60..=3599 => format!("{}m", s / 60),
        s @ 3600..=86399 => format!("{}h", s / 3600),
        s => format!("{}d", s / 86400),
    }
}

#[cfg(test)]
mod tests;
