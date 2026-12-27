//! The conversions between a layout file and the API message that carries it.

use mu_config::layout::{Group, LayoutFile, TableFile};
use mu_proto as proto;

/// The content of a layout file that the API message `plan` holds. An empty `show` is the
/// default, and an empty `worlds` follows the current world.
#[must_use]
pub fn layout_file(plan: &proto::Plan) -> LayoutFile {
    LayoutFile {
        place: plan.lines.clone(),
        quiet: plan.quiet.clone(),
        outputs: plan
            .outputs
            .iter()
            .map(|(name, table)| {
                let file = TableFile {
                    show: (!table.show.is_empty()).then(|| table.show.clone()),
                    omit: table.omit.clone(),
                    worlds: (!table.worlds.is_empty()).then(|| table.worlds.clone()),
                    group: group_text(table.group.as_known()),
                };
                (name.clone(), file)
            })
            .collect(),
    }
}

/// The API message of the content of a layout file.
#[must_use]
pub fn plan_message(file: LayoutFile) -> proto::Plan {
    proto::Plan {
        lines: file.place,
        quiet: file.quiet,
        outputs: file
            .outputs
            .into_iter()
            .map(|(name, table)| {
                let table = proto::OutputTable {
                    show: table.show.unwrap_or_default(),
                    omit: table.omit,
                    worlds: table.worlds.unwrap_or_default(),
                    group: output_group(table.group.as_deref()).into(),
                    ..Default::default()
                };
                (name, table)
            })
            .collect(),
        ..Default::default()
    }
}

/// The value of the field `group` of a layout file for `group` of the API. An unknown number
/// reads as no group.
fn group_text(group: Option<proto::OutputGroup>) -> Option<String> {
    match group? {
        proto::OutputGroup::OUTPUT_GROUP_STREAM => Some(Group::Stream.as_str().to_owned()),
        proto::OutputGroup::OUTPUT_GROUP_PLAYER => Some(Group::Player.as_str().to_owned()),
        proto::OutputGroup::OUTPUT_GROUP_UNSPECIFIED => None,
    }
}

/// The API value of the field `group` of a layout file.
#[must_use]
pub fn output_group(text: Option<&str>) -> proto::OutputGroup {
    match text.and_then(Group::parse) {
        Some(Group::Stream) => proto::OutputGroup::OUTPUT_GROUP_STREAM,
        Some(Group::Player) => proto::OutputGroup::OUTPUT_GROUP_PLAYER,
        None => proto::OutputGroup::OUTPUT_GROUP_UNSPECIFIED,
    }
}
