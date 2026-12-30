//! The keymap: a table from a key with its modifiers, a step of the mouse wheel or a key sequence,
//! to an entry of the [registry](crate::registry) and the argument that the binding gives it.

use std::sync::Arc;

use mu_config::{
    Binding, Key, KeyContext, KeyName, KeySequence, Modifiers as Held, Step, default_keys,
};
use termina::event::{KeyCode, KeyEvent, Modifiers};

use crate::registry::EntryId;

/// What a key runs: an entry, with the argument that the binding of the key gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    /// The entry.
    pub entry: EntryId,
    /// The argument of the binding, or none.
    pub arg: Option<Arc<str>>,
}

impl Bound {
    /// `entry` with the argument `arg`.
    #[must_use]
    pub fn with(entry: EntryId, arg: Option<&str>) -> Self {
        Self {
            entry,
            arg: arg.map(Arc::from),
        }
    }

    /// The argument as the text that the run of an entry takes.
    #[must_use]
    pub fn arg_text(&self) -> Option<String> {
        self.arg.as_deref().map(str::to_owned)
    }
}

impl From<EntryId> for Bound {
    /// `entry` with no argument.
    fn from(entry: EntryId) -> Self {
        Self { entry, arg: None }
    }
}

/// A key with its modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    /// The key.
    pub code: KeyCode,
    /// The modifiers held with it.
    pub modifiers: Modifiers,
}

impl Chord {
    /// `code` with no modifier.
    #[must_use]
    pub const fn plain(code: KeyCode) -> Self {
        Self {
            code,
            modifiers: Modifiers::NONE,
        }
    }

    /// Ctrl and the character `c`.
    #[must_use]
    pub const fn ctrl(c: char) -> Self {
        Self::with(KeyCode::Char(c), Modifiers::CONTROL)
    }

    /// `code` with `modifiers`.
    #[must_use]
    pub const fn with(code: KeyCode, modifiers: Modifiers) -> Self {
        Self { code, modifiers }
    }

    /// The chord of a neutral key name. Tab with Shift is [`KeyCode::BackTab`] with Shift, as
    /// the terminal reports it. A step of the wheel is no chord, so it has none: see
    /// [`Wheel::of_key`].
    #[must_use]
    pub fn of_name(name: KeyName) -> Option<Self> {
        let held = name.modifiers;
        let mut modifiers = Modifiers::NONE;
        for (on, modifier) in [
            (held.ctrl, Modifiers::CONTROL),
            (held.alt, Modifiers::ALT),
            (held.shift, Modifiers::SHIFT),
            (held.super_key, Modifiers::SUPER),
        ] {
            if on {
                modifiers |= modifier;
            }
        }
        let code = match name.key {
            Key::Char(c) => KeyCode::Char(c),
            Key::Enter => KeyCode::Enter,
            Key::Tab if held.shift => KeyCode::BackTab,
            Key::Tab => KeyCode::Tab,
            Key::Backspace => KeyCode::Backspace,
            Key::Esc => KeyCode::Escape,
            Key::Up => KeyCode::Up,
            Key::Down => KeyCode::Down,
            Key::Left => KeyCode::Left,
            Key::Right => KeyCode::Right,
            Key::Home => KeyCode::Home,
            Key::End => KeyCode::End,
            Key::PageUp => KeyCode::PageUp,
            Key::PageDown => KeyCode::PageDown,
            Key::Insert => KeyCode::Insert,
            Key::Delete => KeyCode::Delete,
            Key::F(n) => KeyCode::Function(n),
            Key::WheelUp | Key::WheelDown => return None,
        };
        Some(Self { code, modifiers })
    }

    /// The key name of the chord, the inverse of [`Chord::of_name`]. A key that no key name
    /// names, such as a media key, has none.
    #[must_use]
    pub fn name(self) -> Option<KeyName> {
        let held = Held {
            ctrl: self.modifiers.contains(Modifiers::CONTROL),
            alt: self.modifiers.contains(Modifiers::ALT),
            shift: self.modifiers.contains(Modifiers::SHIFT),
            super_key: self.modifiers.contains(Modifiers::SUPER),
        };
        let key = match self.code {
            KeyCode::Char(c) => Key::Char(c),
            KeyCode::Enter => Key::Enter,
            KeyCode::Tab | KeyCode::BackTab => Key::Tab,
            KeyCode::Backspace => Key::Backspace,
            KeyCode::Escape => Key::Esc,
            KeyCode::Up => Key::Up,
            KeyCode::Down => Key::Down,
            KeyCode::Left => Key::Left,
            KeyCode::Right => Key::Right,
            KeyCode::Home => Key::Home,
            KeyCode::End => Key::End,
            KeyCode::PageUp => Key::PageUp,
            KeyCode::PageDown => Key::PageDown,
            KeyCode::Insert => Key::Insert,
            KeyCode::Delete => Key::Delete,
            KeyCode::Function(n) => Key::F(n),
            _ => return None,
        };
        Some(KeyName {
            modifiers: held,
            key,
        })
    }

