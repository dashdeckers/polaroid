//! New, Reset, Load and Save: the file is replaced whole, and written where it is. And an
//! edit of it.

use std::mem;
use std::path::PathBuf;
use std::sync::Arc;

use polaroid_core::{Document, Pointer};
use polaroid_edit::{Changed, Edit, Place, Root, apply};
use polaroid_work::Ask;
use serde_json::{Map, Value};

use super::said::Said;
use super::{Deed, Editor};
use crate::shown::placed;
use crate::sidebar::place;
use crate::{Keys, Step, Told, tags};

impl Editor {
    /// Returns the title of the window: the name of the file, a mark while it is unsaved, and its
    /// folder.
    pub fn title(&self) -> String {
        self.file
            .title(&self.document)
    }

    /// Returns what a worker that is started is asked first: to open the file.
    pub fn opens(&self) -> Ask {
        self.file.open()
    }

    /// Checks whether the file has a place on disk; one that has none is named by its first Save.
    pub fn is_named(&self) -> bool {
        self.file
            .path()
            .is_some()
    }

    /// Returns the output directory the file names, beside itself; one with no place has none.
    pub fn output(&self) -> Option<PathBuf> {
        let beside = self
            .file
            .path()?
            .parent()?;
        Some(
            beside.join(
                &self
                    .document
                    .directory,
            ),
        )
    }

    /// Checks whether the file has changes that are not written.
    pub(super) fn is_unsaved(&self) -> bool {
        self.file
            .is_unsaved(&self.document)
    }

    /// Opens `document` of the file at `path` in place of what is open, as a step, and returns what
    /// is asked of new workers.
    pub(super) fn replace(
        &mut self,
        document: Document,
        path: Option<PathBuf>,
    ) -> Vec<Deed> {
        let (next, _) = Editor::open(Arc::new(document), path, Vec::new());
        self.undo
            .step(self.stands(), None);
        self.newest += 1;
        self.stand(Step {
            keys: self
                .keys
                .anew(&next.document),
            revision: self.newest,
            ..next.stands()
        })
    }

    /// Has the file of `step` stand, and a person where they were in it: no field holds what was
    /// typed before, and the foot tells nothing of the file before. Returns what is asked of new
    /// workers where it is another file on disk.
    pub(super) fn stand(
        &mut self,
        step: Step,
    ) -> Vec<Deed> {
        let (before, had) = (Arc::clone(&self.document), self.keys.clone());
        self.sidebar
            .forget();
        let is_other = step.file.is_some();
        if let Some(mut file) = step.file {
            // of another file, a name or an id that was copied may be something else
            if file
                .path()
                .is_none()
                || file.path() != self.file.path()
            {
                self.clipboard
                    .entries
                    .iter_mut()
                    .for_each(|entry| entry.fragment.from = None);
            }
            // the plugins allowed are the window's, so one unloaded since stays unloaded
            file.allow = mem::take(&mut self.file.allow);
            let (next, _) = Editor::open(Arc::clone(&step.document), None, Vec::new());
            // all that is of the old file goes with it, and what is the window's own stays
            *self = Editor {
                file,
                undo: mem::take(&mut self.undo),
                newest: self.newest,
                // what opening it returned is let go, so no sheet of it is on its way
                told: Told::default(),
                checking: None,
                delay: self.delay,
                scheme: self.scheme,
                help: self.help,
                sidebar: self.sidebar.clone(),
                clipboard: mem::take(&mut self.clipboard),
                ..next
            };
        }
        (self.document, self.keys, self.revision) = (step.document, step.keys, step.revision);
        (self.chosen.canvas, self.selected) = (step.canvas, step.selected);
        if !is_other {
            self.look(&before, &had);
        }
        (self.typing, self.said) = (None, Said::default());
        self.carry.lapse();
        Vec::from_iter(is_other.then(|| Deed::Ask(self.opens())))
    }

    /// Lays each card, and each entry of the sidebar, as it lay in the file `before`, whose nodes had
    /// the keys `had`: a step is of what was changed, and not of how it is looked at.
    fn look(
        &mut self,
        before: &Document,
        had: &Keys,
    ) {
        let (document, around) = (&self.document, self.told.around());
        let lay = |root, at, stood: &Value, stands: &Value| {
            let open = Some(stood.clone()).filter(|open| !open.is_null());
            (stood != stands).then_some(Edit::Put(Place { root, at }, open))
        };
        let had = had.spots();
        let spots = self
            .keys
            .spots()
            .into_iter();
        let cards = spots.filter_map(|(key, spot)| {
            let stood = had
                .get(&key)?
                .node(before, &around)?;
            let stands = spot.node(document, &around)?;
            lay(
                Root::Node(spot),
                "/ui/open".into(),
                &stood.ui["open"],
                &stands.ui["open"],
            )
        });
        let (stood, stands) = (&before.ui["open"], &document.ui["open"]);
        let names = [stood, stands]
            .into_iter()
            .filter_map(Value::as_object)
            .flat_map(Map::keys);
        // an entry that only one of the files has lies as that file says
        let has = |document: &Document, name: &str| place(document, &name.into()).is_some();
        let names = names.filter(|name| has(before, name) == has(document, name));
        let entries = names.filter_map(|name| {
            let at = Pointer::from("/ui/open").join(name);
            lay(Root::File, at, &stood[name], &stands[name])
        });
        let looks = Edit::All(
            cards
                .chain(entries)
                .collect(),
        );
        // where nothing lies otherwise the file stays the very one, which may be the one saved
        if let Ok(laid) = apply(document, &around, &looks)
            && laid.changed != Changed::Nothing
        {
            self.document = Arc::new(laid.document);
        }
    }

