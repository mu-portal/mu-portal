//! The keymap: a table from a key with its modifiers, a step of the mouse wheel or a key sequence,
//! to an entry of the [registry](crate::registry).

use mu_config::{
    Binding, Key, KeyContext, KeyName, KeySequence, Modifiers as Held, Step, default_keys,
};
use termina::event::{KeyCode, KeyEvent, Modifiers};

use crate::registry::EntryId;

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The key ends a sequence, which runs the entry.
    Run(EntryId),
    /// The key goes on with a sequence, as this step of it.
    Wait(Step),
    /// No sequence goes on with the key.
    Stop,
}

/// What a next step of a waiting sequence leads to: see [`Keymap::hint`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hint {
    /// The step ends a sequence that runs this entry.
    Entry(EntryId),
    /// The step goes on with the sequences of these entries.
    Under(Vec<EntryId>),
}

/// The table from a [`Chord`], a [`Wheel`] step or a key sequence to an [`EntryId`]. In the
/// panes, a key for which [`Keymap::get`] gives no entry goes to the pose editor, unless
/// [`Keymap::silences`] holds for it. In arrange mode, it does nothing.
#[derive(Clone, Debug)]
pub struct Keymap {
    entries: Vec<(Chord, EntryId)>,
    /// The chords that a layer binds to `none`: each runs nothing and reaches no editor.
    silent: Vec<Chord>,
    wheel: Vec<(Wheel, EntryId)>,
    sequences: Vec<(KeySequence, EntryId)>,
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

    /// Maps the key sequence `sequence` of two or more steps to `entry`, in place of an earlier
    /// entry of the same sequence. A sequence of one key binds its chord or its wheel step.
    pub fn bind_sequence(&mut self, sequence: KeySequence, entry: EntryId) {
        if let Some(name) = sequence.single() {
            match (Wheel::of_key(name.key), Chord::of_name(name)) {
                (Some(step), _) => self.bind_wheel(step, entry),
                (None, Some(chord)) => self.bind(chord, entry),
                (None, None) => {}
            }
            return;
        }
        match self
            .sequences
            .iter_mut()
            .find(|(each, _)| *each == sequence)
        {
            Some(bound) => bound.1 = entry,
            None => self.sequences.push((sequence, entry)),
        }
    }

