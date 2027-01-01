//! How the state applies the client configuration that the server sends.

use mu_client::LayoutVersion;
use mu_config::layout::Layout;
use mu_config::{
    Echo, EditorCounts, EditorCountsTable, EditorTarget, EditorTargetTable, IdleMinutes,
    KeyContext, Label, SeenRules, Segment, TimeDividers, Ways,
};
use mu_convert::layout_file;
use mu_proto::{Binding, GetClientConfigResponse, LayoutStep};

use crate::edge::{Configuration, KeyBinding, Level};
use crate::state::State;
use crate::state::layout_set::WorldLayouts;
use crate::state::renames::{Move, path};

impl State {
    /// Applies the client configuration `reply`. A reply with the revision of the last applied
    /// one changes only the store hash, unless the server took a save of this client since then.
    /// For another reply:
    ///
    /// - The echo takes its echo if [`Echo::named`] knows the name. Else the echo stays, and a
    ///   notice names it.
    /// - The blink of game text takes its value, for each line that comes after.
    /// - The edit of the layout ends, because its layout is of the old reply.
    /// - The layout, the label and the segments take their values if they pass the checks of
    ///   `mu-config`. Else the old value stays, and a notice names the field. The layouts of
    ///   the world entries replace the old ones, and a bad one gives a notice and no entry.
    /// - The keys and the theme go to the client as they are, and the client checks them.
    /// - The name of the device is the first one of this client. Later names come from the watch of
    ///   the configuration, so a reply from before a rename cannot bring the old name back.
    /// - Each of its notices that the last applied reply did not hold becomes a notice line.
    pub(crate) fn apply(&mut self, reply: GetClientConfigResponse) {
        self.follow.applied(reply.store_hash.clone().into());
        self.configuration.store_hash.clone_from(&reply.store_hash);
        if self.device.is_empty() {
            self.device.clone_from(&reply.device_name);
        }
        let owed = std::mem::take(&mut self.owes_configuration);
        if !owed && self.configuration.revision == reply.revision {
            return;
        }
        match Echo::named(&reply.echo) {
            Some(echo) => self.echo = echo,
            None => self.notice(
                Level::Error,
                &format!("the server sent the bad echo {:?}", reply.echo),
            ),
        }
        self.game_blink = reply.game_blink;
        let ended = self.drop_edit();
        self.say_ended("the configuration changed", ended);
        self.apply_renamed_layouts(&reply);
        let label = self.label_of(&reply);
        let (left, right) = self.segments_of(&reply);
        let rules = self.seen_rules_of(&reply);
        let dividers = self.dividers_of(&reply);
        let notify = self.notify_of(&reply);
        let counts = self.counts_of(&reply);
        let target = self.editor_target_of(&reply);
        self.sight.set_rules(rules);
        let notices: Vec<String> = reply.notices.into_iter().map(|each| each.text).collect();
        let last = std::mem::replace(&mut self.config_notices, notices.clone());
        for text in notices.iter().filter(|text| !last.contains(text)) {
            self.notice(Level::Warning, text);
        }
        self.look(None);
        self.configuration = Configuration {
            revision: reply.revision,
            store_hash: reply.store_hash,
            shadowed_keys: reply.shadowed_keys,
            bindings: [
                (KeyContext::Panes, reply.bindings),
                (KeyContext::Modal, reply.modal_bindings),
                (KeyContext::Completion, reply.completion_bindings),
                (KeyContext::Arrange, reply.arrange_bindings),
                (KeyContext::Confirm, reply.confirm_bindings),
            ]
            .into_iter()
            .flat_map(|(context, bindings)| {
                bindings.into_iter().map(move |each| bound(context, each))
            })
            .collect(),
            theme: reply.theme.into_iter().collect(),
            label,
            left,
            right,
            dividers,
            notify,
            counts,
            target,
        };
    }

    /// Takes the layouts of `reply`, and swaps the panes of each owner as the renames say: those
    /// that the screen holds alone go back, and those of the steps of the server come.
    fn apply_renamed_layouts(&mut self, reply: &GetClientConfigResponse) {
        let owners = self.owners();
        let shown: Vec<Vec<String>> = owners.iter().map(|owner| self.layouts_of(owner)).collect();
        let held = self.layouts.versions().clone();
        for (owner, names) in owners.iter().zip(&shown) {
            for name in names {
                self.layouts.follow_first(owner, name);
            }
        }
        let ahead = self.layouts.drop_ahead();
        let before = self.layouts.clone_used();
        self.apply_layouts(reply);
        let swaps: Vec<_> = owners
            .into_iter()
            .zip(shown)
            .map(|(owner, shown)| {
                let taken = ahead.iter().find(|(each, _)| *each == owner);
                let mut moves: Vec<Move> = taken
                    .into_iter()
                    .flat_map(|(_, renames)| Move::back(renames))
                    .collect();
                for name in self.layouts_of(&owner) {
                    let (version, steps) = steps_of(reply, &name);
                    let followed = self.layouts.followed(&owner, &name);
                    let known = followed.or_else(|| held.get(&name));
                    let known = known.map(LayoutVersion::as_str);
                    let renames = path(steps, known, version, &name, &shown);
                    moves.extend(renames.into_iter().map(|each| Move::of(&name, each)));
                }
                (owner, moves)
            })
            .collect();
        let after = self.layouts.clone_used();
        self.layouts.put_used(before);
        self.relayout(&swaps, |state| {
            state.layouts.put_used(after);
        });
        for (owner, _) in &swaps {
            for name in self.layouts_of(owner) {
                self.layouts.follow(owner, &name);
            }
        }
    }