    /// The chord that a binding of `key` has. An uppercase letter is its lowercase letter with
    /// Shift, and Tab with Shift is [`KeyCode::BackTab`].
    #[must_use]
    pub fn of_key(key: &KeyEvent) -> Self {
        let mut modifiers = key.modifiers;
        let code = match key.code {
            KeyCode::Char(c) if c.is_uppercase() => {
                let mut lower = c.to_lowercase();
                match (lower.next(), lower.next()) {
                    (Some(lower), None) => {
                        modifiers |= Modifiers::SHIFT;
                        KeyCode::Char(lower)
                    }
                    _ => key.code,
                }
            }
            KeyCode::Tab if modifiers.contains(Modifiers::SHIFT) => KeyCode::BackTab,
            code => code,
        };
        Self { code, modifiers }
    }
}

/// The entries that a key with modifiers never takes from the same key with no modifier. So
/// Shift+Up and Ctrl+Up reach the editor, and only plain Up and Down, and Ctrl+P and Ctrl+N, walk
/// the history.
const NO_FALLBACK: [&str; 2] = ["history-prev", "history-next"];

/// The key names of the keys of the entry `name` in `keymap`, and then the names of its wheel
/// steps, each in the order of the binds.
pub(crate) fn key_names(keymap: &Keymap, name: &str) -> impl Iterator<Item = String> {
    let entry = EntryId::named(name);
    let keys: Vec<String> = entry
        .map_or_default(|entry| keymap.keys_of(entry))
        .into_iter()
        .filter_map(|(chord, _)| chord.name())
        .map(|name| name.to_string())
        .collect();
    let steps: Vec<String> = entry
        .map_or_default(|entry| keymap.wheel_of(entry))
        .into_iter()
        .map(|(step, _)| step.name().to_owned())
        .collect();
    keys.into_iter().chain(steps)
}

/// The key name of the first key of the entry `name` in `keymap`, or else the name of its first
/// wheel step.
pub(crate) fn first_key(keymap: &Keymap, name: &str) -> Option<String> {
    key_names(keymap, name).next()
}

/// One step of the mouse wheel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wheel {
    /// A step up, away from the user.
    Up,
    /// A step down, toward the user.
    Down,
}

impl Wheel {
    /// The step of the key `key`, if it is a key of the wheel.
    #[must_use]
    pub const fn of_key(key: Key) -> Option<Self> {
        match key {
            Key::WheelUp => Some(Self::Up),
            Key::WheelDown => Some(Self::Down),
            _ => None,
        }
    }

    /// The key name of the step, which the entry view shows.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Up => "wheel-up",
            Self::Down => "wheel-down",
        }
    }
}

/// What a key does to a key sequence: see [`Keymap::next`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// The key ends a sequence, which runs the entry with the argument of the binding.
    Run(Bound),
    /// The key goes on with a sequence, as this step of it.
    Wait(Step),
    /// No sequence goes on with the key.
    Stop,
}

/// What a next step of a waiting sequence leads to: see [`Keymap::hint`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hint {
    /// The step ends a sequence that runs this entry with this argument.
    Entry(Bound),
    /// The step goes on with the sequences of these entries.
    Under(Vec<EntryId>),
}

/// The table from a [`Chord`], a [`Wheel`] step or a key sequence to a [`Bound`]. In the
/// panes, a key for which [`Keymap::get`] gives no entry goes to the pose editor, unless
/// [`Keymap::silences`] holds for it. In arrange mode, it does nothing.
#[derive(Clone, Debug)]
pub struct Keymap {
    entries: Vec<(Chord, Bound)>,
    /// The chords that a layer binds to `none`: each runs nothing and reaches no editor.
    silent: Vec<Chord>,
    wheel: Vec<(Wheel, Bound)>,
    sequences: Vec<(KeySequence, Bound)>,
}

