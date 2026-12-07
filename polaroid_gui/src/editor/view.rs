//! The window as the editor draws it: the bar, the canvas, and a line at the foot.

use iced::widget::{column, container, text};
use iced::{Element, Fill, Theme, Widget};
use polaroid_iced::split;
use polaroid_iced::theme::{self, size, spacing};

use super::{Editor, Message};
use crate::tags::Tags;
use crate::{canvas, sidebar, toolbar};

impl Editor {
    /// Returns the theme of the window: the light one, or the dark one once the moon was pressed.
    pub fn theme(&self) -> Theme {
        match self.scheme.is_dark {
            true => theme::dark(),
            false => theme::light(),
        }
    }

    /// Returns the window: the canvas, over a line for the latest thing to tell of the file.
    pub fn view(&self) -> Element<'_, Message> {
        let foot = [
            &self.said,
            &self.lost,
            &self.shown.foot,
        ]
        .into_iter()
        .find_map(Option::as_deref);
        let foot = text(foot.unwrap_or_default())
            .size(size::NOTE)
            .style(theme::text::error);
        let foot = container(foot)
            .padding(spacing::S)
            .width(Fill);
        let tags = Tags {
            state: &self.tags,
            document: &self.document,
        };
        let drawn = sidebar::Drawn {
            state: &self.sidebar,
            document: &self.document,
            values: &self.shown.values,
            tags: &self.tags,
            help: self.help,
        };
        column![
            toolbar::view(
                self.help,
                self.mode,
                self.delay,
                self.stage(),
                self.told.held(),
                |command| self.takes(command),
                |command| self.is_on(command)
            ),
            split(
                sidebar::view(drawn).map(Message::Sidebar),
                canvas::view(&self.shown, &self.typing, tags, self.scheme, self.help)
            )
            .shown(
                self.sidebar
                    .is_shown
            ),
            foot
        ]
        .boxed()
    }
}
