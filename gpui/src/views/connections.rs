//! Connections view — port of `lib/views/connection/` (the requests table).
//! Column caps and the pause behavior keep the Flutter constants; data comes
//! from `MeowState::connections` fed by `WS /connections`.

use gpui::{div, App, AppContext, Entity, IntoElement, ParentElement, Render, Styled};

use crate::meow::models::Connection;
use crate::theme::MAX_REQUESTS;

/// The table's columns, in the order the Flutter table shows them.
pub const COLUMNS: [&str; 7] = [
    "Host",
    "Rule",
    "Chains",
    "Download",
    "Upload",
    "Network",
    "Time",
];

/// `Connection` rendered to the row the requests page shows. Bytes format
/// through the shared `traffic` helper so the units match the dashboard.
pub fn row_cells(connection: &Connection) -> Vec<String> {
    let (down_value, down_unit) = crate::meow::convert::traffic(connection.download as f64);
    let (up_value, up_unit) = crate::meow::convert::traffic(connection.upload as f64);
    vec![
        if connection.metadata.host.is_empty() {
            connection.metadata.destination_ip.clone()
        } else {
            connection.metadata.host.clone()
        },
        connection.rule.clone().unwrap_or_default(),
        connection.chains.join(" → "),
        format!("{down_value} {down_unit}"),
        format!("{up_value} {up_unit}"),
        connection.metadata.network.clone(),
        connection.start.clone(),
    ]
}

pub struct ConnectionsView {
    /// Frozen while the detail sheet is open or the user paused the stream;
    /// frames received while paused are dropped, not queued.
    pub paused: bool,
    pub rows: Vec<Connection>,
}

pub fn connections_view(cx: &mut App) -> Entity<ConnectionsView> {
    cx.new(|_| ConnectionsView {
        paused: false,
        rows: Vec::new(),
    })
}

impl ConnectionsView {
    /// One `WS /connections` frame: replace the table, capping at
    /// `maxRequestsLength` (2000).
    pub fn apply(&mut self, frame: crate::meow::models::ConnectionsFrame) {
        let mut rows = frame.connections.unwrap_or_default();
        if rows.len() > MAX_REQUESTS {
            rows.truncate(MAX_REQUESTS);
        }
        self.rows = rows;
    }
}

impl Render for ConnectionsView {
    fn render(&mut self, _window: &mut gpui::Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .children(COLUMNS.map(|column| div().child(column))),
            )
            .children(
                self.rows
                    .iter()
                    .map(|connection| div().flex().flex_row().children(row_cells(connection))),
            )
    }
}
