//! The drafts of the editors: which draft an editor has, which text is its draft, and when the
//! client saves it. The core holds the file.

use std::time::Duration;

use mu_config::EditorTarget;
use mu_config::layout::BlockKind;
use mu_model::{
    Draft, DraftAsk, DraftId, DraftRefusal, DraftReply, DraftTarget, Level, ListedDraft, TabKey,
    TabPart, Target, WorldId, draft_too_large, over_draft_max, persons_key,
};

use crate::draft_list::DraftList;
use crate::editor::EditorState;
use crate::modal::Modal;
use crate::model::{Model, Owner, PaneKey, TickWait};
use crate::update::{Effect, Timer};

/// The pause between a change of a text and its save, so a person who types causes at most one
/// save in this time.
const SAVE_PAUSE: Duration = Duration::from_secs(1);

/// What the client knows about the draft of one editor. It moves with the text of the editor.
#[derive(Clone, Debug, Default)]
pub(crate) struct EditorDraft {
    id: Known,
    /// The target of a bound editor, as a tab spells it, or none while no tab gave it.
    target: Option<DraftTarget>,
    /// The last save, or none after an empty text. With none, the next save writes each text that is
    /// not empty, and an empty one ends the draft of the editor.
    saved: Option<Saved>,
    /// The walk through the input history that the editor shows.
    walk: Option<Walk>,
    /// The pull or the delete that changes the draft of the editor.
    pending: Option<Pending>,
    /// Whether the text, the world or the name can differ since the last message.
    touched: bool,
}

/// Whether the client knows the draft of an editor.
#[derive(Clone, Debug, Default)]
enum Known {
    /// The client did not ask the core yet.
    #[default]
    No,
    /// The client asked for the draft of the editor that had the key `of`.
    Asked { ask: DraftAsk, of: PaneKey },
    /// The id of the draft, or none if the next save makes a draft.
    Yes(Option<DraftId>),
}

/// A pull or a delete that runs. The client saves no editor of it before the answer, because the
/// draft of the editor can belong to another one then.
#[derive(Clone, Debug)]
struct Pending {
    ask: DraftAsk,
    /// Whether the editor gets a draft. If not, it loses its draft.
    is_target: bool,
    /// The text that the answer is about. A draft text that differs from it came later, and it
    /// stays.
    text: String,
}

/// The world, the name and the text of a save.
#[derive(Clone, Debug)]
struct Saved {
    key: PaneKey,
    text: String,
}

/// A walk through the input history in one editor.
#[derive(Clone, Debug)]
struct Walk {
    /// The text that the walk started with. The walk ends when it comes back.
    start: String,
    /// The draft while the entry has no edit.
    kept: String,
    /// The entry that the editor shows, or none after an edit of it.
    entry: Option<String>,
}

impl EditorDraft {
    /// The target of the draft of the editor of `key`, or none for an editor with no binding. A
    /// bound editor that no tab gave a target has the one of its key.
    fn target_of(&self, key: &PaneKey) -> Option<DraftTarget> {
        let of_key = || key.tab.as_ref().map(tab_target);
        self.target.clone().or_else(of_key)
    }

    /// Notes that the text, the world or the name of the editor can change now.
    pub(crate) const fn touch(&mut self) {
        self.touched = true;
    }

    /// Notes a new text that is no entry of the input history.
    pub(crate) fn set(&mut self) {
        self.touched = true;
        self.walk = None;
    }

    const fn is_known(&self) -> bool {
        matches!(self.id, Known::Yes(_))
    }

    /// The id of the draft, or none if the next save makes a draft.
    const fn known_id(&self) -> Option<DraftId> {
        match self.id {
            Known::Yes(id) => id,
            Known::No | Known::Asked { .. } => None,
        }
    }

    /// Whether `text` or the key `key` of the editor differs from the last save.
    fn needs_save(&self, key: &PaneKey, text: &str) -> bool {
        match &self.saved {
            // A pulled draft has no last save, but the file has it.
            None => !text.is_empty() || self.known_id().is_some(),
            Some(saved) => saved.text != text || saved.key != *key,
        }
    }
}

