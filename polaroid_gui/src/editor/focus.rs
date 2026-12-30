//! Which widget is to have the focus once a message is taken in.

use iced::advanced::widget::Id;
use polaroid_edit::{Place, Root};

use super::{Editor, Message};
use crate::canvas::BOARD;
use crate::canvas::menu::{self, Pick};
use crate::card::{self, form};
use crate::catalog::is_sheet;
use crate::{glass, sidebar, tags};

impl Editor {
    /// Returns the widget that is to have the focus once `message` is taken in, if one is: the
    /// name of a copy that is kept, the text of a note that is added, the field of the picker of
    /// tags that opens, and the board, which is no field, as a menu opens over the window and as
    /// a tag that is renamed goes to another line.
    pub fn focuses(
        &self,
        message: &Message,
    ) -> Option<Id> {
        match message {
            Message::Sidebar(sidebar::Message::Keep(_)) => Some(sidebar::NAME.into()),
            Message::Menu(menu::Message::Pick(Pick::Block(block))) if is_sheet(block) => {
                let text = Place {
                    root: Root::Node(
                        self.shown
                            .list
                            .end(&self.document),
                    ),
                    at: "/args/typst".into(),
                };
                Some(form::id(&text))
            }
            Message::Card(_, card::Message::Tag) => Some(tags::NEW.into()),
            Message::Tags(told) | Message::Sidebar(sidebar::Message::Tags(told)) => match told {
                tags::Message::Pick(_) => Some(tags::NEW.into()),
                tags::Message::Renamed => Some(BOARD.into()),
                _ => None,
            },
            Message::Menu(menu::Message::At(_)) | Message::Glass(glass::Message::Open) => {
                Some(BOARD.into())
            }
            _ => None,
        }
    }
}
