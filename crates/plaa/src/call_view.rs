//! A call's window: who the call is with, how it stands, and what can be
//! done about it, as plaa-avb says it stands.

use iced::widget::{container, stack};
use iced::{Center, Element, Fill};
use plaa_avb::{Call, Ended, Phase};
use scramble_ui::component;
use scramble_ui::{Icon, Type, button, column, icon, style};

use crate::app::call::CallAction;

/// The window's body for `call`, with a close button where the window
/// manager draws none.
pub fn view(call: Option<&Call>, close_button: bool) -> Element<'static, CallAction> {
    let name = call.map(|call| call.name.clone()).unwrap_or_default();
    let phase = call.map(|call| call.phase);
    let status = match phase {
        Some(Phase::Calling) => crate::fl!("call-calling"),
        Some(Phase::Ringing) => crate::fl!("call-ringing"),
        Some(Phase::Incoming) => crate::fl!("call-incoming"),
        Some(Phase::InCall) => crate::fl!("call-in-call"),
        Some(Phase::Ended(why)) => ended(why),
        None => crate::fl!("call-ended"),
    };
    let action = |kind, glyph, label: String, action| -> Element<'static, CallAction> {
        scramble_ui::with_icon(kind, glyph, label)
            .size(button::Size::Medium)
            .on_press(action)
            .into()
    };
    let actions: Vec<Element<'static, CallAction>> = match phase {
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
        Some(Phase::InCall) => vec![action(
            button::Kind::Filled,
            Icon::Close,
            crate::fl!("call-hang-up"),
            CallAction::Leave,
        )],
        Some(Phase::Ended(_)) | None => vec![action(
            button::Kind::Tonal,
            Icon::Close,
            crate::fl!("common-close"),
            CallAction::Close,
        )],
    };
    let content = container(
        column![
            icon::filled(Icon::Videocam, 56).style(style::primary_text),
            scramble_ui::styled(name, Type::HeadlineMedium),
            scramble_ui::styled(status, Type::BodyLarge).style(style::on_surface_variant),
            scramble_ui::dir::row(actions).spacing(12),
        ]
        .spacing(16)
        .align_x(Center),
    )
    .center(Fill)
    .padding(24);
    if close_button {
        stack![
            content,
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
        content.into()
    }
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