    /// Opens the file anew in a new checker, as after a word on a plugin or at another place: a
    /// library that was loaded stays in a process until it ends. The plugin `unloaded` is no longer
    /// allowed for this window alone either. Where a worker was lost, the runner is a new one too.
    pub(super) fn reopen(
        &mut self,
        unloaded: Option<&str>,
    ) -> Vec<Deed> {
        if let Some(plugin) = unloaded {
            self.file
                .disallow(plugin);
        }
        // one that was lost may be the runner, so both are started anew and nothing is held
        if self.lost.is_some() {
            self.lost = None;
            // no deed: the runner of an editor that holds nothing goes as the file is opened
            self.end();
        }
        // what is known and what was run stay, until a new worker knows of other plugins
        self.told.check = None;
        // a refusal may be for want of a place or a plugin that is there by now
        if let Some(had) = &mut self.told.collected {
            had.frames
                .retain(|_, gave| gave.is_ok());
            if had.written.is_err() {
                (had.writers, had.written) = (Vec::new(), Ok(()));
            }
        }
        self.checking = None;
        vec![Deed::Ask(self.opens())]
    }

    /// Loads the file at `path` in place of what is open; one that does not read is only said.
    pub(super) fn load(
        &mut self,
        path: PathBuf,
    ) -> Vec<Deed> {
        match Document::load(&path) {
            Ok(document) => self.replace(document, Some(path)),
            Err(fault) => {
                self.said.failed = Some(fault.to_string());
                Vec::new()
            }
        }
    }

    /// Loads the file anew from where it lies, in place of what stands and is not saved.
    pub(super) fn reset(&mut self) -> Vec<Deed> {
        let path = self
            .file
            .path()
            .map(PathBuf::from);
        // it is the same file, so the canvas stays where it is
        let boards = mem::take(&mut self.boards);
        let deeds = path.map_or_else(Vec::new, |path| self.load(path));
        self.boards = boards;
        deeds
    }

    /// Writes the file at `path`, and returns what a new checker is asked where that is another
    /// place than it had; why it could not be written is said, and its place stays.
    pub(super) fn save(
        &mut self,
        path: PathBuf,
    ) -> Vec<Deed> {
        let is_moved = self.file.path() != Some(path.as_path());
        let written = self
            .file
            .save(path, &self.document);
        if let Err(fault) = written {
            self.said.failed = Some(fault.to_string());
            return Vec::new();
        }
        self.said = Said::default();
        // its plugins and its output directory are found from where it lies, so it is opened anew
        match is_moved {
            true => self.reopen(None),
            false => Vec::new(),
        }
    }

    /// Makes `edit`, the one way the file changes: one that is refused is said, and one that
    /// leaves the file as it is written is none. Undo joins it with the edit before where a person
    /// put both at one `place`.
    pub(super) fn make(
        &mut self,
        edit: &Edit,
        place: Option<&Place>,
    ) {
        let around = self.told.around();
        // the colours of tags fit what an edit leaves, and are no change of their own, nor of a look
        let made = apply(&self.document, &around, edit).and_then(|applied| {
            let hues = tags::fitted(&applied.document);
            if matches!(applied.changed, Changed::Nothing | Changed::Look) || hues.is_empty() {
                return Ok(applied);
            }
            let whole = [edit.clone()]
                .into_iter()
                .chain(hues);
            apply(&self.document, &around, &Edit::All(whole.collect()))
        });
        match made {
            Err(why) => self.said.refused = Some(why),
            Ok(applied) if applied.changed == Changed::Nothing => {}
            Ok(mut applied) => {
                placed(&mut applied.document, &applied.came);
                self.said = Said::default();
                self.carry.lapse();
                // a look takes no step and ends none, and the way forward stays
                if applied.changed != Changed::Look {
                    let stood = Step {
                        file: None,
                        ..self.stands()
                    };
                    self.undo
                        .step(stood, place);
                }
                self.document = Arc::new(applied.document);
                self.keys
                    .follow(&applied.came);
                if applied.changed == Changed::File {
                    self.newest += 1;
                    self.revision = self.newest;
                }
            }
        }
    }
}