    /// Takes the layouts of `reply`. A reply with no line of a layout keeps the layout.
    fn apply_layouts(&mut self, reply: &GetClientConfigResponse) {
        if !reply.layout.lines.is_empty() {
            match Layout::from_file(&layout_file(&reply.layout)) {
                Ok(layout) => {
                    self.layouts.serve_default(&reply.layout_name, layout);
                    self.layouts
                        .learn_version(&reply.layout_name, &reply.layout_version);
                }
                Err(error) => self.notice(
                    Level::Error,
                    &format!(
                        "the server sent the bad layout {}: {error}",
                        reply.layout_name
                    ),
                ),
            }
        }
        let mut worlds = WorldLayouts::new();
        for entry in &reply.world_layouts {
            match Layout::from_file(&layout_file(&entry.plan)) {
                Ok(layout) => {
                    self.layouts.learn_version(&entry.name, &entry.version);
                    worlds.insert(entry.key.clone(), (entry.name.clone(), layout));
                }
                Err(error) => self.notice(
                    Level::Error,
                    &format!(
                        "the server sent the bad layout {} for {}: {error}",
                        entry.name, entry.key
                    ),
                ),
            }
        }
        self.layouts.serve(worlds);
    }

    /// The label of `reply`, or the last one for an empty or a bad label.
    fn label_of(&mut self, reply: &GetClientConfigResponse) -> Label {
        if !reply.tab_label.is_empty() {
            match Label::parse(&reply.tab_label) {
                Ok(label) => return label,
                Err(error) => self.notice(
                    Level::Error,
                    &format!("the server sent the bad tab label: {error}"),
                ),
            }
        }
        self.configuration.label.clone()
    }

    /// The rules of when a line counts as seen of `reply`, or the last ones for no rules or a bad
    /// number.
    fn seen_rules_of(&mut self, reply: &GetClientConfigResponse) -> SeenRules {
        let Some(seen) = reply.seen.as_option() else {
            return self.sight.rules();
        };
        match IdleMinutes::try_from(i64::from(seen.idle_minutes)) {
            Ok(idle_minutes) => SeenRules {
                idle_minutes,
                terminal_focus: seen.terminal_focus,
            },
            Err(error) => {
                self.notice(
                    Level::Error,
                    &format!("the server sent the bad idle-minutes: {error}"),
                );
                self.sight.rules()
            }
        }
    }

    /// The kinds of time divider of `reply`, or the last ones for a server that sends none.
    fn dividers_of(&self, reply: &GetClientConfigResponse) -> TimeDividers {
        let kinds = reply.time_dividers.as_option();
        kinds.map_or(self.configuration.dividers, |kinds| TimeDividers {
            date: kinds.date,
            reconnect: kinds.reconnect,
        })
    }

    /// The ways of a notification of `reply`, or the last ones for a server that sends none.
    fn notify_of(&self, reply: &GetClientConfigResponse) -> Ways {
        let sent = reply.notify.as_option();
        sent.map_or(self.configuration.notify, |sent| Ways {
            notice: sent.notice,
            bell: sent.bell,
            desktop: sent.desktop,
        })
    }

    /// The readout of the editors of `reply`, or the last one for a server that sends none or a
    /// bad one.
    fn counts_of(&mut self, reply: &GetClientConfigResponse) -> EditorCounts {
        let Some(sent) = reply.editor_counts.as_option() else {
            return self.configuration.counts.clone();
        };
        let table = EditorCountsTable {
            show: Some(sent.show.clone()),
            labels: Some(sent.labels.clone()),
        };
        table.counts().unwrap_or_else(|(path, error)| {
            self.notice(
                Level::Error,
                &format!("the server sent a bad {path}: {error}"),
            );
            self.configuration.counts.clone()
        })
    }

    /// The words of a bound editor of `reply`, or the last ones for a server that sends none or a
    /// bad table.
    fn editor_target_of(&mut self, reply: &GetClientConfigResponse) -> EditorTarget {
        let Some(sent) = reply.editor_target.as_option() else {
            return self.configuration.target.clone();
        };
        let table = EditorTargetTable {
            label: Some(sent.label.clone()),
            new_page: Some(sent.new_page.clone()),
            no_target: Some(sent.no_target.clone()),
            draft_mark: Some(sent.draft_mark.clone()),
        };
        table.target().unwrap_or_else(|(path, error)| {
            self.notice(
                Level::Error,
                &format!("the server sent a bad {path}: {error}"),
            );
            self.configuration.target.clone()
        })
    }

    /// The segments of `reply`, or the last ones if one of them is bad.
    fn segments_of(&mut self, reply: &GetClientConfigResponse) -> (Vec<Segment>, Vec<Segment>) {
        let checked = Segment::check(&reply.statusline_left)
            .and_then(|left| Segment::check(&reply.statusline_right).map(|right| (left, right)));
        checked.unwrap_or_else(|error| {
            self.notice(
                Level::Error,
                &format!("the server sent a bad statusline: {error}"),
            );
            (
                self.configuration.left.clone(),
                self.configuration.right.clone(),
            )
        })
    }
}

/// The version and the steps of the layout `name` in `reply`, or no version for a layout that
/// the reply does not hold.
fn steps_of<'a>(reply: &'a GetClientConfigResponse, name: &str) -> (&'a str, &'a [LayoutStep]) {
    if let Some(entry) = reply.world_layouts.iter().find(|entry| entry.name == name) {
        (&entry.version, &entry.steps)
    } else if reply.layout_name == name {
        (&reply.layout_version, &reply.layout_steps)
    } else {
        ("", &[])
    }
}

fn bound(context: KeyContext, binding: Binding) -> KeyBinding {
    KeyBinding {
        context,
        key: binding.key,
        entry: binding.entry,
    }
}