impl EditorState {
    /// Puts the entry `text` of the input history in the editor, with the cursor at the end. The
    /// draft stays, until an edit of the entry. If `text` is the text that the walk started with,
    /// it is the draft again.
    pub(crate) fn set_entry(&mut self, text: &str) {
        let kept = self.draft_text();
        let walk = self.draft.walk.take();
        let start = walk.map_or_else(|| self.text(), |walk| walk.start);
        self.set_text(text);
        if text != start {
            self.draft.walk = Some(Walk {
                start,
                kept,
                entry: Some(text.to_owned()),
            });
        }
    }

    /// Whether the editor shows an entry of the input history that has no edit.
    fn shows_entry(&self) -> bool {
        let entry = self
            .draft
            .walk
            .as_ref()
            .and_then(|walk| walk.entry.as_ref());
        entry.is_some_and(|entry| *entry == self.text())
    }

    /// The text that the client saves for the editor.
    pub(crate) fn draft_text(&self) -> String {
        match &self.draft.walk {
            Some(walk) if self.shows_entry() => walk.kept.clone(),
            _ => self.text(),
        }
    }

    /// Takes `found`, the draft of the editor that had the key `of`, or none. The draft goes above
    /// the text of the editor. An entry of the input history stays on the screen, and the
    /// draft stays in the file for a later start.
    fn take_draft(&mut self, found: Option<Draft>, of: PaneKey) {
        self.draft.touch();
        self.draft.id = Known::Yes(None);
        let Some(draft) = found else { return };
        if self.shows_entry() {
            return;
        }
        let typed = self.text();
        self.set_text(&draft.text);
        self.put_below(&typed);
        self.draft.id = Known::Yes(Some(draft.id));
        self.draft.saved = Some(Saved {
            key: of,
            text: draft.text,
        });
    }

    /// Notes that the pull or the delete `pending` changes the draft of the editor.
    fn begin(&mut self, pending: Pending) {
        self.draft.pending = Some(pending);
    }

    /// Ends the pull or the delete `ask` of the editor. Gives the text that it was about.
    fn end_pending(&mut self, ask: DraftAsk) -> Option<String> {
        let pending = self.draft.pending.take_if(|pending| pending.ask == ask)?;
        self.draft.touch();
        Some(pending.text)
    }

    /// Empties the editor, whose draft is not its own any more. The last save stays, so the next one
    /// saves the empty text, which changes no draft.
    fn lose_draft(&mut self) {
        self.set_text("");
        self.draft.id = Known::Yes(None);
    }

    /// Keeps the text of the editor as a new draft.
    fn renew_draft(&mut self) {
        self.draft.touch();
        self.draft.id = Known::Yes(None);
        self.draft.saved = None;
    }

    /// Takes the pulled draft `id` with `text`. A draft text that came after the start of the pull,
    /// when the editor held `before`, goes below. With no last save, the next save writes the world
    /// and the name that the editor has then.
    fn take_pulled(&mut self, id: DraftId, text: &str, before: &str) {
        let later = self.draft_text();
        self.set_text(text);
        if later != before {
            self.put_below(&later);
        }
        self.draft.id = Known::Yes(Some(id));
        self.draft.saved = None;
    }

    /// Whether the save of the editor `key` has to wait for the pause. `None` if it needs no save.
    /// An edited entry is the draft from now on.
    fn next_save(&mut self, key: &PaneKey) -> Option<Save> {
        if !self.shows_entry()
            && let Some(walk) = &mut self.draft.walk
        {
            walk.entry = None;
        }
        let text = self.draft_text();
        if !self.draft.is_known() || !self.draft.needs_save(key, &text) {
            return None;
        }
        Some(if text.is_empty() {
            Save::Now
        } else {
            Save::AfterPause
        })
    }
}

/// The target of the text of a bound editor with `target`.
fn draft_target(target: &Target) -> DraftTarget {
    match target {
        Target::Missing => DraftTarget::Missing,
        Target::All => DraftTarget::Persons(Vec::new()),
        Target::Conversation(conversation) => DraftTarget::Persons(conversation.persons.clone()),
    }
}

