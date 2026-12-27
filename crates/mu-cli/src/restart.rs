//! What a restart carries to the new run: whether each world is up, in one variable of the
//! environment.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use mu_core::WorldName;

/// The variable that holds the record of a restart.
pub const RESTART_ENV: &str = "MU_RESTART_WORLDS";

/// One line `<world>=up` or `<world>=down` for each world.
#[must_use]
pub fn encode(worlds: &[(WorldName, bool)]) -> String {
    worlds
        .iter()
        .fold(String::new(), |mut record, (world, up)| {
            let state = if *up { "up" } else { "down" };
            // A write to a String does not fail.
            let _ = writeln!(record, "{world}={state}");
            record
        })
}

/// Whether each world of the record was up. An empty record names no world.
///
/// # Errors
///
/// A text that names the first bad line.
pub fn decode(record: &str) -> Result<BTreeMap<WorldName, bool>, String> {
    record
        .lines()
        .map(|line| {
            let bad = || format!("{line:?} is not <world>=up or <world>=down");
            let (world, state) = line.split_once('=').ok_or_else(bad)?;
            let up = match state {
                "up" => true,
                "down" => false,
                _ => return Err(bad()),
            };
            Ok((world.parse().map_err(|_| bad())?, up))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn restart_worlds_bad_values() {
        for record in ["alpha/aria=sideways", "alpha/aria", "not a name=up"] {
            let error = decode(record).unwrap_err();
            assert!(error.contains(&format!("{record:?}")), "{error}");
        }
        assert_eq!(decode(""), Ok(BTreeMap::new()));
    }

    proptest! {
        #[test]
        fn restart_worlds_round_trip(
            worlds in proptest::collection::btree_map(
                "[a-z][a-z0-9-]{0,63}/[a-z][a-z0-9-]{0,63}",
                any::<bool>(),
                0..8,
            )
        ) {
            let worlds: BTreeMap<WorldName, bool> = worlds
                .into_iter()
                .map(|(name, up)| (name.parse().unwrap(), up))
                .collect();
            let listed: Vec<(WorldName, bool)> =
                worlds.iter().map(|(world, up)| (world.clone(), *up)).collect();
            prop_assert_eq!(decode(&encode(&listed)), Ok(worlds));
        }
    }
}
