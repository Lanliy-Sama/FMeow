//! Logs view — port of `lib/views/logs.dart`: a striped table on desktop
//! (time / level / source / content) and stacked lines on mobile, level
//! chips tinted by `RecordTone`, capped by `maxLogsLength` with the paused
//! cap doubling, matching the Flutter page's behavior.

use gpui::{div, px, App, AppContext, Entity, IntoElement, ParentElement, Render, Styled};

use crate::meow::models::LogFrame;
use crate::theme::{LOG_CELL_INSET, LOG_COLUMN_WIDTHS, LOG_ROW_HEIGHT, LOG_TABLE_CORNER, MAX_LOGS};

/// `_LogStatus` facets: all / error / warning / info / debug.
pub const LOG_LEVELS: [&str; 5] = ["all", "error", "warning", "info", "debug"];

/// `RecordTone` — level → chip tone; `silent` renders neutral like info.
pub fn tone_of(level: &str) -> Tone {
    match level {
        "warning" => Tone::Warning,
        "error" => Tone::Error,
        _ => Tone::Neutral,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Neutral,
    Warning,
    Error,
}

/// `_timeOf` — the Flutter page strips the date when the payload carries
/// `… YYYY-MM-DD HH:MM:SS`; meow payloads are plain messages, so the time
/// column shows the frame's own text when it looks like a timestamp.
pub fn time_of(payload: &str) -> &str {
    match payload.rfind(' ') {
        Some(space) if payload.len() - space == 9 => &payload[space + 1..],
        _ => payload,
    }
}

pub struct LogsView {
    /// Active facet from `LOG_LEVELS`; `all` holds every frame.
    pub status: &'static str,
    /// Frozen when the user scrolls up (auto-scroll-to-end off) or opens the
    /// detail sheet; frames received while paused may fill twice the cap.
    pub paused: bool,
    pub logs: Vec<LogFrame>,
}

pub fn logs_view(cx: &mut App) -> Entity<LogsView> {
    cx.new(|_| LogsView {
        status: "all",
        paused: false,
        logs: Vec::new(),
    })
}

impl LogsView {
    /// One `WS /logs` frame. The paused cap doubles (`pausedMaxLogsLength`),
    /// then a resume trims the head back to `maxLogsLength` — mirrored here
    /// by capping on push and trimming on resume.
    pub fn push(&mut self, frame: LogFrame) {
        let cap = if self.paused { MAX_LOGS * 2 } else { MAX_LOGS };
        if self.logs.len() == cap {
            self.logs.remove(0);
        }
        self.logs.push(frame);
    }

    /// Resume with the retained head trimmed — `retainTrimmedHead`.
    pub fn resume(&mut self) {
        self.paused = false;
        let excess = self.logs.len().saturating_sub(MAX_LOGS);
        self.logs.drain(..excess);
    }

    /// The facet filter, `_LogStatus.holds`.
    pub fn holds(&self, frame: &LogFrame) -> bool {
        self.status == "all" || frame.level == self.status
    }

    fn visible(&self) -> impl Iterator<Item = &LogFrame> + '_ {
        self.logs.iter().filter(|frame| self.holds(frame))
    }
}

/// Desktop table row — the four cells in `LOG_COLUMN_WIDTHS` order.
pub fn row_cells(frame: &LogFrame) -> Vec<String> {
    vec![
        time_of(&frame.payload).to_string(),
        frame.level.clone(),
        String::new(), // source: meow log frames carry no route payload
        frame.payload.clone(),
    ]
}

impl Render for LogsView {
    fn render(&mut self, _window: &mut gpui::Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let (w_time, w_level, w_source) = LOG_COLUMN_WIDTHS;
        let widths = [w_time, w_level, w_source];
        div()
            .flex()
            .flex_col()
            .size_full()
            // Table header, `_LogTableHeader` — raised surface, corner 12.
            .child(
                div()
                    .flex()
                    .flex_row()
                    .rounded(px(LOG_TABLE_CORNER))
                    .h(px(LOG_ROW_HEIGHT))
                    .bg(gpui::black().opacity(0.04))
                    .children(
                        ["时间", "级别", "来源", "内容"]
                            .iter()
                            .enumerate()
                            .map(|(index, label)| {
                                let w = widths.get(index).copied();
                                match w {
                                    Some(w) => div()
                                        .px(px(LOG_CELL_INSET))
                                        .w(px(w))
                                        .flex_none()
                                        .child(*label),
                                    None => div().px(px(LOG_CELL_INSET)).flex_1().child(*label),
                                }
                            }),
                    ),
            )
            .children(self.visible().enumerate().map(|(row_index, frame)| {
                div()
                    .flex()
                    .flex_row()
                    .h(px(LOG_ROW_HEIGHT))
                    .when(row_index % 2 == 1, |row| {
                        row.bg(gpui::black().opacity(0.03))
                    })
                    .children(row_cells(frame).into_iter().enumerate().map(|(index, cell)| {
                        let w = widths.get(index).copied();
                        match w {
                            Some(w) => {
                                div().px(px(LOG_CELL_INSET)).w(px(w)).flex_none().child(cell)
                            }
                            None => div().px(px(LOG_CELL_INSET)).flex_1().child(cell),
                        }
                    }))
            }))
    }
}

trait WhenExt {
    fn when(self, condition: bool, then: impl FnOnce(Self) -> Self) -> Self
    where
        Self: Sized,
    {
        if condition {
            then(self)
        } else {
            self
        }
    }
}

impl<E> WhenExt for E {}
