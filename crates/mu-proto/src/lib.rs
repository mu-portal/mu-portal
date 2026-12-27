//! API schema and generated code for `mu`.

#[expect(
    missing_docs,
    clippy::pedantic,
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason,
    reason = "connectrpc-build generates this module, and its style is not ours"
)]
mod generated {
    connectrpc::include_generated!();
}

pub use generated::mu::v1::*;

#[cfg(test)]
mod tests {
    use super::__buffa::oneof::new_login::Password;
    use super::*;

    const VALUE: &str = "s3cret-pw";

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
                    world: "alpha/aria".to_owned(),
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

    #[test]
    fn the_renamed_fields_keep_their_numbers() {
        use buffa::Message as _;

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
        use buffa::Message as _;

        // A length-delimited field has the same bytes for a text and for a `bytes` value.
        let event = StoredEvent::decode_from_slice(&text_field(13, "0123456789abcdef"))
            .expect("a stored event");
        assert_eq!(event.world_id, b"0123456789abcdef");
    }
}
