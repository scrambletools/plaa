//! A finger swept up or down over a view, for panels that come from the bottom of a phone.

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::touch::{Event as Touch, Finger};
use iced::{Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse};

const FAR: f32 = 48.0;

/// `content`, whose top `within` points take a sweep; `f32::INFINITY` for all of it.
pub fn swipe<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    within: f32,
    up: Option<Message>,
    down: Option<Message>,
) -> Element<'a, Message> {
    Element::new(Swipe {
        content: content.into(),
        within,
        up,
        down,
    })
}

#[derive(Default)]
struct State {
    from: Option<(Finger, Point)>,
}

struct Swipe<'a, Message> {
    content: Element<'a, Message>,
    within: f32,
    up: Option<Message>,
    down: Option<Message>,
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Swipe<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Touch(touch) = event {
            let state = tree.state.downcast_mut::<State>();
            let bounds = layout.bounds();
            match *touch {
                Touch::FingerPressed { id, position } => {
                    let alone = state.from.is_none();
                    let inside = bounds.contains(position) && position.y < bounds.y + self.within;
                    state.from = (alone && inside).then_some((id, position));
                }
                Touch::FingerLifted { id, position } => {
                    if let Some((_, from)) = state.from.take_if(|(finger, _)| *finger == id) {
                        let (across, along) = (position.x - from.x, position.y - from.y);
                        let swept = along.abs() > FAR && along.abs() > across.abs() * 1.5;
                        let message = if along < 0.0 { &self.up } else { &self.down };
                        if let Some(message) = message.as_ref().filter(|_| swept) {
                            shell.publish(message.clone());
                        }
                    }
                }
                Touch::FingerLost { .. } => state.from = None,
                Touch::FingerMoved { .. } => {}
            }
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}
