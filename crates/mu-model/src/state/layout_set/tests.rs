//! The layouts after random steps.

use proptest::prelude::*;

use super::*;

#[test]
fn the_fallback_layout_is_valid() {
    assert!(Layout::parse(FALLBACK_LAYOUT).is_ok());
}

/// A name and a layout, where each of the sizes gives another layout.
fn named_layout() -> impl Strategy<Value = (String, Layout)> {
    (
        prop_oneof![Just("one"), Just("two"), Just("three")],
        1_u8..9,
    )
        .prop_map(|(name, rows)| {
            let editor = format!("editor below main, max {rows}");
            let layout = Layout::parse(&["output", &editor]).unwrap();
            (name.to_owned(), layout)
        })
}

/// The worlds of the layouts: two of one game, one of another game, and no world.
const LAYOUT_WORLDS: [Option<&str>; 4] = [
    Some("game0/ann"),
    Some("game0/bob"),
    Some("game1/ann"),
    None,
];

/// A step of the layouts of the client.
#[derive(Clone, Debug)]
enum LayoutStep {
    Show(Option<&'static str>, Layout),
    ShowAs(Option<&'static str>, String, Layout),
    ShowSaved(String, Layout),
    /// A configuration with its layout, or none for one that holds no line of a layout.
    Serve(Option<(String, Layout)>, WorldLayouts),
}

fn layout_step() -> impl Strategy<Value = LayoutStep> {
    let world = || prop::sample::select(LAYOUT_WORLDS.to_vec());
    let key = prop::sample::select(vec!["game0", "game0/ann", "game1/ann"]).prop_map(str::to_owned);
    prop_oneof![
        (world(), named_layout()).prop_map(|(world, (_, layout))| LayoutStep::Show(world, layout)),
        (world(), named_layout())
            .prop_map(|(world, (name, layout))| LayoutStep::ShowAs(world, name, layout)),
        named_layout().prop_map(|(name, layout)| LayoutStep::ShowSaved(name, layout)),
        (
            prop::option::of(named_layout()),
            prop::collection::btree_map(key, named_layout(), 0..3),
        )
            .prop_map(|(default, worlds)| LayoutStep::Serve(default, worlds)),
    ]
}

/// The name and the layout of each of [`LAYOUT_WORLDS`].
fn in_use(layouts: &LayoutSet) -> Vec<(String, Layout)> {
    LAYOUT_WORLDS
        .iter()
        .map(|world| {
            (
                layouts.name_of(*world).to_owned(),
                layouts.of(*world).clone(),
            )
        })
        .collect()
}

proptest! {
    #[test]
    fn a_restore_gives_the_served_layouts(
        steps in prop::collection::vec(layout_step(), 0..16),
    ) {
        let mut layouts = LayoutSet::new();
        let mut served = in_use(&layouts);
        for step in steps {
            match step {
                LayoutStep::Show(world, layout) => layouts.show(world, layout),
                LayoutStep::ShowAs(world, name, layout) => layouts.show_as(world, name, layout),
                LayoutStep::ShowSaved(name, layout) => layouts.show_saved(&name, &layout),
                LayoutStep::Serve(default, worlds) => {
                    if let Some((name, layout)) = default {
                        layouts.serve_default(&name, layout);
                    }
                    layouts.serve(worlds);
                    served = in_use(&layouts);
                }
            }
        }
        layouts.restore();
        prop_assert_eq!(in_use(&layouts), served);
    }
}