/// The target of the editor with the tab key `tab`.
fn tab_target(tab: &TabKey) -> DraftTarget {
    match &tab.part {
        TabPart::Stream(_) => DraftTarget::Missing,
        TabPart::Persons(names) => DraftTarget::Persons(names.clone()),
    }
}

/// What the row of the draft list and a warning say for `target`, in the words of the label.
pub(crate) fn target_words(words: &EditorTarget, target: &DraftTarget) -> String {
    match target {
        DraftTarget::Missing => words.no_target.clone(),
        DraftTarget::Persons(names) if names.is_empty() => words.new_page.clone(),
        DraftTarget::Persons(names) => words.label.render(&names.join("+")),
    }
}

/// The warning for a pull of a draft with `target` into an editor with another one.
fn other_target(target: &DraftTarget) -> String {
    let whose = match target {
        DraftTarget::Missing => "an editor with no target".to_owned(),
        DraftTarget::Persons(names) if names.is_empty() => "the tab all".to_owned(),
        DraftTarget::Persons(names) => mu_model::clean(&names.join("+")),
    };
    format!("this draft belongs to {whose}")
}

/// When a save starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Save {
    /// The editor is empty, so its draft ends with no wait.
    Now,
    AfterPause,
}

impl Model {
    /// Asks for the draft of each new editor of a world, takes the answers of the core, and removes
    /// the draft of each editor that became empty. Gives the pause before a save if an editor needs
    /// one and no pause runs.
    pub(crate) fn follow_drafts(&mut self) -> Option<Effect> {
        self.ask_drafts();
        self.take_drafts();
        let mut waits = false;
        let mut ends = false;
        for (_, key, state) in self.editors.of_worlds() {
            if state.draft.pending.is_none() && std::mem::take(&mut state.draft.touched) {
                match state.next_save(key) {
                    Some(Save::Now) => ends = true,
                    Some(Save::AfterPause) => waits = true,
                    None => {}
                }
            }
        }
        if ends {
            self.save_where(|state| state.draft.is_known() && state.draft_text().is_empty());
        }
        if !waits || self.saving == TickWait::Waiting {
            return None;
        }
        self.saving = TickWait::Waiting;
        Some(Effect::Wait {
            after: SAVE_PAUSE,
            then: Timer::Drafts,
        })
    }

    /// Saves each editor whose draft the client knows, if it differs from its last save.
    pub(crate) fn save_drafts(&mut self) {
        self.save_where(|state| state.draft.is_known());
    }

    /// Saves each editor of a world at the end of the client, and runs the saves that failed one more
    /// time. A text whose draft did not come yet becomes a draft of its own. So does a text that came
    /// during a pull or a delete. If the target of a pull is empty now, its old draft ends. A pull
    /// that worked freed that draft, and then the end changes nothing.
    pub(crate) fn save_last_drafts(&mut self) {
        for (_, _, state) in self.editors.of_worlds() {
            let text = state.draft_text();
            let pending = &mut state.draft.pending;
            if let Some(pending) = pending.take_if(|pending| pending.text != text)
                && !(pending.is_target && text.is_empty())
            {
                state.renew_draft();
            }
        }
        self.save_where(|_| true);
        self.core().flush_drafts();
    }

    /// Whether an editor holds a text that is not saved and that the end of the client loses: its
    /// draft is not saved, as the core says, it is over the limit of a draft, or its editor is of
    /// no world and so has no draft.
    pub(crate) fn loses_a_draft(&self) -> bool {
        self.editors.all().any(|(key, state)| {
            let text = state.draft_text();
            let is_unsaved = |id| self.seen.unsaved_drafts.contains(&id);
            !text.is_empty()
                && match key.owner {
                    Owner::World(_) => {
                        over_draft_max(text.len()) || state.draft.known_id().is_some_and(is_unsaved)
                    }
                    Owner::Client | Owner::Worlds(_) => true,
                }
        })
    }

