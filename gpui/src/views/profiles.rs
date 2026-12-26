//! Profiles — port of `lib/views/profiles/profiles.dart`: the cards of the
//! subscriptions, one to three across (`getProfilesColumns`), each with its
//! name, URL, what it provides and when it was last updated.

use gpui::{
    div, px, AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
};

use crate::app::{AddDialog, AppShell, Frame};
use crate::icons;
use crate::meow::snapshot::{Command, Subscription};
use crate::theme::{self, AppTextStyle, SurfaceLevel, Theme};
use crate::ui;


/// The bar's actions: refresh every subscription, and add one.
pub fn actions(shell: &AppShell, _frame: &Frame, cx: &mut Context<AppShell>) -> Vec<AnyElement> {
    let theme = shell.theme;
    let color = theme.text_secondary();
    let hover = theme.sidebar_hover();
    vec![
        ui::icon_button(
            "profiles-refresh",
            icons::REFRESH,
            color,
            hover,
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                view.send(Command::RefreshAll);
                cx.notify();
            },
        )
        .into_any_element(),
        ui::icon_button(
            "profiles-add",
            icons::ADD,
            color,
            hover,
            theme::BUTTON_BAR,
            cx,
            |view, cx| {
                view.dialog = Some(AddDialog::new(cx));
                cx.notify();
            },
        )
        .into_any_element(),
    ]
}

pub fn render(shell: &AppShell, frame: &Frame, cx: &mut Context<AppShell>) -> AnyElement {
    let theme = shell.theme;
    let spacing = theme::card_spacing(frame.mode);
    let columns = theme::profiles_columns(frame.width, spacing);
    let (margin, _) = theme::list_insets(frame.width);
    let width = ((frame.width - margin * 2.0 - spacing * (columns - 1) as f32) / columns as f32).max(0.0);
    let profiles = &shell.snapshot.subscriptions;
    let cards: Vec<AnyElement> = if profiles.is_empty() {
        vec![empty(&theme)]
    } else {
        profiles.iter().enumerate().map(|(index, profile)| card(profile, index, width, &theme, cx)).collect()
    };
    ui::scroll("profiles-scroll", &shell.scroll)
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap(px(spacing))
                .w_full()
                .pl(px(margin))
                .pr(px(margin))
                .pt(px(12.0))
                .pb(px(24.0))
                .children(cards),
        )
        .into_any_element()
}

/// `ProfileItem` — 128 tall: name and menu, URL, what it holds, when.
fn card(profile: &Subscription, index: usize, width: f32, theme: &Theme, cx: &mut Context<AppShell>) -> AnyElement {
    let secondary = theme.text_secondary();
    let hover = theme.ink_over(SurfaceLevel::Card.color(&theme.scheme));
    let name = profile.name.clone();
    let url = profile.url.clone();
    let title = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(div().flex_1().min_w(px(0.0)).child(ui::line(name.clone(), AppTextStyle::Headline, true, theme.text())))
        .child({
            let (name, url) = (name.clone(), url.clone());
            ui::icon_button(
                ("profile-edit", index),
                icons::EDIT,
                secondary,
                theme.sidebar_hover(),
                theme::BUTTON_COMPACT,
                cx,
                move |view, cx| {
                    view.dialog = Some(AddDialog::edit(cx, &name, &url));
                    cx.notify();
                },
            )
        })
        .child({
            let name = name.clone();
            ui::icon_button(
                ("profile-delete", index),
                icons::DELETE,
                secondary,
                theme.sidebar_hover(),
                theme::BUTTON_COMPACT,
                cx,
                move |view, cx| {
                    view.send(Command::RemoveSubscription(name.clone()));
                    cx.notify();
                },
            )
        })
        .child({
            let name = name.clone();
            ui::icon_button(
                ("profile-refresh", index),
                icons::REFRESH,
                secondary,
                theme.sidebar_hover(),
                theme::BUTTON_COMPACT,
                cx,
                move |view, cx| {
                    view.send(Command::RefreshSubscription(name.clone()));
                    cx.notify();
                },
            )
        });
    let counts = div()
        .flex()
        .flex_row()
        .gap(px(6.0))
        .child(tag(format!("{} 节点", profile.proxies), theme))
        .child(tag(format!("{} 策略组", profile.groups), theme))
        .child(tag(format!("{} 规则", profile.rules), theme));
    let updated = if profile.updated.is_empty() { "从未".to_string() } else { profile.updated.clone() };
    div()
        .flex_none()
        .w(px(width))
        .h(px(128.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .p(px(16.0))
        .rounded(px(theme::corner::MD))
        .bg(theme.card())
        .border_1()
        .border_color(theme.outline_variant())
        .hover(move |style| style.bg(hover))
        .child(title)
        .child(ui::line(profile.url.clone(), AppTextStyle::Caption1, false, secondary))
        .child(counts)
        .child(ui::spacer())
        .child(ui::line(format!("更新于 {updated}"), AppTextStyle::Caption1, false, secondary))
        .into_any_element()
}

/// A small pill of a count.
fn tag(label: String, theme: &Theme) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(20.0))
        .px(px(8.0))
        .rounded(px(6.0))
        .bg(theme.block())
        .child(ui::text(label, AppTextStyle::Caption1, false, theme.text_secondary()))
}

/// What shows with no profile yet.
fn empty(theme: &Theme) -> AnyElement {
    let secondary = theme.text_secondary();
    div()
        .flex()
        .w_full()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .pt(px(64.0))
        .child(icons::icon(icons::PROFILES, 40.0, secondary))
        .child(ui::text("暂无配置".to_string(), AppTextStyle::Headline, true, theme.text()))
        .child(ui::text("在配置目录添加订阅后显示".to_string(), AppTextStyle::Caption1, false, secondary))
        .into_any_element()
}
