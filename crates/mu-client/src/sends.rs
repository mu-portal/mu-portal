//! The queue of the sends: the order of the texts that a client sends to each world. It does
//! no IO, so a client makes each send that it releases, and reports the answer.

use std::collections::{BTreeMap, VecDeque};

use crate::{ClientError, NamedWorld, WorldId};

/// The identity of a send. The queue counts it up, so no two sends of one queue have the same
/// identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SendId(u64);

/// One text for one world, with its identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Send {
    id: SendId,
    world: NamedWorld,
    text: String,
}

impl Send {
    /// The identity of the send.
    #[must_use]
    pub const fn id(&self) -> SendId {
        self.id
    }

    /// The world of the send, with the name and the id that the queue holds for it.
    #[must_use]
    pub const fn world(&self) -> &NamedWorld {
        &self.world
    }

    /// The text of the send.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The text of the send, which a client gives back to the person.
    #[must_use]
    pub fn into_text(self) -> String {
        self.text
    }
}

/// The answer to one send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendAnswer {
    /// The server took the text. The number is the number of its event in the journal, or none
    /// if a hook gagged the line.
    Taken(Option<u64>),
    /// The server refused the text, or the call failed or got no answer in time.
    Refused(ClientError),
}

/// What the queue gives for an answer.
#[derive(Debug, PartialEq, Eq)]
pub enum Answered {
    /// The next send of the world, to make now.
    Release(Send),
    /// The refused send and each send that waited behind it, in order.
    GiveBack(Vec<Send>),
    /// Nothing: no send of the world waits, or the queue did not release the answered send.
    Nothing,
}

/// The sends of each world. The first send of a world is released: the client makes it, and
/// the sends behind it wait for its answer.
#[derive(Debug, Default)]
pub struct Sends {
    next: u64,
    worlds: BTreeMap<WorldId, VecDeque<Send>>,
}

impl Sends {
    /// A queue with no send.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `texts` for `world`, in order. Gives the send to make now: the first one, if no
    /// send of the world was released.
    pub fn add(
        &mut self,
        world: &NamedWorld,
        texts: impl IntoIterator<Item = String>,
    ) -> Option<Send> {
        let queue = self.worlds.entry(world.id()).or_default();
        let idle = queue.is_empty();
        for text in texts {
            self.next += 1;
            queue.push_back(Send {
                id: SendId(self.next),
                world: world.clone(),
                text,
            });
        }
        let released = queue.front().cloned().filter(|_| idle);
        if queue.is_empty() {
            self.worlds.remove(&world.id());
        }
        released
    }

    /// The identity of the send that [`Self::add`] took last.
    #[must_use]
    pub const fn last_id(&self) -> SendId {
        SendId(self.next)
    }

    /// Takes the answer `answer` to the send `id`. An answer to a send that is not the released
    /// send of its world changes nothing.
    pub fn answered(&mut self, id: SendId, answer: &SendAnswer) -> Answered {
        let Some((world, queue)) = self
            .worlds
            .iter_mut()
            .find(|(_, queue)| queue.front().is_some_and(|send| send.id == id))
        else {
            return Answered::Nothing;
        };
        let world = *world;
        let answered = match answer {
            SendAnswer::Taken(_) => {
                queue.pop_front();
                queue
                    .front()
                    .cloned()
                    .map_or(Answered::Nothing, Answered::Release)
            }
            SendAnswer::Refused(_) => Answered::GiveBack(queue.drain(..).collect()),
        };
        if queue.is_empty() {
            self.worlds.remove(&world);
        }
        answered
    }

    /// Gives each send of the world of `world` the name of `world`.
    pub fn rename(&mut self, world: &NamedWorld) {
        for send in self.worlds.get_mut(&world.id()).into_iter().flatten() {
            send.world = world.clone();
        }
    }

