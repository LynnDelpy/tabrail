//! agents/select/keys.rs: one key of the agents panel (select.rs hands them in one at a time): what it moves and the commands it asks of tmux, so the panel's keys are a unit test's.
use super::{Entry, Select};
use crate::input::{go, keys::Key};
use std::time::Instant;

impl Select {
    /// One key at `now`, on the rows as last drawn: the selection and the keyboard it moves, and the commands for tmux it asks (a tab shown, a review). A key typed behind a move
    /// that is pending is for no row: the keyboard is on its way elsewhere (`→ r` must not review here).
    pub(super) fn key(&mut self, key: Key, rows: &[Entry], pane: &str, now: Instant) -> Vec<String> {
        let key = match go::route(key, self.at, rows.len()) {
            Ok(key) if self.toward.is_some() && behind_a_move(&key) => return Vec::new(),
            Ok(key) => key,
            Err(dir) => {
                self.toward.get_or_insert(dir); // the first one stands; the panel's loop asks tmux (go.rs)
                return Vec::new();
            }
        };
        match key {
            Key::In => self.has = true,
            Key::Out => self.has = false,
            Key::Esc => {} // the panel's own (grown.rs)
            Key::Up => self.pick(rows, self.at.saturating_sub(1)),
            Key::Down => self.pick(rows, self.at + 1),
            Key::Enter => return self.go(rows, self.at),
            Key::Char('r') => return self.review(rows, pane, now),
            Key::Left | Key::Right | Key::ArrowUp | Key::ArrowDown | Key::Char(_) => {} // routed above, and no other letter is ours
        }
        Vec::new()
    }
}

/// The keys that act on this panel's rows, which a key typed behind a move must not do.
fn behind_a_move(key: &Key) -> bool {
    matches!(key, Key::Up | Key::Down | Key::Enter | Key::Char('r'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn entry(window: &str, pane: &str, review: &str) -> Entry {
        Entry { window: window.into(), pane: pane.into(), class: crate::look::class::Class::Idle, state: String::new(), kind: "dim", group: String::new(), topic: String::new(), note: String::new(), review: review.into() }
    }

    /// Two rows: `@1` marked (its chat `%7`, a one-pane tab: no jump pane) and `@2` with no mark and a jump pane `%9`.
    fn rows() -> Vec<Entry> {
        vec![entry("@1", "", "%7"), entry("@2", "%9", "")]
    }

    fn on(select: &mut Select, keys: &[Key], now: Instant) -> Vec<String> {
        keys.iter().flat_map(|k| select.key(*k, &rows(), "%12", now)).collect()
    }

    #[test]
    fn the_keys_that_act_on_a_row_wait_for_a_move_and_the_others_do_not() {
        assert!([Key::Up, Key::Down, Key::Enter, Key::Char('r')].iter().all(behind_a_move));
        assert!(![Key::In, Key::Out, Key::Esc, Key::Char('x'), Key::Char('R')].iter().any(behind_a_move));
    }

    #[test]
    fn r_on_a_marked_row_asks_for_the_review_and_on_a_row_with_none_asks_nothing() {
        let (mut s, now) = (Select::new(true), Instant::now());
        s.pick(&rows(), 0);
        assert_eq!(on(&mut s, &[Key::Char('r')], now), ["run-shell -b -t %12 \"#{@tabrail_dir}/tabrail-gate review '%7' '' '#{window_id}'\""]);
        s.pick(&rows(), 1);
        assert!(on(&mut s, &[Key::Char('r'), Key::Char('R'), Key::Char('x')], now + Duration::from_secs(5)).is_empty());
    }

    #[test]
    fn a_second_r_within_a_second_is_dropped_and_one_after_it_is_asked() {
        let (mut s, now) = (Select::new(true), Instant::now());
        s.pick(&rows(), 0);
        let asked: Vec<usize> = [0, 200, 900, 999, 1000, 1500, 2100].iter().map(|ms| on(&mut s, &[Key::Char('r')], now + Duration::from_millis(*ms)).len()).collect();
        assert_eq!(asked, [1, 0, 0, 0, 1, 0, 1], "a held key asks once a second");
    }

    #[test]
    fn a_key_typed_behind_a_move_is_not_for_the_row_and_the_first_move_stands() {
        let (mut s, now) = (Select::new(true), Instant::now());
        s.pick(&rows(), 0);
        assert!(on(&mut s, &[Key::Right, Key::Char('r'), Key::Enter, Key::Down, Key::Left], now).is_empty());
        assert_eq!((s.toward, s.at), (Some(go::Dir::Right), 0), "the first move stands, Down did not move the selection");
        assert!(on(&mut s, &[Key::Char('x'), Key::In], now).is_empty() && s.has);
    }

    #[test]
    fn enter_shows_the_tab_and_gives_the_keyboard_to_its_claude_where_it_has_a_jump_pane() {
        let (mut s, now) = (Select::new(true), Instant::now());
        assert_eq!(on(&mut s, &[Key::Enter], now), ["select-window -t @1"]);
        assert_eq!(on(&mut s, &[Key::Down, Key::Enter], now), ["select-window -t @2", "select-pane -Z -t %9"]);
    }

    #[test]
    fn a_pane_of_the_panel_or_a_chat_that_is_not_one_asks_nothing() {
        let (mut s, now) = (Select::new(true), Instant::now());
        s.pick(&rows(), 0);
        assert!(s.key(Key::Char('r'), &rows(), "%12;x", now).is_empty() && s.key(Key::Char('r'), &[entry("@1", "", "%7 -t %2")], "%12", now).is_empty());
    }
}