    /// The editors of the layout of `world`, the current one, and their targets: each unbound
    /// editor, and each bound one one time for each tab of its output and one for its target.
    fn draft_places(&self, world: WorldId) -> Vec<(PaneKey, Option<DraftTarget>)> {
        let layout = &self.seen.layout.layout;
        let mut places = Vec::new();
        for block in layout.names_of(BlockKind::Editor) {
            let Some(target) = self.seen.targets.get(block) else {
                places.push((PaneKey::new(Owner::World(world), block.clone()), None));
                continue;
            };
            let output = layout.editors().get(block);
            for tab in output.map_or(&[][..], |output| self.tabs_of_block(output)) {
                let Some(persons) = &tab.persons else {
                    continue;
                };
                let owner = Owner::World(tab.world.unwrap_or(world));
                let key = PaneKey {
                    tab: Some(persons_key(persons)),
                    ..PaneKey::new(owner, block.clone())
                };
                places.push((key, Some(DraftTarget::Persons(persons.clone()))));
            }
            let key = self.editor_key(Some(world), block);
            places.push((key, Some(draft_target(target))));
        }
        places
    }

    fn ask_drafts(&mut self) {
        if let Some(world) = self.seen.focus {
            for (key, target) in self.draft_places(world) {
                let state = self.editors.at(key, &self.caps);
                if target.is_some() {
                    state.draft.target = target;
                }
            }
        }
        let core = self.core().clone();
        for (world, key, state) in self.editors.of_worlds() {
            if matches!(state.draft.id, Known::No) {
                state.draft.id = Known::Asked {
                    ask: core.ask_draft(world, key.block.clone(), state.draft.target_of(key)),
                    of: key.clone(),
                };
            }
        }
    }

    fn take_drafts(&mut self) {
        for reply in self.core().take_drafts() {
            match reply {
                DraftReply::Found { ask, draft } => self.draft_found(ask, draft),
                DraftReply::Listed { ask, result } => self.drafts_listed(ask, result),
                DraftReply::Pulled { ask, result } => self.draft_pulled(ask, result),
                DraftReply::Deleted { ask, result } => self.draft_deleted(ask, &result),
            }
        }
    }

    /// The key of the editor with the input focus.
    pub(crate) fn input_key(&self) -> PaneKey {
        self.editor_key(self.seen.focus, &self.input_block())
    }

    /// Gives `draft` to the editor that asked for it with `asked`.
    fn draft_found(&mut self, asked: DraftAsk, draft: Option<Draft>) {
        let focus = self.input_key();
        let editor = self.editors.of_worlds().find_map(|(_, key, state)| {
            let Known::Asked { ask, of } = &state.draft.id else {
                return None;
            };
            let of = (*ask == asked).then(|| of.clone())?;
            Some((*key == focus, state, of))
        });
        // The editor can be gone, after its world got the id of another one.
        let Some((has_input, state, of)) = editor else {
            return;
        };
        let comes = draft.is_some();
        state.take_draft(draft, of);
        if comes && has_input {
            self.editors.completion_mut().edited();
        }
    }

    fn draft_list(&mut self) -> Option<&mut DraftList> {
        self.modal.as_mut().and_then(Modal::draft_list_mut)
    }

    /// Gives an open draft list the worlds, the current one and the time.
    pub(crate) fn follow_draft_list(&mut self) {
        let Some(list) = self.modal.as_mut().and_then(Modal::draft_list_mut) else {
            return;
        };
        let worlds = self.seen.worlds.iter();
        let worlds = worlds.map(|world| (world.id, world.name.clone()));
        list.follow(worlds.collect(), self.seen.focus, self.now_ms);
    }

    /// Loads the drafts of the open draft list, after a save of each editor that needs one.
    pub(crate) fn load_draft_list(&mut self) {
        self.save_drafts();
        let ask = self.core().list_drafts();
        if let Some(list) = self.draft_list() {
            list.load(ask);
        }
    }

