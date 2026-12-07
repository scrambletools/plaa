//! A call's window: who the call is with, how it stands, and what can be
//! done about it, as plaa-avb says it stands. Once answered, the other
//! side's camera fills it, or its name while that camera is off, this
//! side's own shows small and mirrored in a corner it can be dragged to,
//! and Mute, Camera and Hang up float at the bottom. What keeps the
//! call's sound from this computer's microphone or speakers shows at the
//! top.

use iced::widget::{container, mouse_area, stack};
use iced::{Center, Element, Fill, Size, Theme, border, mouse};
use plaa_avb::{Call, Ended, Phase};
use plaa_media::edit::Transform;
use scramble_ui::component;
use scramble_ui::{Icon, Scheme, Type, button, column, icon, row, style};

use crate::app::call::{CallAction, CallMedia, Corner, Pictures, Shown};
use crate::video::Zoom;

/// This side's own picture: this share of the window's width, within
/// these bounds, sixteen by nine.
const OWN_SHARE: f32 = 0.25;
const OWN_WIDTH: (f32, f32) = (120.0, 320.0);

/// The window's body for `call`, its pictures in `media`, this side
/// muted or its camera off as `(muted, camera_off)`, saying `notices` of
/// its sound, in a window `size` big, with a close button where the
/// window manager draws none.
pub fn view<'a>(
    call: Option<&Call>,
    media: &'a CallMedia,
    (muted, camera_off): (bool, bool),
    notices: Vec<String>,
    size: Size,
    close_button: bool,
) -> Element<'a, CallAction> {
    let in_call = call.is_some_and(|call| call.phase == Phase::InCall);
    let body = if in_call {
        in_call_view(call, media, (muted, camera_off), size)
    } else {
        status_view(call, false)
    };
    let body = match notices_view(notices) {
        Some(notices) => stack![body, notices].into(),
        None => body,
    };
    if close_button {
        stack![
            body,
            container(component::tool(
                Icon::Close,
                crate::fl!("common-close"),
                Some(CallAction::Close),
            ))
            .align_right(Fill)
            .padding(8)
        ]
        .into()
    } else {
        body
    }
}

/// The call under way: the other side's camera, or its name where it
/// sends none or its pictures stopped, this side's own picture, and the
/// buttons.
fn in_call_view<'a>(
    call: Option<&Call>,
    media: &'a CallMedia,
    (muted, camera_off): (bool, bool),
    size: Size,
) -> Element<'a, CallAction> {
    let quiet = call.is_some_and(|call| call.quiet);
    let other: Element<'a, CallAction> = match &media.remote {
        // Unheard, the other side may be gone: said so, not its last
        // picture or a camera gone off.
        _ if quiet => status_view(call, false),
        Some(shown) => match shown.pictures() {
            Pictures::Coming => container(picture(shown, false))
                .width(Fill)
                .height(Fill)
                .style(|_theme: &Theme| container::Style {
                    background: Some(iced::Color::BLACK.into()),
                    ..container::Style::default()
                })
                .into(),
            // Its camera went off: its name, not its last picture.
            Pictures::Stopped => status_view(call, true),
            Pictures::Awaited => status_view(call, false),
        },
        None => status_view(call, false),
    };
    let own: Element<'a, CallAction> = match &media.own {
        Some(shown) => {
            let width = (size.width * OWN_SHARE).clamp(OWN_WIDTH.0, OWN_WIDTH.1);
            let framed = container(picture(shown, true))
                .width(width)
                .height(width * 9.0 / 16.0)
                .style(|theme: &Theme| container::Style {
                    background: Some(iced::Color::BLACK.into()),
                    border: border::rounded(12)
                        .width(2)
                        .color(Scheme::of(theme).outline_variant),
                    ..container::Style::default()
                });
            let grabbed = mouse_area(framed)
                .on_press(CallAction::DragStart)
                .interaction(mouse::Interaction::Grab);
            let placed = container(grabbed).width(Fill).height(Fill).padding(16);
            let placed = match media.corner {
                Corner::TopLeft => placed.align_left(Fill).align_top(Fill),
                Corner::TopRight => placed.align_right(Fill).align_top(Fill),
                Corner::BottomLeft => placed.align_left(Fill).align_bottom(Fill),
                // Above the buttons.
                Corner::BottomRight => {
                    placed
                        .align_right(Fill)
                        .align_bottom(Fill)
                        .padding(iced::Padding {
                            bottom: 96.0,
                            ..iced::Padding::new(16.0)
                        })
                }
            };
            placed.into()
        }
        None => container(iced::widget::space()).into(),
    };
    let (mute_icon, mute_label) = if muted {
        (Icon::MicOff, crate::fl!("action-unmute"))
    } else {
        (Icon::Mic, crate::fl!("action-mute"))
    };
    let camera_icon = if camera_off {
        Icon::VideocamOff
    } else {
        Icon::Videocam
    };
    let buttons = container(
        row![
            component::toggle_tool(mute_icon, mute_label, muted, CallAction::ToggleMute),
            component::toggle_tool(
                camera_icon,
                crate::fl!("call-camera"),
                camera_off,
                CallAction::ToggleCamera
            ),
            scramble_ui::with_icon(
                button::Kind::Filled,
                Icon::Close,
                crate::fl!("call-hang-up")
            )
            .size(button::Size::Medium)
            .on_press(CallAction::Leave),
        ]
        .spacing(8)
        .align_y(Center),
    )
    .padding([8, 12])
    .style(|theme: &Theme| container::Style {
        background: Some(Scheme::of(theme).surface_container.into()),
        border: border::rounded(32),
        ..container::Style::default()
    });
    let buttons = container(buttons)
        .width(Fill)
        .height(Fill)
        .align_x(Center)
        .align_bottom(Fill)
        .padding(16);
    mouse_area(stack![other, own, buttons])
        .on_move(CallAction::DragMove)
        .on_release(CallAction::DragEnd)
        .into()
}

