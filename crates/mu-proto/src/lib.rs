//! API schema and generated code for `mu`.

#[expect(
    missing_docs,
    clippy::pedantic,
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason,
    clippy::derivable_impls,
    clippy::match_single_binding,
    unused_imports,
    reason = "the build script generates this module, and its style is not ours"
)]
mod generated {
    pub mod mu {
        pub mod v1 {
            include!(concat!(env!("OUT_DIR"), "/mu.v1.rs"));
            include!(concat!(env!("OUT_DIR"), "/mu.v1.validate.rs"));
        }
    }
}

use std::fmt;

pub use generated::mu::v1::*;
/// The rules of a message of the schema.
pub use protovalidate_buffa::Validate as Rules;
use ulid::Ulid;

/// The id of `text`, or none for each text that is not the 26 upper-case characters that mu writes
/// for a ULID.
#[must_use]
pub fn written_ulid(text: &str) -> Option<Ulid> {
    let id = Ulid::from_string(text).ok()?;
    let mut written = [0; ulid::ULID_LEN];
    // The crate also reads lower case and a first character above `7`, and writes neither.
    (*id.array_to_str(&mut written) == *text).then_some(id)
}

/// A rule of the schema that a message breaks. It holds no value of the message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrokenRule {
    /// The path of the field, or of the `oneof`.
    pub field: String,
    /// The id of the rule, such as `required` or `string.ulid`.
    pub rule: String,
}

impl fmt::Display for BrokenRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.rule)
    }
}

/// Checks `message` against the rules of the schema.
///
/// # Errors
///
/// Gives the rules that `message` breaks, the first one first. The list is never empty.
pub fn check(message: &impl Rules) -> Result<(), Vec<BrokenRule>> {
    let Err(error) = message.validate() else {
        return Ok(());
    };
    let mut broken: Vec<_> = error
        .violations
        .iter()
        .map(|violation| BrokenRule {
            field: violation.field.to_string(),
            rule: violation.rule_id.to_string(),
        })
        .collect();
    if broken.is_empty() {
        // The build refuses a rule that the generator cannot build, so only a rule that cannot
        // run on this message is left.
        broken.push(BrokenRule {
            field: "request".to_owned(),
            rule: "a rule cannot run".to_owned(),
        });
    }
    Err(broken)
}

#[cfg(test)]
mod tests {
    use buffa::Message as _;

    use super::__buffa::oneof::new_login::Password;
    use super::__buffa::oneof::search_lines_request::Scope;
    use super::__buffa::oneof::{get_secret_store_request, report_presence_request};
    use super::*;

    const VALUE: &str = "s3cret-pw";
    /// The text of a ULID.
    const ID: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAV";

    #[test]
    fn the_debug_text_of_a_request_holds_no_value() {
        let texts = [
            format!(
                "{:?}",
                AddWorldRequest {
                    login: Some(NewLogin {
                        name: "Aria".to_owned(),
                        password: Some(Password::Given(VALUE.to_owned())),
                        ..Default::default()
                    })
                    .into(),
                    ..Default::default()
                }
            ),
            format!(
                "{:?}",
                SetWorldPasswordRequest {
                    world_id: ID.to_owned(),
                    password: VALUE.to_owned(),
                    ..Default::default()
                }
            ),
            format!(
                "{:?}",
                SetServerSecretRequest {
                    name: "tok".to_owned(),
                    value: VALUE.to_owned(),
                    ..Default::default()
                }
            ),
        ];
        for text in texts {
            assert!(!text.contains(VALUE), "{text}");
        }
    }

    /// The bytes of a message whose text field `number` holds `text`.
    fn text_field(number: u8, text: &str) -> Vec<u8> {
        let length = u8::try_from(text.len()).expect("a short text");
        let mut bytes = vec![(number << 3) | 2, length];
        bytes.extend_from_slice(text.as_bytes());
        bytes
    }

