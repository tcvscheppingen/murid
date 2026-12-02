use ratatui::{
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Gauge},
};

use std::collections::VecDeque;

pub const MUTED: Color = Color::DarkGray;
pub const ACCENT: Color = Color::Cyan;
pub const HISTORY_LEN: usize = 120;

pub fn panel(title: &str) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(MUTED)
        .title(Line::from(format!(" {title} ").fg(ACCENT).bold()))
}

pub fn level_color(percent: f64) -> Color {
    if percent < 50.0 {
        Color::Green
    } else if percent < 80.0 {
        Color::Yellow
    } else {
        Color::Red
    }
}

pub fn percent(used: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        used as f64 / total as f64 * 100.0
    }
}

pub fn usage_gauge(name: &str, used: u64, total: u64) -> Gauge<'static> {
    let pct = percent(used, total);

    Gauge::default()
        .ratio(pct / 100.0)
        .label(format!(
            "{name} {:.1} / {:.1} GB ({pct:.0}%)",
            gb(used),
            gb(total)
        ))
        .gauge_style(Style::new().fg(level_color(pct)).bg(Color::Black))
        .use_unicode(true)
}

pub fn gb(bytes: u64) -> f64 {
    bytes as f64 / 1024.0 / 1024.0 / 1024.0
}

pub fn push_history(history: &mut VecDeque<f64>, value: f64) {
    history.push_back(value);

    if history.len() > HISTORY_LEN {
        // Remove first item after 120 ticks (1 minute).
        history.pop_front();
    }
}

pub fn to_points(history: &VecDeque<f64>) -> Vec<(f64, f64)> {
    let offset = HISTORY_LEN - history.len();

    history
        .iter()
        .enumerate()
        .map(|(i, value)| ((offset + i) as f64, *value))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_color_thresholds() {
        assert_eq!(level_color(0.0), Color::Green);
        assert_eq!(level_color(49.9), Color::Green);
        assert_eq!(level_color(50.0), Color::Yellow);
        assert_eq!(level_color(79.9), Color::Yellow);
        assert_eq!(level_color(80.0), Color::Red);
        assert_eq!(level_color(100.0), Color::Red);
    }

    #[test]
    fn percent_computes_ratio() {
        assert_eq!(percent(0, 100), 0.0);
        assert_eq!(percent(50, 100), 50.0);
        assert_eq!(percent(100, 100), 100.0);
        assert_eq!(percent(1, 4), 25.0);
    }

    #[test]
    fn percent_handles_zero_total() {
        assert_eq!(percent(0, 0), 0.0);
        assert_eq!(percent(42, 0), 0.0);
    }

    #[test]
    fn gb_converts_bytes() {
        assert_eq!(gb(0), 0.0);
        assert_eq!(gb(1024 * 1024 * 1024), 1.0);
        assert_eq!(gb(512 * 1024 * 1024), 0.5);
    }

    #[test]
    fn push_history_appends() {
        let mut history = VecDeque::new();
        push_history(&mut history, 1.0);
        push_history(&mut history, 2.0);
        assert_eq!(history, VecDeque::from([1.0, 2.0]));
    }

    #[test]
    fn push_history_caps_length() {
        let mut history = VecDeque::new();
        for i in 0..HISTORY_LEN + 5 {
            push_history(&mut history, i as f64);
        }
        assert_eq!(history.len(), HISTORY_LEN);
        assert_eq!(history.front(), Some(&5.0));
        assert_eq!(history.back(), Some(&((HISTORY_LEN + 4) as f64)));
    }

    #[test]
    fn to_points_right_aligns_partial_history() {
        let history = VecDeque::from([10.0, 20.0]);
        let points = to_points(&history);
        assert_eq!(
            points,
            vec![
                ((HISTORY_LEN - 2) as f64, 10.0),
                ((HISTORY_LEN - 1) as f64, 20.0),
            ]
        );
    }

    #[test]
    fn to_points_full_history_starts_at_zero() {
        let history: VecDeque<f64> = (0..HISTORY_LEN).map(|i| i as f64).collect();
        let points = to_points(&history);
        assert_eq!(points.len(), HISTORY_LEN);
        assert_eq!(points[0], (0.0, 0.0));
        assert_eq!(
            points[HISTORY_LEN - 1],
            ((HISTORY_LEN - 1) as f64, (HISTORY_LEN - 1) as f64)
        );
    }

    #[test]
    fn to_points_empty_history() {
        assert!(to_points(&VecDeque::new()).is_empty());
    }
}
