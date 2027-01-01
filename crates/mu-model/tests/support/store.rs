//! A small server for random tests: the layouts, and the choices of the surface of a client on the
//! device `laptop`, with the answers that the server of mu gives.

use std::collections::BTreeMap;

use mu_client::LayoutVersion;
use mu_config::Choice;
use mu_config::layout::{BuiltIn, DEFAULT_LAYOUT, Layout, LayoutFile};
use mu_model::{Effect, LayoutError, layout_file, plan_message};
use mu_proto::{GetClientConfigResponse, NamedLayout, Plan};

use super::reply;

/// The text of the content of `layout`.
pub fn content(layout: &Layout) -> String {
    format!("{:?}", layout.file())
}

/// The version of `file`: the text of its content.
pub fn version(file: &LayoutFile) -> LayoutVersion {
    let text = Layout::from_file(file).map_or_else(|_| format!("{file:?}"), |good| content(&good));
    LayoutVersion::named(text).expect("a text that is not empty")
}

#[derive(Clone, Debug)]
pub struct Store {
    files: BTreeMap<String, LayoutFile>,
    /// The field `layout` of the surface.
    chosen: String,
    /// The name of the layout of each entry, by its key.
    entries: BTreeMap<String, String>,
}

impl Store {
    /// A store with the one layout `name` of `plan`, which the surface uses.
    pub fn new(name: &str, plan: &Plan) -> Self {
        Self {
            files: BTreeMap::from([(name.to_owned(), layout_file(plan))]),
            chosen: name.to_owned(),
            entries: BTreeMap::new(),
        }
    }

    /// Writes the layout `name` with the sentences `lines`, as an editor does.
    pub fn put(&mut self, name: &str, lines: &[&str]) {
        let place = lines.iter().map(ToString::to_string).collect();
        let file = LayoutFile {
            place,
            ..Default::default()
        };
        self.files.insert(name.to_owned(), file);
    }

    pub fn remove(&mut self, name: &str) {
        self.files.remove(name);
    }

    /// Sets the layout `name` for `choice`, or removes the entry for no name. The result is
    /// whether the store knows the name.
    pub fn choose(&mut self, choice: &Choice, name: Option<&str>) -> bool {
        if name.is_some_and(|name| self.file(name).is_none()) {
            return false;
        }
        match (choice, name) {
            (Choice::Entry(key), Some(name)) => {
                self.entries
                    .insert(key.as_str().to_owned(), name.to_owned());
            }
            (Choice::Entry(key), None) => {
                self.entries.remove(key.as_str());
            }
            (Choice::Default, name) => name.unwrap_or(DEFAULT_LAYOUT).clone_into(&mut self.chosen),
        }
        true
    }

    /// The version of the layout file `name`, if one exists.
    pub fn version_of(&self, name: &str) -> Option<LayoutVersion> {
        self.files.get(name).map(version)
    }

    fn file(&self, name: &str) -> Option<LayoutFile> {
        let built_in = || BuiltIn::named(name).map(BuiltIn::file);
        self.files.get(name).cloned().or_else(built_in)
    }

    /// The text that changes with each change of the store, and that comes back with it.
    pub fn hash(&self) -> String {
        format!("{self:?}")
    }

    /// The configuration of the surface. A name with no layout counts as no choice.
    pub fn config(&self) -> GetClientConfigResponse {
        let named = |key: &str, name: &str| {
            let version = self.version_of(name);
            self.file(name).map(|file| NamedLayout {
                key: key.to_owned(),
                name: name.to_owned(),
                plan: plan_message(file).into(),
                version: version.map_or_else(String::new, |found| found.as_str().to_owned()),
                ..Default::default()
            })
        };
        let layout = named("", &self.chosen)
            .or_else(|| named("", DEFAULT_LAYOUT))
            .expect("the built-in layout");
        let entries = self.entries.iter();
        GetClientConfigResponse {
            store_hash: self.hash(),
            layout_name: layout.name,
            layout: layout.plan,
            layout_version: layout.version,
            world_layouts: entries.filter_map(|(key, name)| named(key, name)).collect(),
            ..reply(&self.hash())
        }
    }

    /// Does the save or the choice `write`, and gives the result of the call.
    pub fn take(&mut self, write: &Effect) -> Result<Option<LayoutVersion>, LayoutError> {
        match write {
            Effect::SaveLayout {
                name,
                plan,
                base,
                then,
                ..
            } => {
                let existing = self.version_of(name);
                if existing != *base {
                    return Err(LayoutError::Conflict {
                        existing,
                        reason: "another version".to_owned(),
                    });
                }
                self.files.insert(name.clone(), plan.clone());
                if let Some(then) = then {
                    self.choose(&then.choice, Some(name));
                }
                Ok(Some(version(plan)))
            }
            Effect::UseLayout { name, choice, .. } => self
                .choose(&choice.choice, name.as_deref())
                .then_some(None)
                .ok_or_else(|| LayoutError::Failed("no such layout".to_owned())),
            other => panic!("no write of a layout: {other:?}"),
        }
    }
}
