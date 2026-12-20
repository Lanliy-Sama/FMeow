<jury_angle>0.60</jury_angle>//! Profiles view — port of `lib/views/profiles/profiles.dart`: a grid of
//! profile cards (`getProfilesColumns`, max 3, min item width 300) with the
//! selected card highlighted, subtitle `used / total` for subscriptions and
//! the type name otherwise.

use gpui::{div, px, App, AppContext, Entity, IntoElement, ParentElement, Render, Styled};

use crate::theme::{card_spacing, profiles_columns, view_mode};

/// One profile as the page renders it. Meow keeps profiles as config files
/// under the home dir, so identity is the file stem and `kind` maps
/// FMeow's `ProfileType` (url / file / custom → local).
pub struct ProfileItem {
    pub id: String,
    pub label: String,
    pub kind: ProfileKind,
    /// URL profiles only: `subscriptionInfo` usage in bytes.
    pub used: Option<u64>,
    pub total: Option<u64>,
    pub last_update: Option<String>,
    /// Active profile — the card shows the selection badge.
    pub selected: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ProfileKind {
    Url,
    Local,
    Custom,
}

impl ProfileKind {
    /// `_subtitle`'s fallback text.
    pub fn label(self) -> &'static str {
        match self {
            ProfileKind::Url => "远程",
            ProfileKind::Local => "本地",
            ProfileKind::Custom => "自定义",
        }
    }
}

/// `_subtitle`: `used / total` when a subscription reports usage.
pub fn subtitle(profile: &ProfileItem) -> String {
    match (profile.used, profile.total) {
        (Some(used), Some(total)) => {
            let (used_value, used_unit) = crate::meow::convert::traffic(used as f64);
            let (total_value, total_unit) = crate::meow::convert::traffic(total as f64);
            format!("{used_value} {used_unit} / {total_value} {total_unit}")
        }
        _ => profile.kind.label().to_string(),
    }
}

pub struct ProfilesView {
    pub profiles: Vec<ProfileItem>,
}

pub fn profiles_view(cx: &mut App) -> Entity<ProfilesView> {
    cx.new(|_| ProfilesView {
        profiles: Vec::new(),
    })
}

impl Render for ProfilesView {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        _cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let width: f32 = window.viewport_size().width.into();
        let spacing = card_spacing(view_mode(width));
        let columns = profiles_columns(width, spacing);
        div()
            .flex()
            .flex_wrap()
            .gap(px(spacing))
            .children(self.profiles.iter().map(|profile| {
                div()
                    .flex()
                    .flex_col()
                    .w(px((width - spacing * (columns as f32 - 1.0)) / columns as f32))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(div().child(profile.label.clone()))
                            .child(div().child(subtitle(profile))),
                    )
            }))
    }
}
