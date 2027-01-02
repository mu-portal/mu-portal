//! Generates the code of the schema with `connectrpc-build`, and the validators of its rules
//! with the library of `protoc-gen-protovalidate-buffa`.

use std::path::PathBuf;
use std::{env, fs};

use buffa::Message as _;
use buffa_codegen::generated::compiler::CodeGeneratorRequest;
use buffa_codegen::generated::descriptor::FileDescriptorSet;
use protoc_gen_protovalidate_buffa::{emit, scan};

/// The schema, by its path under `proto/`.
const SCHEMA: &str = "mu/v1/portal.proto";
/// The file that the schema imports. `connectrpc-build` names only the schema to Cargo.
const IMPORTED: &str = "buf/validate/validate.proto";
/// The file of the descriptor set in `OUT_DIR`.
const DESCRIPTORS: &str = "portal.binpb";
/// The text that the generator writes for a CEL rule that it cannot build, and for one that can
/// fail when it runs. The build refuses both.
const UNBUILT: &str = "__cel_runtime_error__";

fn main() {
    println!("cargo:rerun-if-changed=proto/{IMPORTED}");
    // mise.toml sets it to the release of `protoc`.
    println!("cargo:rerun-if-env-changed=PROTOC_RELEASE");
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    connectrpc_build::Config::new()
        .files(&[format!("proto/{SCHEMA}")])
        .includes(&["proto/"])
        // Connect and gRPC carry binary protobuf. The JSON codec needs serde.
        .generate_json(false)
        .file_per_package(true)
        .emit_descriptor_set(DESCRIPTORS)
        .compile()
        .expect("the schema compiles");
    let descriptors = fs::read(out.join(DESCRIPTORS)).expect("the descriptor set is written");
    let set =
        FileDescriptorSet::decode_from_slice(&descriptors).expect("the descriptor set decodes");
    let request = CodeGeneratorRequest {
        file_to_generate: vec![SCHEMA.to_owned()],
        proto_file: set.file,
        ..Default::default()
    };
    let options = emit::Options {
        packaging: false,
        file_per_package: true,
        ..Default::default()
    };
    let validators = scan::gather(&request).expect("the rules of the schema scan");
    for message in &validators {
        assert!(
            message.compile_error.is_none(),
            "the generator cannot build a rule of {}: {:?}",
            message.proto_name,
            message.compile_error
        );
    }
    let files = emit::render_with_options(&validators, &options).expect("the validators render");
    for file in files {
        let name = file.name.as_deref().expect("a validator file has a name");
        let content = file.content.as_deref().unwrap_or_default();
        fs::write(out.join(name), content).expect("the validators are written");
        assert!(
            !content.contains(UNBUILT),
            "the generator cannot build a rule of {SCHEMA}: {name} holds {UNBUILT}"
        );
    }
}