    /// Each key sequence of two or more steps and its entry, in the order of the binds.
    pub fn sequences(&self) -> impl Iterator<Item = (&KeySequence, EntryId)> + '_ {
        self.sequences
            .iter()
            .map(|(sequence, entry)| (sequence, *entry))
    }

    /// The key sequences of two or more steps bound to `entry`, in the order of the binds.
    #[must_use]
    pub fn sequences_of(&self, entry: EntryId) -> Vec<&KeySequence> {
        self.sequences
            .iter()
            .filter(|(_, each)| *each == entry)
            .map(|(sequence, _)| sequence)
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
            .map_or(Next::Wait(step), |(_, entry)| Next::Run(*entry))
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
    fn sequence_at(&self, waiting: &[Step], step: Step) -> Option<&(KeySequence, EntryId)> {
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
        for (sequence, entry) in &self.sequences {
            let steps = sequence.steps();
            if steps.len() <= place || !steps.starts_with(waiting) {
                continue;
            }
            let step = steps[place];
            let ends = steps.len() == place + 1;
            match hint.iter_mut().find(|(each, _)| *each == step) {
                Some((_, Hint::Under(entries))) if !ends => entries.push(*entry),
                Some(_) => {}
                None if ends => hint.push((step, Hint::Entry(*entry))),
                None => hint.push((step, Hint::Under(vec![*entry]))),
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

    /// Maps the wheel step `step` to `entry`, in place of an earlier entry of the same step.
    pub fn bind_wheel(&mut self, step: Wheel, entry: EntryId) {
        match self.wheel.iter_mut().find(|(each, _)| *each == step) {
            Some(bound) => bound.1 = entry,
            None => self.wheel.push((step, entry)),
        }
    }

    /// Removes the binding of the wheel step `step`, so that the step does nothing.
    fn unbind_wheel(&mut self, step: Wheel) {
        self.wheel.retain(|(each, _)| *each != step);
    }

    /// Each wheel step and its entry, in the order of the binds.
    pub fn wheels(&self) -> impl Iterator<Item = (Wheel, EntryId)> + '_ {
        self.wheel.iter().copied()
    }

    /// The entry of the wheel step `step`.
    #[must_use]
    pub fn wheel(&self, step: Wheel) -> Option<EntryId> {
        self.wheel
            .iter()
            .find(|(each, _)| *each == step)
            .map(|(_, entry)| *entry)
    }

    /// The entry of each chord and each wheel step, the chords first.
    pub fn bindings(&self) -> impl Iterator<Item = EntryId> + '_ {
        self.entries
            .iter()
            .map(|(_, entry)| *entry)
            .chain(self.wheel.iter().map(|(_, entry)| *entry))
    }

    /// The chords bound to `entry`, in the order of the binds.
    #[must_use]
    pub fn keys_of(&self, entry: EntryId) -> Vec<Chord> {
        self.entries
            .iter()
            .filter(|(_, each)| *each == entry)
            .map(|(chord, _)| *chord)
            .collect()
    }

    /// The wheel steps bound to `entry`, in the order of the binds.
    #[must_use]
    pub fn wheel_of(&self, entry: EntryId) -> Vec<Wheel> {
        self.wheel
            .iter()
            .filter(|(_, each)| *each == entry)
            .map(|(step, _)| *step)
            .collect()
    }

    /// Each chord and its entry, in the order of the binds.
    pub fn chords(&self) -> impl Iterator<Item = (Chord, EntryId)> + '_ {
        self.entries.iter().copied()
    }

    /// Maps `chord` to `entry`, in place of an earlier entry of the same chord.
    pub fn bind(&mut self, chord: Chord, entry: EntryId) {
        self.silent.retain(|each| *each != chord);
        match self.entries.iter_mut().find(|(each, _)| *each == chord) {
            Some(bound) => bound.1 = entry,
            None => self.entries.push((chord, entry)),
        }
    }

    /// The default keymap of `context`: each key that the file of the default keys binds in it, in
    /// the order of the file.
    #[must_use]
    pub fn default_of(context: KeyContext) -> Self {
        let mut keymap = Self::empty();
        for (sequence, entry) in default_keys().of(context) {
            keymap.bind_sequence(sequence.clone(), EntryId::of(entry));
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
            let Some(name) = sequence.single() else {
                match binding {
                    Binding::None => keymap.sequences.retain(|(each, _)| each != sequence),
                    Binding::Entry(entry) => {
                        keymap.bind_sequence(sequence.clone(), EntryId::of(entry));
                    }
                }
                continue;
            };
            if let Some(step) = Wheel::of_key(name.key) {
                match binding {
                    Binding::None => keymap.unbind_wheel(step),
                    Binding::Entry(entry) => keymap.bind_wheel(step, EntryId::of(entry)),
                }
                continue;
            }
            let Some(chord) = Chord::of_name(name) else {
                continue;
            };
            match binding {
                Binding::None => keymap.silence(chord),
                Binding::Entry(entry) => keymap.bind(chord, EntryId::of(entry)),
            }
        }
        keymap
    }

    /// The entry of `key`. An uppercase letter is looked up as its lowercase letter with Shift,
    /// and Tab with Shift as [`KeyCode::BackTab`]. A key with modifiers and no entry of its own
    /// takes the entry of the same key with no modifier.
    #[must_use]
    pub fn get(&self, key: &KeyEvent) -> Option<EntryId> {
        let chord = Chord::of_key(key);
        if self.silent.contains(&chord) {
            return None;
        }
        self.find(chord).or_else(|| {
            self.find(Chord::plain(key.code))
                .filter(|entry| !NO_FALLBACK.contains(&entry.entry().name))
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

    /// The entry of exactly `key`, with no fallback to the same key with no modifier. An
    /// uppercase letter and Shift+Tab are read as in [`Keymap::get`].
    #[must_use]
    pub fn get_exact(&self, key: &KeyEvent) -> Option<EntryId> {
        self.find(Chord::of_key(key))
    }

    fn find(&self, chord: Chord) -> Option<EntryId> {
        self.entries
            .iter()
            .find(|(each, _)| *each == chord)
            .map(|(_, entry)| *entry)
    }
}

impl Default for Keymap {
    /// The default keymap of the panes.
    fn default() -> Self {
        Self::default_of(KeyContext::Panes)
    }
}