impl Keymap {
    /// A keymap with no entry.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            entries: Vec::new(),
            silent: Vec::new(),
            wheel: Vec::new(),
            sequences: Vec::new(),
        }
    }

    /// Maps the key sequence `sequence` of two or more steps to `bound`, in place of an earlier
    /// binding of the same sequence. A sequence of one key binds its chord or its wheel step.
    pub fn bind_sequence(&mut self, sequence: KeySequence, bound: impl Into<Bound>) {
        let bound = bound.into();
        if let Some(name) = sequence.single() {
            match (Wheel::of_key(name.key), Chord::of_name(name)) {
                (Some(step), _) => self.bind_wheel(step, bound),
                (None, Some(chord)) => self.bind(chord, bound),
                (None, None) => {}
            }
            return;
        }
        match self
            .sequences
            .iter_mut()
            .find(|(each, _)| *each == sequence)
        {
            Some(held) => held.1 = bound,
            None => self.sequences.push((sequence, bound)),
        }
    }

    /// Each key sequence of two or more steps and what it runs, in the order of the binds.
    pub fn sequences(&self) -> impl Iterator<Item = (&KeySequence, &Bound)> + '_ {
        self.sequences
            .iter()
            .map(|(sequence, bound)| (sequence, bound))
    }

    /// The key sequences of two or more steps bound to `entry`, each with the argument of its
    /// binding, in the order of the binds.
    #[must_use]
    pub fn sequences_of(&self, entry: EntryId) -> Vec<(&KeySequence, Option<&str>)> {
        self.sequences
            .iter()
            .filter(|(_, each)| each.entry == entry)
            .map(|(sequence, bound)| (sequence, bound.arg.as_deref()))
            .collect()
    }

    /// What `key` does after the steps `waiting`. With no waiting step, only a key whose exact
    /// chord is the first step of a sequence gives [`Next::Wait`]. A later step tries the exact
    /// chord, then the same key with no modifier. Ctrl+C and Ctrl+D have no such fallback, so
    /// each ends a wait and does not run the sequence of `c` or `d`.
    #[must_use]
    pub fn next(&self, waiting: &[Step], key: &KeyEvent) -> Next {
        let Some(step) = self.step_of(waiting, key) else {
            return Next::Stop;
        };
        self.sequence_at(waiting, step)
            .map_or(Next::Wait(step), |(_, bound)| Next::Run(bound.clone()))
    }

    /// The sequence that `key` after the steps `waiting` runs, when [`Self::next`] gives
    /// [`Next::Run`].
    #[must_use]
    pub fn run_by(&self, waiting: &[Step], key: &KeyEvent) -> Option<&KeySequence> {
        let step = self.step_of(waiting, key)?;
        self.sequence_at(waiting, step)
            .map(|(sequence, _)| sequence)
    }

    /// The step that `key` makes after the steps `waiting`, as [`Self::next`] describes.
    fn step_of(&self, waiting: &[Step], key: &KeyEvent) -> Option<Step> {
        let exact = Chord::of_key(key);
        let plain = Chord::plain(exact.code);
        self.next_step(waiting, exact).or_else(|| {
            (!waiting.is_empty() && exact != Chord::ctrl('c') && exact != Chord::ctrl('d'))
                .then(|| self.next_step(waiting, plain))
                .flatten()
        })
    }

    /// The bound sequence that the steps `waiting` and then `step` make whole.
    fn sequence_at(&self, waiting: &[Step], step: Step) -> Option<&(KeySequence, Bound)> {
        let place = waiting.len();
        self.sequences.iter().find(|(sequence, _)| {
            let steps = sequence.steps();
            steps.len() == place + 1 && steps.starts_with(waiting) && steps[place] == step
        })
    }

    /// The step of a sequence after `waiting` whose key is `chord`.
    fn next_step(&self, waiting: &[Step], chord: Chord) -> Option<Step> {
        let place = waiting.len();
        self.sequences.iter().find_map(|(sequence, _)| {
            let steps = sequence.steps();
            let step = *steps.get(place)?;
            let matches = steps.starts_with(waiting)
                && matches!(step, Step::Key(name) if Chord::of_name(name) == Some(chord));
            matches.then_some(step)
        })
    }

    /// Each next step of the sequences after `waiting`, in the order of the binds, with what it
    /// leads to.
    #[must_use]
    pub fn hint(&self, waiting: &[Step]) -> Vec<(Step, Hint)> {
        let place = waiting.len();
        let mut hint: Vec<(Step, Hint)> = Vec::new();
        for (sequence, bound) in &self.sequences {
            let steps = sequence.steps();
            if steps.len() <= place || !steps.starts_with(waiting) {
                continue;
            }
            let step = steps[place];
            let ends = steps.len() == place + 1;
            match hint.iter_mut().find(|(each, _)| *each == step) {
                Some((_, Hint::Under(entries))) if !ends => entries.push(bound.entry),
                Some(_) => {}
                None if ends => hint.push((step, Hint::Entry(bound.clone()))),
                None => hint.push((step, Hint::Under(vec![bound.entry]))),
            }
        }
        hint
    }

    /// Removes each binding that clashes with `sequence`: a chord or a sequence that is the
    /// first steps of the other.
    fn unbind_clashes(&mut self, sequence: &KeySequence) {
        self.sequences
            .retain(|(each, _)| !each.clashes_with(sequence));
        let kept = |chord: &Chord| {
            chord
                .name()
                .is_none_or(|name| !KeySequence::from(name).clashes_with(sequence))
        };
        self.entries.retain(|(chord, _)| kept(chord));
        self.silent.retain(kept);
    }

    /// Maps the wheel step `step` to `bound`, in place of an earlier binding of the same step.
    pub fn bind_wheel(&mut self, step: Wheel, bound: impl Into<Bound>) {
        let bound = bound.into();
        match self.wheel.iter_mut().find(|(each, _)| *each == step) {
            Some(held) => held.1 = bound,
            None => self.wheel.push((step, bound)),
        }
    }

    /// Removes the binding of the wheel step `step`, so that the step does nothing.
    fn unbind_wheel(&mut self, step: Wheel) {
        self.wheel.retain(|(each, _)| *each != step);
    }

    /// Each wheel step and what it runs, in the order of the binds.
    pub fn wheels(&self) -> impl Iterator<Item = (Wheel, &Bound)> + '_ {
        self.wheel.iter().map(|(step, bound)| (*step, bound))
    }

    /// What the wheel step `step` runs.
    #[must_use]
    pub fn wheel(&self, step: Wheel) -> Option<Bound> {
        self.wheel
            .iter()
            .find(|(each, _)| *each == step)
            .map(|(_, bound)| bound.clone())
    }

    /// The entry of each chord and each wheel step, the chords first.
    pub fn bindings(&self) -> impl Iterator<Item = EntryId> + '_ {
        self.entries
            .iter()
            .map(|(_, bound)| bound.entry)
            .chain(self.wheel.iter().map(|(_, bound)| bound.entry))
    }

    /// The chords bound to `entry`, each with the argument of its binding, in the order of the
    /// binds.
    #[must_use]
    pub fn keys_of(&self, entry: EntryId) -> Vec<(Chord, Option<&str>)> {
        self.entries
            .iter()
            .filter(|(_, each)| each.entry == entry)
            .map(|(chord, bound)| (*chord, bound.arg.as_deref()))
            .collect()
    }

    /// The wheel steps bound to `entry`, each with the argument of its binding, in the order of
    /// the binds.
    #[must_use]
    pub fn wheel_of(&self, entry: EntryId) -> Vec<(Wheel, Option<&str>)> {
        self.wheel
            .iter()
            .filter(|(_, each)| each.entry == entry)
            .map(|(step, bound)| (*step, bound.arg.as_deref()))
            .collect()
    }

    /// Each chord and what it runs, in the order of the binds.
    pub fn chords(&self) -> impl Iterator<Item = (Chord, &Bound)> + '_ {
        self.entries.iter().map(|(chord, bound)| (*chord, bound))
    }

    /// Maps `chord` to `bound`, in place of an earlier binding of the same chord.
    pub fn bind(&mut self, chord: Chord, bound: impl Into<Bound>) {
        let bound = bound.into();
        self.silent.retain(|each| *each != chord);
        match self.entries.iter_mut().find(|(each, _)| *each == chord) {
            Some(held) => held.1 = bound,
            None => self.entries.push((chord, bound)),
        }
    }

    /// The default keymap of `context`: each key that the file of the default keys binds in it, in
    /// the order of the file.
    #[must_use]
    pub fn default_of(context: KeyContext) -> Self {
        let mut keymap = Self::empty();
        for (sequence, entry, arg) in default_keys().of(context) {
            keymap.bind_sequence(sequence.clone(), Bound::with(EntryId::of(entry), arg));
        }
        keymap
    }

    /// The default keymap of arrange mode.
    #[must_use]
    pub fn arrange() -> Self {
        Self::default_of(KeyContext::Arrange)
    }

    /// The default keymap of the completion menu. A printable character goes to the editor, and
    /// the menu ranks again. Each other key with no entry closes the menu.
    #[must_use]
    pub fn completion() -> Self {
        Self::default_of(KeyContext::Completion)
    }

    /// The default keymap of the modal context.
    #[must_use]
    pub fn modal() -> Self {
        Self::default_of(KeyContext::Modal)
    }

    /// The default keymap of `context` with each binding in place of the default of its key. Each
    /// key of `shadowed`, a key that a later layer replaced, first removes each default that
    /// clashes with it. A binding then removes each default that clashes with it. In each context,
    /// a key bound to [`Binding::None`] is silent, so it runs nothing: it does not fall back to
    /// the key with no modifier, and in the completion menu it does not close the menu. A wheel
    /// step or a key sequence bound to [`Binding::None`] loses its binding, so it does nothing.
    #[must_use]
    pub fn with_bindings(
        context: KeyContext,
        shadowed: &[KeySequence],
        bindings: &[(KeySequence, Binding)],
    ) -> Self {
        let mut keymap = Self::default_of(context);
        for sequence in shadowed {
            keymap.unbind_clashes(sequence);
        }
        for (sequence, binding) in bindings {
            keymap.unbind_clashes(sequence);
            let bound = match binding {
                Binding::None => None,
                Binding::Entry { name, arg } => {
                    Some(Bound::with(EntryId::of(name), arg.as_deref()))
                }
            };
            let Some(name) = sequence.single() else {
                match bound {
                    None => keymap.sequences.retain(|(each, _)| each != sequence),
                    Some(bound) => keymap.bind_sequence(sequence.clone(), bound),
                }
                continue;
            };
            if let Some(step) = Wheel::of_key(name.key) {
                match bound {
                    None => keymap.unbind_wheel(step),
                    Some(bound) => keymap.bind_wheel(step, bound),
                }
                continue;
            }
            let Some(chord) = Chord::of_name(name) else {
                continue;
            };
            match bound {
                None => keymap.silence(chord),
                Some(bound) => keymap.bind(chord, bound),
            }
        }
        keymap
    }

    /// What `key` runs. An uppercase letter is looked up as its lowercase letter with Shift, and
    /// Tab with Shift as [`KeyCode::BackTab`]. A key with modifiers and no binding of its own
    /// takes the binding of the same key with no modifier.
    #[must_use]
    pub fn get(&self, key: &KeyEvent) -> Option<Bound> {
        let chord = Chord::of_key(key);
        if self.silent.contains(&chord) {
            return None;
        }
        self.find(chord).or_else(|| {
            self.find(Chord::plain(key.code))
                .filter(|bound| !NO_FALLBACK.contains(&bound.entry.entry().name))
        })
    }

    /// Whether `key` is bound to `none`, or has no entry of its own and takes `none` from the
    /// same key with no modifier, as [`Keymap::get`] reads it. Such a key runs nothing and
    /// reaches no editor.
    #[must_use]
    pub fn silences(&self, key: &KeyEvent) -> bool {
        let chord = Chord::of_key(key);
        self.silent.contains(&chord)
            || (self.find(chord).is_none() && self.silent.contains(&Chord::plain(key.code)))
    }

    /// Whether `key` itself is bound to `none`, with no fallback to the same key with no
    /// modifier, as [`Keymap::get_exact`] reads it.
    #[must_use]
    pub fn silences_exact(&self, key: &KeyEvent) -> bool {
        self.silent.contains(&Chord::of_key(key))
    }

    /// Maps `chord` to nothing, in place of an earlier entry of the same chord.
    fn silence(&mut self, chord: Chord) {
        self.entries.retain(|(each, _)| *each != chord);
        if !self.silent.contains(&chord) {
            self.silent.push(chord);
        }
    }

    /// What exactly `key` runs, with no fallback to the same key with no modifier. An uppercase
    /// letter and Shift+Tab are read as in [`Keymap::get`].
    #[must_use]
    pub fn get_exact(&self, key: &KeyEvent) -> Option<Bound> {
        self.find(Chord::of_key(key))
    }

    fn find(&self, chord: Chord) -> Option<Bound> {
        self.entries
            .iter()
            .find(|(each, _)| *each == chord)
            .map(|(_, bound)| bound.clone())
    }
}

impl Default for Keymap {
    /// The default keymap of the panes.
    fn default() -> Self {
        Self::default_of(KeyContext::Panes)
    }
}