    /// Gives each send of the world `from` the world `to`, in order and before the sends that
    /// `to` holds. The released send of `from` is then the released send of `to`, so the sends of
    /// `to` wait for its answer. The caller makes sure that `to` has no released send: such a send
    /// would go to the server a second time.
    pub fn move_world(&mut self, from: WorldId, to: &NamedWorld) {
        let Some(mut moved) = self.worlds.remove(&from) else {
            return;
        };
        for send in &mut moved {
            send.world = to.clone();
        }
        let queue = self.worlds.entry(to.id()).or_default();
        moved.append(queue);
        *queue = moved;
    }

    /// Gives back the sends that wait behind each released send, by world and in order. Each
    /// released send stays until its answer.
    pub fn lost(&mut self) -> Vec<(WorldId, Vec<Send>)> {
        self.worlds
            .iter_mut()
            .filter(|(_, queue)| queue.len() > 1)
            .map(|(world, queue)| (*world, queue.drain(1..).collect()))
            .collect()
    }

    /// The count of the sends of `world` that wait behind its released send.
    #[must_use]
    pub fn waiting(&self, world: WorldId) -> usize {
        self.worlds
            .get(&world)
            .map_or(0, |queue| queue.len().saturating_sub(1))
    }

    /// The count of the sends of all the worlds: the released ones and the ones that wait.
    #[must_use]
    pub fn len(&self) -> usize {
        self.worlds.values().map(VecDeque::len).sum()
    }

