//! The conversions between a layout file and the API message that carries it.

use mu_config::layout::{LayoutFile, TableFile};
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
            .map(|(id, table)| {
                let file = TableFile {
                    show: (!table.show.is_empty()).then(|| table.show.clone()),
                    omit: table.omit.clone(),
                    worlds: (!table.worlds.is_empty()).then(|| table.worlds.clone()),
                };
                (id.clone(), file)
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
            .map(|(id, table)| {
                let table = proto::OutputTable {
                    show: table.show.unwrap_or_default(),
                    omit: table.omit,
                    worlds: table.worlds.unwrap_or_default(),
                    ..Default::default()
                };
                (id, table)
            })
            .collect(),
        ..Default::default()
    }
}