    /// Gives the drafts to the draft list that asked for them. A list that did not load closes.
    fn drafts_listed(&mut self, ask: DraftAsk, result: Result<Vec<ListedDraft>, String>) {
        let Some(list) = self.modal.as_mut().and_then(Modal::draft_list_mut) else {
            return;
        };
        if !list.asked(ask) {
            return;
        }
        if let Ok(drafts) = result {
            let target = self.editors.get(list.target());
            let own = target.and_then(|state| state.draft.known_id());
            list.set_drafts(drafts, own, &self.seen.configuration.target);
        } else {
            self.modal = None;
        }
    }

    /// Loads the draft list again if an editor still waits for its draft, and gives whether it did.
    /// Such an editor can get the draft that a pull or a delete is about, and the client does not
    /// know it yet.
    fn waits_for_drafts(&mut self) -> bool {
        let mut editors = self.editors.of_worlds();
        let waits = editors.any(|(_, _, state)| matches!(state.draft.id, Known::Asked { .. }));
        drop(editors);
        if waits {
            self.load_draft_list();
        }
        waits
    }

    /// Pulls the draft `id` into the editor that had the input focus when the draft list opened.
    /// Its own text is saved first, and stays a draft. A pull needs an editor of a world, and a text
    /// that a save takes.
    pub(crate) fn pull_draft(&mut self, id: DraftId) {
        let Some(target) = self.draft_list().map(|list| list.target().clone()) else {
            return;
        };
        let Owner::World(world) = target.owner else {
            self.say(Level::Warning, "a pull needs a current world", false);
            return;
        };
        let state = self.editors.at(target.clone(), &self.caps);
        let own = state.draft.target_of(&target);
        let theirs = self.draft_list().and_then(|list| {
            let draft = list.draft(id)?;
            Some((draft.world, draft.target.clone()?))
        });
        if let Some((of, theirs)) = theirs
            && (of != world || own.as_ref() != Some(&theirs))
        {
            self.say(Level::Warning, &other_target(&theirs), false);
            return;
        }
        if self.waits_for_drafts() {
            return;
        }
        self.save_drafts();
        let state = self.editors.at(target.clone(), &self.caps);
        let text = state.draft_text();
        if over_draft_max(text.len()) {
            self.say(Level::Warning, &draft_too_large(&target.block), false);
            self.load_draft_list();
            return;
        }
        let leave = state.draft.known_id();
        let ask = self
            .core()
            .pull_draft(id, world, target.block.clone(), own, leave);
        self.begin_source(ask, id, None);
        self.editors.at(target, &self.caps).begin(Pending {
            ask,
            is_target: true,
            text,
        });
        if let Some(list) = self.draft_list() {
            list.wait();
        }
    }

    /// Deletes the draft `id` of the draft list.
    pub(crate) fn delete_draft(&mut self, id: DraftId) {
        let Some(shown) = self
            .draft_list()
            .and_then(|list| list.text_of(id).map(str::to_owned))
        else {
            return;
        };
        if self.waits_for_drafts() {
            return;
        }
        let ask = self.core().delete_draft(id, shown.clone());
        self.begin_source(ask, id, Some(shown));
        if let Some(list) = self.draft_list() {
            list.wait();
        }
    }

    /// Notes that `ask` takes the draft `id` from the editor of this client that holds it, if there
    /// is one. The answer is about `text`, or with none about the text that the editor has now.
    fn begin_source(&mut self, ask: DraftAsk, id: DraftId, text: Option<String>) {
        let mut editors = self.editors.of_worlds();
        let source = editors.find(|(_, _, state)| state.draft.known_id() == Some(id));
        if let Some((_, _, state)) = source {
            let text = text.unwrap_or_else(|| state.draft_text());
            state.begin(Pending {
                ask,
                is_target: false,
                text,
            });
        }
    }

