//! An operation among the cards of a board, told where on the screen each thing is.

use std::any::Any;

use iced::advanced::widget::operation::{Focusable, Outcome, Scrollable, Text, TextInput};
use iced::advanced::widget::{Id, Operation};
use iced::{Rectangle, Size, Transformation, Vector};

/// An operation that is told every place among the cards as the place `onto` takes it to.
pub(super) struct Placed<'a, T> {
    pub operation: &'a mut dyn Operation<T>,
    pub onto: Transformation,
}

impl<T> Operation<T> for Placed<'_, T> {
    fn traverse(
        &mut self,
        operate: &mut dyn FnMut(&mut dyn Operation<T>),
    ) {
        let onto = self.onto;
        self.operation
            .traverse(&mut |operation| operate(&mut Placed { operation, onto }));
    }

    fn container(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        viewport: &Rectangle,
    ) {
        self.operation
            .container(id, bounds * self.onto, &(*viewport * self.onto));
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        content: Size,
        translation: Vector,
        state: &mut dyn Scrollable,
    ) {
        let zoom = self
            .onto
            .scale_factor();
        self.operation
            .scrollable(
                id,
                bounds * self.onto,
                content * zoom,
                translation * zoom,
                state,
            );
    }

    fn focusable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn Focusable,
    ) {
        self.operation
            .focusable(id, bounds * self.onto, state);
    }

    fn text_input(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn TextInput,
    ) {
        self.operation
            .text_input(id, bounds * self.onto, state);
    }

    fn text(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn Text,
    ) {
        self.operation
            .text(id, bounds * self.onto, state);
    }

    fn custom(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        state: &mut dyn Any,
    ) {
        self.operation
            .custom(id, bounds * self.onto, state);
    }

    fn finish(&self) -> Outcome<T> {
        self.operation
            .finish()
    }
}