    /// The broken rules of `message`, as texts.
    fn broken(message: &impl Rules) -> Vec<String> {
        check(message)
            .err()
            .unwrap_or_default()
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    /// The rules that `message` breaks in a field with the id of a world.
    fn broken_id(message: &impl Rules) -> Vec<String> {
        broken(message)
            .into_iter()
            .filter(|rule| rule.contains("world_id"))
            .collect()
    }

    #[test]
    fn the_id_fields_have_their_numbers() {
        let id = |number| text_field(number, ID);
        let read = |text: String| assert_eq!(text, ID);
        read(
            SendRequest::decode_from_slice(&id(3))
                .expect("a send")
                .world_id,
        );
        read(
            RecordTypedRequest::decode_from_slice(&id(3))
                .expect("a typed text")
                .world_id,
        );
        read(
            ConnectRequest::decode_from_slice(&id(2))
                .expect("a connect")
                .world_id,
        );
        read(
            DisconnectRequest::decode_from_slice(&id(2))
                .expect("a disconnect")
                .world_id,
        );
        read(
            RefreshPlayerNamesRequest::decode_from_slice(&id(2))
                .expect("a refresh")
                .world_id,
        );
        read(
            RemoveWorldRequest::decode_from_slice(&id(2))
                .expect("a remove")
                .world_id,
        );
        read(
            RenameWorldRequest::decode_from_slice(&id(3))
                .expect("a rename")
                .world_id,
        );
        read(
            SetWorldPasswordRequest::decode_from_slice(&id(3))
                .expect("a password")
                .world_id,
        );
        read(
            ReadPosition::decode_from_slice(&id(4))
                .expect("a position")
                .world_id,
        );
        let search = |bytes: &[u8]| SearchLinesRequest::decode_from_slice(bytes).expect("a search");
        let store =
            |bytes: &[u8]| GetSecretStoreRequest::decode_from_slice(bytes).expect("a store read");
        let report =
            |bytes: &[u8]| ReportPresenceRequest::decode_from_slice(bytes).expect("a report");
        assert_eq!(search(&id(8)).scope, Some(Scope::WorldId(ID.to_owned())));
        assert_eq!(
            search(&text_field(9, "")).scope,
            Some(EachWorld::default().into())
        );
        assert_eq!(
            store(&id(2)).scope,
            Some(get_secret_store_request::Scope::WorldId(ID.to_owned()))
        );
        assert_eq!(
            store(&text_field(3, "")).scope,
            Some(GeneralStore::default().into())
        );
        assert_eq!(
            report(&id(6)).current,
            Some(report_presence_request::Current::CurrentWorldId(
                ID.to_owned()
            ))
        );
        assert_eq!(
            report(&text_field(7, "")).current,
            Some(NoCurrentWorld::default().into())
        );
    }

    #[test]
    fn a_request_with_no_id_breaks_the_rule() {
        // A client of an older build sends the name of the world in field 1, which is reserved.
        let old = SendRequest::decode_from_slice(&text_field(1, "alpha/aria")).expect("a send");
        assert_eq!(broken(&old), ["world_id: required"]);
        let position = ReportPresenceRequest {
            positions: vec![ReadPosition::default()],
            current: Some(NoCurrentWorld::default().into()),
            surface_id: ID.to_owned(),
            ..Default::default()
        };
        assert_eq!(broken(&position), ["positions[0].world_id: required"]);
    }

    /// The broken rules of each request about a surface, whose ids are all `id`.
    fn broken_surface_ids(id: &str) -> [Vec<String>; 7] {
        let id = || id.to_owned();
        [
            broken(&ReportPresenceRequest {
                surface_id: id(),
                current: Some(NoCurrentWorld::default().into()),
                ..Default::default()
            }),
            broken(&OpenSurfaceRequest {
                client_id: id(),
                ..Default::default()
            }),
            broken(&RenameSurfaceRequest {
                device_id: id(),
                id: id(),
                ..Default::default()
            }),
            broken(&GetSurfaceSettingsRequest {
                device_id: id(),
                id: id(),
                ..Default::default()
            }),
            broken(&SaveSurfaceSettingsRequest {
                device_id: id(),
                id: id(),
                ..Default::default()
            }),
            broken(&SetSurfaceFieldRequest {
                device_id: id(),
                id: id(),
                ..Default::default()
            }),
            broken(&RemoveSurfaceRequest {
                device_id: id(),
                id: id(),
                ..Default::default()
            }),
        ]
    }

    #[test]
    fn a_request_about_a_surface_needs_each_id() {
        for (id, rule) in [("", "required"), ("chat", "string.ulid")] {
            let of = |field: &str| format!("{field}: {rule}");
            let both = || vec![of("device_id"), of("id")];
            let expected = [
                vec![of("surface_id")],
                vec![of("client_id")],
                both(),
                both(),
                both(),
                both(),
                both(),
            ];
            assert_eq!(broken_surface_ids(id), expected);
        }
        assert_eq!(broken_surface_ids(ID), [const { Vec::<String>::new() }; 7]);
    }

    #[test]
    fn an_optional_id_of_a_surface_can_be_empty() {
        let broken_with = |id: &str| {
            let id = || id.to_owned();
            [
                broken(&OpenSurfaceRequest {
                    id: id(),
                    client_id: ID.to_owned(),
                    ..Default::default()
                }),
                broken(&GetClientConfigRequest {
                    surface_id: id(),
                    ..Default::default()
                }),
                broken(&SaveLayoutRequest {
                    surface_id: id(),
                    ..Default::default()
                }),
                broken(&UseLayoutRequest {
                    surface_id: id(),
                    ..Default::default()
                }),
                broken(&EditLayoutRequest {
                    surface_id: id(),
                    ..Default::default()
                }),
            ]
        };
        for good in ["", ID] {
            assert_eq!(broken_with(good), [const { Vec::<String>::new() }; 5]);
        }
        let of = |field: &str| vec![format!("{field}: string.ulid")];
        let surface = || of("surface_id");
        let expected = [of("id"), surface(), surface(), surface(), surface()];
        assert_eq!(broken_with("chat"), expected);
    }

    #[test]
    fn a_name_breaks_the_rule_of_the_id() {
        let name = || "alpha/aria".to_owned();
        let position = ReportPresenceRequest {
            positions: vec![ReadPosition {
                world_id: name(),
                ..Default::default()
            }],
            current: Some(NoCurrentWorld::default().into()),
            ..Default::default()
        };
        let current = ReportPresenceRequest {
            current: Some(report_presence_request::Current::CurrentWorldId(name())),
            ..Default::default()
        };
        let broken_ids = [
            broken_id(&SendRequest {
                world_id: name(),
                ..Default::default()
            }),
            broken_id(&RecordTypedRequest {
                world_id: name(),
                ..Default::default()
            }),
            broken_id(&ConnectRequest {
                world_id: name(),
                ..Default::default()
            }),
            broken_id(&DisconnectRequest {
                world_id: name(),
                ..Default::default()
            }),
            broken_id(&RefreshPlayerNamesRequest {
                world_id: name(),
                ..Default::default()
            }),
            broken_id(&RemoveWorldRequest {
                world_id: name(),
                ..Default::default()
            }),
            broken_id(&RenameWorldRequest {
                world_id: name(),
                ..Default::default()
            }),
            broken_id(&SetWorldPasswordRequest {
                world_id: name(),
                ..Default::default()
            }),
            broken_id(&GetSecretStoreRequest {
                scope: Some(get_secret_store_request::Scope::WorldId(name())),
                ..Default::default()
            }),
            broken_id(&SearchLinesRequest {
                scope: Some(Scope::WorldId(name())),
                ..Default::default()
            }),
            broken_id(&current),
            broken_id(&position),
            broken(&RenameDeviceRequest {
                id: name(),
                ..Default::default()
            }),
            broken(&GetDeviceSettingsRequest {
                id: name(),
                ..Default::default()
            }),
            broken(&SaveDeviceSettingsRequest {
                id: name(),
                ..Default::default()
            }),
            broken(&SetDeviceFieldRequest {
                id: name(),
                ..Default::default()
            }),
            broken(&RevokeDeviceRequest {
                id: name(),
                ..Default::default()
            }),
        ];
        let mut rules = vec![vec!["world_id: string.ulid".to_owned()]; 10];
        rules.push(vec!["current_world_id: string.ulid".to_owned()]);
        rules.push(vec!["positions[0].world_id: string.ulid".to_owned()]);
        rules.extend(vec![vec!["id: string.ulid".to_owned()]; 5]);
        assert_eq!(broken_ids.to_vec(), rules);
    }

    #[test]
    fn a_choice_with_no_value_breaks_the_rule() {
        let report = ReportPresenceRequest {
            surface_id: ID.to_owned(),
            ..Default::default()
        };
        assert_eq!(
            (
                broken(&SearchLinesRequest::default()),
                broken(&GetSecretStoreRequest::default()),
                broken(&report)
            ),
            (
                vec!["scope: required".to_owned()],
                vec!["scope: required".to_owned()],
                vec!["current: required".to_owned()]
            )
        );
    }

    #[test]
    fn the_text_of_a_broken_rule_holds_no_value() {
        let request = SetWorldPasswordRequest {
            world_id: VALUE.to_owned(),
            password: VALUE.to_owned(),
            ..Default::default()
        };
        let rules = check(&request).expect_err("a broken rule");
        let text = format!("{rules:?} {}", broken(&request).join(" "));
        assert!(!text.contains(VALUE), "{text}");
    }

    #[test]
    fn a_request_that_keeps_each_rule() {
        let send = SendRequest {
            world_id: ID.to_owned(),
            ..Default::default()
        };
        assert_eq!(check(&send), Ok(()));
    }

    #[test]
    fn the_renamed_fields_keep_their_numbers() {
        let block = [text_field(1, "main"), text_field(2, "output")].concat();
        let block = DescribedBlock::decode_from_slice(&block).expect("a block");
        let world = World::decode_from_slice(&text_field(1, "alpha/aria")).expect("a world");
        let output = OutputChange::decode_from_slice(&text_field(1, "main")).expect("an output");
        let size = SizeChange::decode_from_slice(&text_field(1, "editor")).expect("a size");
        assert_eq!(
            (block.name, block.kind, world.name, output.name, size.name),
            (
                "main".to_owned(),
                "output".to_owned(),
                "alpha/aria".to_owned(),
                "main".to_owned(),
                "editor".to_owned()
            )
        );
    }

    #[test]
    fn the_field_world_id_keeps_its_number() {
        // A length-delimited field has the same bytes for a text and for a `bytes` value.
        let event = StoredEvent::decode_from_slice(&text_field(13, "0123456789abcdef"))
            .expect("a stored event");
        assert_eq!(event.world_id, b"0123456789abcdef");
    }
}
