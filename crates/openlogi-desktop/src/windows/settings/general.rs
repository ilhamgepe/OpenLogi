//! General settings page.

use super::{
    AnyElement, App, AppState, BorrowAppContext, Entity, FluentBuilder, GestureSensitivity,
    IconName, IntoElement, ParentElement, SettingField, SettingGroup, SettingItem, SettingPage,
    Slider, SliderState, Styled, ThumbwheelSensitivity, div, h_flex, px, theme, v_flex,
};
use crate::ui::theme::Typography as _;

pub(super) fn general_page(
    sensitivity_slider: Entity<SliderState>,
    gesture_slider: Entity<SliderState>,
) -> SettingPage {
    let group = SettingGroup::new()
        .item(
            SettingItem::new(
                tr!("Thumb Wheel Sensitivity"),
                SettingField::render(move |_, _, cx| {
                    sensitivity_field(&sensitivity_slider, cx)
                }),
            )
            .description(tr!(
                "Scales the thumb wheel's horizontal scroll speed and how readily custom wheel actions trigger."
            )),
        )
        .item(gesture_sensitivity_item(gesture_slider))
        .item(
            SettingItem::new(
                tr!("Launch at login"),
                SettingField::switch(
                    |cx| {
                        cx.try_global::<AppState>()
                            .is_some_and(|s| s.app_settings().launch_at_login)
                    },
                    |enabled, cx| {
                        cx.update_global::<AppState, _>(move |s, _| {
                            s.set_launch_at_login(enabled);
                        });
                        cx.refresh_windows();
                    },
                ),
            )
            .description(if cfg!(target_os = "macos") {
                tr!("Automatically start OpenLogi when you log in to macOS.")
            } else {
                tr!("Automatically start OpenLogi when you log in.")
            }),
        );

    // The same `show_in_menu_bar` setting drives the macOS status item and
    // the Windows notification-area icon (the agent honors it on both; next
    // launch, see tray.rs / tray_windows.rs) — so both platforms get the
    // switch, with platform-fitting wording. Linux has no tray; no switch.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    let group = group.item(
        SettingItem::new(
            if cfg!(target_os = "macos") {
                tr!("Show in menu bar")
            } else {
                tr!("Show in the notification area")
            },
            SettingField::switch(
                |cx| {
                    cx.try_global::<AppState>()
                        .is_some_and(|s| s.app_settings().show_in_menu_bar)
                },
                |enabled, cx| {
                    cx.update_global::<AppState, _>(move |s, _| {
                        s.set_show_in_menu_bar(enabled);
                    });
                    cx.refresh_windows();
                },
            ),
        )
        .description(if cfg!(target_os = "macos") {
            tr!("Keep OpenLogi's icon in the menu bar. When off, it stays in the Dock instead.")
        } else {
            tr!(
                "Keep OpenLogi's icon in the taskbar notification area. Takes effect the next time the background agent starts."
            )
        }),
    );

    SettingPage::new(tr!("General"))
        .icon(IconName::Settings)
        .resettable(false)
        .group(group)
}

/// The gesture-sensitivity slider row for the General page. Split out so
/// [`general_page`] stays under the lint's line budget.
fn gesture_sensitivity_item(slider: Entity<SliderState>) -> SettingItem {
    SettingItem::new(
        tr!("Gesture Sensitivity"),
        SettingField::render(move |_, _, cx| gesture_field(&slider, cx)),
    )
    .description(tr!(
        "How far a held gesture button must travel before a swipe triggers. Higher commits swipes sooner; lower needs more travel."
    ))
}

fn sensitivity_field(slider: &Entity<SliderState>, cx: &mut App) -> AnyElement {
    let value = ThumbwheelSensitivity::from_rounded(slider.read(cx).value().start());
    slider_field(
        slider,
        value.to_string(),
        value == ThumbwheelSensitivity::DEFAULT,
        cx,
    )
}

fn gesture_field(slider: &Entity<SliderState>, cx: &mut App) -> AnyElement {
    let value = GestureSensitivity::from_rounded(slider.read(cx).value().start());
    slider_field(
        slider,
        value.to_string(),
        value == GestureSensitivity::DEFAULT,
        cx,
    )
}

/// Shared slider + value-label + "(Default)" layout for the two 1..=100
/// sensitivity sliders; each sensitivity type supplies its own value/default
/// facts.
fn slider_field(
    slider: &Entity<SliderState>,
    value: String,
    is_default: bool,
    cx: &mut App,
) -> AnyElement {
    let pal = theme::palette(cx);
    v_flex()
        .flex_shrink_0()
        .gap_1()
        .child(
            h_flex()
                .items_center()
                .gap_3()
                .child(div().w(px(180.)).child(Slider::new(slider)))
                .child(
                    div()
                        .w(px(72.))
                        .text_body()
                        .text_color(pal.text_muted)
                        .child(value),
                ),
        )
        .when(is_default, |this| {
            this.child(
                div()
                    .text_caption()
                    .text_color(pal.text_muted)
                    .whitespace_nowrap()
                    .child(format!("({})", rust_i18n::t!("Default"))),
            )
        })
        .into_any_element()
}
