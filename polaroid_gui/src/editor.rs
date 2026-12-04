//! The editor: the file, what its workers told of it, and what is shown of both.

use std::path::PathBuf;
use std::sync::Arc;

use iced::widget::{column, container, text};
use iced::{Element, Fill, Widget};
use polaroid_core::Document;
use polaroid_edit::List;
use polaroid_iced::theme::{self, LIGHT, Scheme, size, spacing};
use polaroid_work::{Answer, Ask, Check, Known};

use crate::{Keys, Shown, canvas};

/// The editor: the file, what the workers told, and what follows from both.
pub struct Editor {
    /// The file as it stands now.
    document: Arc<Document>,
    /// The count of edits a check reads; a question carries it, and its answer brings it back.
    revision: u64,
    keys: Keys,
    told: Told,
    /// What follows from the file and the answers; made again when either changes.
    shown: Shown,
    scheme: &'static Scheme,
}

/// The answers the editor holds: what the file's surroundings offer, and the newest check.
#[derive(Default)]
struct Told {
    known: Option<Known>,
    check: Option<Check>,
}

/// What happens to the editor.
#[derive(Clone, Debug)]
pub enum Message {
    /// A worker answered.
    Told(Answer),
}

impl Editor {
    /// Opens `document`, the file at `path`: returns the editor, and what it asks a worker first.
    pub fn open(
        document: Arc<Document>,
        path: Option<PathBuf>,
    ) -> (Editor, Vec<Ask>) {
        let mut editor = Editor {
            keys: Keys::new(&document),
            document,
            revision: 0,
            told: Told::default(),
            shown: Shown::default(),
            scheme: &LIGHT,
        };
        editor.show();
        let open = Ask::Open {
            file: path,
            allow: Vec::new(),
        };
        let check = Ask::Check {
            revision: editor.revision,
            document: Arc::clone(&editor.document),
            shown: Vec::new(),
        };
        (editor, vec![open, check])
    }

    /// Takes in what happened: an answer is kept, and what is shown follows it.
    pub fn update(
        &mut self,
        message: Message,
    ) {
        match message {
            Message::Told(Answer::Known(known)) => self.told.known = Some(known),
            // a check of the file as it was says nothing of the file as it is
            Message::Told(Answer::Checked(check)) if check.revision == self.revision => {
                self.told.check = Some(check);
            }
            Message::Told(_) => return,
        }
        self.show();
    }

    /// Returns the window: the canvas, over a line that says the fault of the file as a whole.
    pub fn view(&self) -> Element<'_, Message> {
        let foot = text(
            self.shown
                .foot
                .as_deref()
                .unwrap_or_default(),
        )
        .size(size::NOTE)
        .style(theme::text::error);
        let foot = container(foot)
            .padding(spacing::S)
            .width(Fill);
        column![
            canvas::view(&self.shown, self.scheme),
            foot
        ]
        .boxed()
    }

    /// Makes what is shown again, from the file and what the workers told.
    fn show(&mut self) {
        self.shown = Shown::new(
            &self.document,
            self.keys
                .of(&List::File),
            self.told
                .known
                .as_ref(),
            self.told
                .check
                .as_ref(),
        );
    }
}