/// What keeps the call's sound from this computer's devices, at the top
/// of the window, over whatever shows: none where nothing does.
fn notices_view<'a>(notices: Vec<String>) -> Option<Element<'a, CallAction>> {
    if notices.is_empty() {
        return None;
    }
    let lines = notices
        .into_iter()
        .fold(column![].spacing(4), |lines, notice| {
            lines.push(scramble_ui::styled(notice, Type::BodyMedium).style(style::error_text))
        });
    let band = container(lines)
        .padding([8, 16])
        .max_width(640)
        .style(|theme: &Theme| container::Style {
            background: Some(Scheme::of(theme).surface_container.into()),
            border: border::rounded(16),
            ..container::Style::default()
        });
    Some(
        container(band)
            .width(Fill)
            .align_x(Center)
            .padding(16)
            .into(),
    )
}

/// One of the call's pictures, mirrored for this side's own.
fn picture(shown: &Shown, mirrored: bool) -> Element<'_, CallAction> {
    crate::video::view(
        &shown.player,
        shown.surface,
        (Transform { turns: 0, mirrored }, Zoom::default()),
        shown.activity.clone(),
        false,
        CallAction::Nothing,
        |_| CallAction::Nothing,
    )
}

/// The call as it rings, as it waits for the other side's camera or
/// that camera is off, `camera_off`, as the other side goes unheard, or
/// as it ended: the name, how it stands, and what can be done.
fn status_view<'a>(call: Option<&Call>, camera_off: bool) -> Element<'a, CallAction> {
    let name = call.map(|call| call.name.clone()).unwrap_or_default();
    let phase = call.map(|call| call.phase);
    let quiet = call.is_some_and(|call| call.quiet);
    let status = match phase {
        Some(Phase::Calling) => crate::fl!("call-calling"),
        Some(Phase::Ringing) => crate::fl!("call-ringing"),
        Some(Phase::Incoming) => crate::fl!("call-incoming"),
        Some(Phase::InCall) if quiet => crate::fl!("call-interrupted"),
        Some(Phase::InCall) if camera_off => crate::fl!("call-camera-off"),
        Some(Phase::InCall) => crate::fl!("call-in-call"),
        Some(Phase::Ended(why)) => ended(why),
        None => crate::fl!("call-ended"),
    };
    let action = |kind, glyph, label: String, action| -> Element<'a, CallAction> {
        scramble_ui::with_icon(kind, glyph, label)
            .size(button::Size::Medium)
            .on_press(action)
            .into()
    };
    let actions: Vec<Element<'a, CallAction>> = match phase {
        Some(Phase::Incoming) => vec![
            action(
                button::Kind::Tonal,
                Icon::Close,
                crate::fl!("call-decline"),
                CallAction::Decline,
            ),
            action(
                button::Kind::Filled,
                Icon::Check,
                crate::fl!("call-accept"),
                CallAction::Accept,
            ),
        ],
        Some(Phase::Calling | Phase::Ringing) => vec![action(
            button::Kind::Tonal,
            Icon::Close,
            crate::fl!("common-cancel"),
            CallAction::Leave,
        )],
        // The buttons float over the call under way.
        Some(Phase::InCall) => Vec::new(),
        Some(Phase::Ended(_)) | None => vec![action(
            button::Kind::Tonal,
            Icon::Close,
            crate::fl!("common-close"),
            CallAction::Close,
        )],
    };
    let glyph = if camera_off {
        Icon::VideocamOff
    } else {
        Icon::Videocam
    };
    container(
        column![
            icon::filled(glyph, 56).style(style::primary_text),
            scramble_ui::styled(name, Type::HeadlineMedium),
            scramble_ui::styled(status, Type::BodyLarge).style(style::on_surface_variant),
            scramble_ui::dir::row(actions).spacing(12),
        ]
        .spacing(16)
        .align_x(Center),
    )
    .center(Fill)
    .padding(24)
    .into()
}

/// How the call ended, as its window says it.
fn ended(why: Ended) -> String {
    match why {
        Ended::Left => crate::fl!("call-ended"),
        Ended::Declined => crate::fl!("call-declined"),
        Ended::Busy => crate::fl!("call-busy"),
        Ended::NoAnswer => crate::fl!("call-no-answer"),
        Ended::Unreachable => crate::fl!("call-unreachable"),
        Ended::Unavailable => crate::fl!("call-unavailable"),
        Ended::Missed => crate::fl!("call-missed"),
        Ended::HungUp => crate::fl!("call-hung-up"),
        Ended::Lost => crate::fl!("call-lost"),
    }
}