    /// Whether the queue holds no send.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.worlds.is_empty()
    }

    /// The released send of `world`, which has no answer yet.
    #[must_use]
    pub fn released(&self, world: WorldId) -> Option<&Send> {
        self.worlds.get(&world).and_then(VecDeque::front)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{HashMap, HashSet};

    use proptest::prelude::*;

    use super::*;
    use crate::Code;

    const A: WorldId = WorldId::from_number(1);
    const B: WorldId = WorldId::from_number(2);

    /// The world `id` with a name.
    fn named(id: WorldId) -> NamedWorld {
        NamedWorld::new(id, if id == A { "alpha/aria" } else { "beta/bryn" })
    }

    fn texts(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|text| (*text).to_owned()).collect()
    }

    fn refused() -> SendAnswer {
        SendAnswer::Refused(ClientError::Failed {
            code: Code::Unavailable,
            message: "gone".to_owned(),
        })
    }

    fn text_of(answered: Answered) -> String {
        match answered {
            Answered::Release(send) => send.into_text(),
            other => panic!("not a release: {other:?}"),
        }
    }

    fn texts_of(sends: Vec<Send>) -> Vec<String> {
        sends.into_iter().map(Send::into_text).collect()
    }

    fn given_back(answered: Answered) -> Vec<String> {
        match answered {
            Answered::GiveBack(sends) => texts_of(sends),
            other => panic!("not a give back: {other:?}"),
        }
    }

    /// Reports that the server took the released send of `world`.
    fn take(sends: &mut Sends, world: WorldId) -> Answered {
        let id = sends.released(world).expect("a released send").id();
        sends.answered(id, &SendAnswer::Taken(None))
    }

    /// Reports that the server refused the released send of `world`.
    fn refuse(sends: &mut Sends, world: WorldId) -> Answered {
        let id = sends.released(world).expect("a released send").id();
        sends.answered(id, &refused())
    }

    #[test]
    fn two_sends_of_one_world() {
        let mut sends = Sends::new();
        let one = sends.add(&named(A), texts(&["one"])).map(Send::into_text);
        let two = sends.add(&named(A), texts(&["two"]));
        assert_eq!((one.as_deref(), two), (Some("one"), None));
        assert_eq!(text_of(take(&mut sends, A)), "two");
    }

    #[test]
    fn a_send_that_waits_takes_another_name() {
        let mut sends = Sends::new();
        sends.add(&named(A), texts(&["one", "two"]));
        let cara = NamedWorld::new(A, "alpha/cara");
        sends.rename(&cara);
        let Answered::Release(next) = take(&mut sends, A) else {
            panic!("no release");
        };
        assert_eq!((next.world(), next.text()), (&cara, "two"));
    }

    #[test]
    fn a_text_after_a_move_waits_for_the_released_send() {
        let mut sends = Sends::new();
        sends.add(&named(A), texts(&["one"]));
        let moved = NamedWorld::new(B, "alpha/aria");
        sends.move_world(A, &moved);
        let two = sends.add(&moved, texts(&["two"]));
        assert_eq!((two, sends.waiting(B), sends.released(A)), (None, 1, None));
        let Answered::Release(next) = take(&mut sends, B) else {
            panic!("no release");
        };
        assert_eq!((next.world(), next.text()), (&moved, "two"));
    }

    #[test]
    fn several_texts_in_one_add() {
        let mut sends = Sends::new();
        let first = sends.add(&named(A), texts(&["one", "two", "three"]));
        let next = [take(&mut sends, A), take(&mut sends, A)].map(text_of);
        assert_eq!(
            (first.map(Send::into_text), next),
            (
                Some("one".to_owned()),
                ["two".to_owned(), "three".to_owned()]
            )
        );
    }

    #[test]
    fn a_send_to_another_world_goes_at_once() {
        let mut sends = Sends::new();
        sends.add(&named(A), texts(&["before"]));
        assert_eq!(
            sends
                .add(&named(B), texts(&["one"]))
                .map(Send::into_text)
                .as_deref(),
            Some("one")
        );
    }

    #[test]
    fn the_count_of_the_sends_that_wait() {
        let mut sends = Sends::new();
        sends.add(&named(A), texts(&["one", "two", "three"]));
        let before = sends.waiting(A);
        for _ in 0..3 {
            take(&mut sends, A);
        }
        assert_eq!((before, sends.waiting(A), sends.released(A)), (2, 0, None));
    }

    #[test]
    fn two_sends_with_the_same_text_differ() {
        let mut sends = Sends::new();
        let first = sends.add(&named(A), texts(&["one"])).unwrap();
        sends.add(&named(A), texts(&["one"]));
        let Answered::Release(second) = sends.answered(first.id(), &SendAnswer::Taken(None)) else {
            panic!("the second send is not released");
        };
        assert_ne!(first.id(), second.id());
    }

    #[test]
    fn an_answer_for_a_send_that_waits_changes_nothing() {
        let mut sends = Sends::new();
        let one = sends.add(&named(A), texts(&["one"])).unwrap();
        sends.add(&named(A), texts(&["two"]));
        let two = SendId(one.id().0 + 1);
        assert_eq!(
            sends.answered(two, &SendAnswer::Taken(None)),
            Answered::Nothing
        );
        assert_eq!(sends.released(A), Some(&one));
    }

    #[test]
    fn a_second_answer_changes_nothing() {
        let mut sends = Sends::new();
        let one = sends.add(&named(A), texts(&["one", "two"])).unwrap();
        let Answered::Release(two) = sends.answered(one.id(), &SendAnswer::Taken(None)) else {
            panic!("two is not released");
        };
        assert_eq!(
            sends.answered(one.id(), &SendAnswer::Taken(None)),
            Answered::Nothing
        );
        assert_eq!(sends.released(A), Some(&two));
    }

    #[test]
    fn a_refused_send_gives_back_the_sends_behind_it() {
        let mut sends = Sends::new();
        sends.add(&named(A), texts(&["one", "two", "three"]));
        take(&mut sends, A);
        assert_eq!(given_back(refuse(&mut sends, A)), ["two", "three"]);
        assert_eq!((sends.released(A), sends.waiting(A)), (None, 0));
    }

    #[test]
    fn a_refusal_leaves_another_world() {
        let mut sends = Sends::new();
        sends.add(&named(A), texts(&["a1"]));
        sends.add(&named(B), texts(&["b1", "b2"]));
        assert_eq!(given_back(refuse(&mut sends, A)), ["a1"]);
        assert_eq!(text_of(take(&mut sends, B)), "b2");
    }

    #[test]
    fn a_send_after_a_refusal_goes_at_once() {
        let mut sends = Sends::new();
        sends.add(&named(A), texts(&["one"]));
        refuse(&mut sends, A);
        assert_eq!(
            sends
                .add(&named(A), texts(&["next"]))
                .map(Send::into_text)
                .as_deref(),
            Some("next")
        );
    }

    #[test]
    fn a_lost_stream_gives_back_the_sends_that_wait() {
        let mut sends = Sends::new();
        sends.add(&named(A), texts(&["one", "two", "three"]));
        sends.add(&named(B), texts(&["b1"]));
        let lost: Vec<(WorldId, Vec<String>)> = sends
            .lost()
            .into_iter()
            .map(|(world, sends)| (world, texts_of(sends)))
            .collect();
        assert_eq!(lost, [(A, texts(&["two", "three"]))]);
        let released = [A, B].map(|world| sends.released(world).map(Send::text));
        assert_eq!(released, [Some("one"), Some("b1")]);
    }

    #[test]
    fn a_refusal_after_the_stream_ended() {
        let mut sends = Sends::new();
        sends.add(&named(A), texts(&["one", "two", "three"]));
        sends.lost();
        assert_eq!(given_back(refuse(&mut sends, A)), ["one"]);
    }

    #[test]
    fn a_lost_stream_with_no_send_that_waits() {
        let mut sends = Sends::new();
        sends.add(&named(A), texts(&["one"]));
        assert_eq!(sends.lost(), []);
    }

    /// One call of a client on the queue.
    #[derive(Clone, Debug)]
    enum Step {
        /// An add of `count` texts for the world `world`, of two.
        Add { world: usize, count: usize },
        /// An answer for the released send of the world `world`, if it has one.
        AnswerReleased { world: usize, taken: bool },
        /// An answer for the identity `id`: a send that waits, one that the queue holds no
        /// longer, or one that it never made.
        AnswerAny { id: u64, taken: bool },
        /// The event stream ended.
        Lost,
    }

    fn step() -> impl Strategy<Value = Step> {
        prop_oneof![
            (0..2usize, 1..4usize).prop_map(|(world, count)| Step::Add { world, count }),
            (0..2usize, any::<bool>())
                .prop_map(|(world, taken)| Step::AnswerReleased { world, taken }),
            (1..30u64, any::<bool>()).prop_map(|(id, taken)| Step::AnswerAny { id, taken }),
            Just(Step::Lost),
        ]
    }

    /// What a client sees of a queue over a run of steps.
    #[derive(Default)]
    struct Trace {
        /// The text of each send that the queue released or gave back, by its identity.
        seen: HashMap<SendId, String>,
        /// Whether one identity came with two texts.
        two_texts: bool,
        /// The ends of the sends: the server took each one, or the queue gave it back.
        ended: Vec<SendId>,
        /// Each send that left the queue for each world, in order: a release, or a give back
        /// of a send that the queue did not release.
        left: HashMap<WorldId, Vec<SendId>>,
        /// The texts of each add of each world, in order.
        added: HashMap<WorldId, Vec<String>>,
        /// Whether, at any step, a world had two released sends with no answer.
        two_released: bool,
    }

    impl Trace {
        fn see(&mut self, send: &Send) {
            let text = self
                .seen
                .entry(send.id)
                .or_insert_with(|| send.text.clone());
            if *text != send.text {
                self.two_texts = true;
            }
        }

        fn release(&mut self, open: &mut HashMap<WorldId, SendId>, send: &Send) {
            self.see(send);
            if open.insert(send.world.id(), send.id).is_some() {
                self.two_released = true;
            }
            self.left.entry(send.world.id()).or_default().push(send.id);
        }

        fn give_back(&mut self, open: &HashMap<WorldId, SendId>, sends: Vec<Send>) {
            for send in sends {
                self.see(&send);
                if open.get(&send.world.id()) != Some(&send.id) {
                    self.left.entry(send.world.id()).or_default().push(send.id);
                }
                self.ended.push(send.id);
            }
        }

        fn answered(
            &mut self,
            open: &mut HashMap<WorldId, SendId>,
            sends: &mut Sends,
            id: SendId,
            taken: bool,
        ) {
            let answer = if taken {
                SendAnswer::Taken(None)
            } else {
                refused()
            };
            let world = open
                .iter()
                .find(|(_, open)| **open == id)
                .map(|(world, _)| *world);
            let answered = sends.answered(id, &answer);
            if let Some(world) = world.as_ref().filter(|_| taken) {
                self.ended.push(id);
                open.remove(world);
            }
            match answered {
                Answered::Release(send) => self.release(open, &send),
                Answered::GiveBack(back) => {
                    self.give_back(open, back);
                    if let Some(world) = world {
                        open.remove(&world);
                    }
                }
                Answered::Nothing => {}
            }
        }
    }

    /// Runs `steps` on a new queue, then takes each released send until no send is left.
    fn run(steps: &[Step]) -> Trace {
        let mut sends = Sends::new();
        let mut trace = Trace::default();
        let mut open = HashMap::new();
        let mut count = 0;
        for step in steps {
            match *step {
                Step::Add { world, count: n } => {
                    let world = [A, B][world];
                    let new: Vec<String> = (0..n)
                        .map(|_| {
                            count += 1;
                            format!("t{count}")
                        })
                        .collect();
                    trace.added.entry(world).or_default().extend(new.clone());
                    if let Some(send) = sends.add(&named(world), new) {
                        trace.release(&mut open, &send);
                    }
                }
                Step::AnswerReleased { world, taken } => {
                    if let Some(&id) = open.get(&[A, B][world]) {
                        trace.answered(&mut open, &mut sends, id, taken);
                    }
                }
                Step::AnswerAny { id, taken } => {
                    trace.answered(&mut open, &mut sends, SendId(id), taken);
                }
                Step::Lost => {
                    for (_, back) in sends.lost() {
                        trace.give_back(&open, back);
                    }
                }
            }
        }
        while let Some((_, &id)) = open.iter().next() {
            trace.answered(&mut open, &mut sends, id, true);
        }
        assert!(sends.worlds.is_empty(), "{sends:?}");
        trace
    }

    proptest! {
        /// At most one send of a world is released and not answered.
        #[test]
        fn one_send_of_a_world_is_released(steps in prop::collection::vec(step(), 0..80)) {
            prop_assert!(!run(&steps).two_released);
        }

        /// Each send ends one time: the server took it, or the queue gave it back.
        #[test]
        fn each_send_ends_one_time(steps in prop::collection::vec(step(), 0..80)) {
            let trace = run(&steps);
            let added: usize = trace.added.values().map(Vec::len).sum();
            let ended: HashSet<SendId> = trace.ended.iter().copied().collect();
            prop_assert_eq!((trace.ended.len(), ended.len()), (added, added));
        }

        /// The sends of one world leave the queue in the order of the adds.
        #[test]
        fn sends_of_a_world_keep_their_order(steps in prop::collection::vec(step(), 0..80)) {
            let trace = run(&steps);
            for (world, added) in &trace.added {
                let left: Vec<&str> = trace.left[world]
                    .iter()
                    .map(|id| trace.seen[id].as_str())
                    .collect();
                prop_assert_eq!(left, added.iter().map(String::as_str).collect::<Vec<_>>());
            }
        }

        /// No two sends of one queue have the same identity.
        #[test]
        fn identities_do_not_repeat(steps in prop::collection::vec(step(), 0..80)) {
            let trace = run(&steps);
            let added: usize = trace.added.values().map(Vec::len).sum();
            prop_assert_eq!((trace.two_texts, trace.seen.len()), (false, added));
        }
    }
}