    /// The end of a pull. The editor that asked gets the text of the draft. If another editor of
    /// this client held the draft, the text comes from it, and it is then empty. If not, the text
    /// comes from the file. If the pull did not work, no editor changes, and an open list loads
    /// again.
    fn draft_pulled(&mut self, ask: DraftAsk, result: Result<Draft, DraftRefusal>) {
        let focus = self.input_key();
        let mut target = None;
        let mut source = None;
        for (world, key, state) in self.editors.of_worlds() {
            let is_target = state.draft.pending.as_ref().map(|each| each.is_target);
            let Some(before) = state.end_pending(ask) else {
                continue;
            };
            if is_target == Some(true) {
                target = Some((world, key.clone(), before));
            } else {
                source = Some((world, key.clone()));
            }
        }
        let waits = self.draft_list().is_some_and(|list| list.waits());
        let Ok(draft) = result else {
            if waits {
                self.load_draft_list();
            }
            return;
        };
        if waits {
            self.modal = None;
        }
        let Some((world, key, before)) = target else {
            // The world of the editor got the id of another one. The editor that held the draft
            // keeps it, and its next save writes it with its own name.
            if let Some((_, key)) = source {
                self.editors.at(key, &self.caps).draft.saved = None;
            }
            return;
        };
        let mut text = draft.text;
        let mut walks = vec![(world, key.tab.clone())];
        // The texts that are still drafts after the pull.
        let mut drafts = Vec::new();
        if let Some((world, key)) = source {
            let tab = key.tab.clone();
            let state = self.editors.at(key, &self.caps);
            let live = state.draft_text();
            state.lose_draft();
            if !live.is_empty() {
                text = live;
            }
            drafts.push(text.clone());
            walks.push((world, tab));
        }
        let has_input = key == focus;
        let state = self.editors.at(key, &self.caps);
        drafts.push(state.draft_text());
        state.take_pulled(draft.id, &text, &before);
        for (world, tab) in walks {
            self.core().end_walk(world, tab, drafts.clone());
        }
        if has_input {
            self.editors.completion_mut().edited();
        }
    }

    /// The end of a delete. The editor of this client that held the draft is empty then, if its text
    /// is still the one that the list showed. Another text becomes a new draft. If the delete did
    /// not work, no editor changes. An open list loads again.
    fn draft_deleted(&mut self, ask: DraftAsk, result: &Result<(), DraftRefusal>) {
        let mut emptied = None;
        for (world, key, state) in self.editors.of_worlds() {
            let Some(shown) = state.end_pending(ask) else {
                continue;
            };
            if result.is_err() {
                continue;
            }
            if state.draft_text() == shown {
                state.lose_draft();
                emptied = Some((world, key.tab.clone(), shown));
            } else {
                state.renew_draft();
            }
        }
        if let Some((world, tab, deleted)) = emptied {
            self.core().end_walk(world, tab, vec![deleted]);
            self.editors.completion_mut().edited();
        }
        if self.draft_list().is_some_and(|list| list.waits()) {
            self.load_draft_list();
        }
    }

    /// The warning for an editor of a world whose text is too large for a draft, or none. Of more
    /// than one, it names the first one by its name.
    pub(crate) fn too_large_draft(&mut self) -> Option<String> {
        let editors = self.editors.of_worlds();
        let blocks = editors
            .filter(|(_, _, state)| over_draft_max(state.draft_text().len()))
            .map(|(_, key, _)| &key.block);
        let block = blocks.min_by_key(|block| block.as_str());
        block.map(draft_too_large)
    }

    /// Saves each editor of a world for which `which` is true and whose draft differs from its last
    /// save. An editor of a pull or a delete that runs waits for its end.
    fn save_where(&mut self, which: impl Fn(&EditorState) -> bool) {
        let core = self.core().clone();
        for (world, key, state) in self.editors.of_worlds() {
            let text = state.draft_text();
            if state.draft.pending.is_some() || !which(state) || !state.draft.needs_save(key, &text)
            {
                continue;
            }
            let id = state.draft.known_id();
            let target = state.draft.target_of(key);
            let id = core.save_draft(id, world, key.block.clone(), target, text.clone());
            state.draft.id = Known::Yes(id);
            state.draft.saved = (!text.is_empty()).then(|| Saved {
                key: key.clone(),
                text,
            });
        }
    }
}
