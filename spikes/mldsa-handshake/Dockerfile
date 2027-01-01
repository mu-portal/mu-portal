# The checks of the spike on Linux. The build context is the root of the repository, because the
# spike uses crates of the main workspace.
FROM rust:1.101.0-trixie@sha256:5acc77a1b13f4770295cabb9bec92ad15fea1f773af2e468a26af954b2fb31be

# The build of mu-proto runs protoc.
# renovate: datasource=github-releases depName=protocolbuffers/protobuf extractVersion=^v(?<version>.*)$
ARG PROTOC_VERSION=37.1

RUN apt-get update \
 && apt-get install -y --no-install-recommends unzip \
 && rm -rf /var/lib/apt/lists/*

RUN case "$(uname -m)" in aarch64) arch=aarch_64 ;; *) arch=x86_64 ;; esac \
 && curl -fsSL -o /tmp/protoc.zip "https://github.com/protocolbuffers/protobuf/releases/download/v${PROTOC_VERSION}/protoc-${PROTOC_VERSION}-linux-${arch}.zip" \
 && unzip -q /tmp/protoc.zip -d /usr/local bin/protoc 'include/*' \
 && chmod -R a+rX /usr/local/bin/protoc /usr/local/include \
 && rm /tmp/protoc.zip

WORKDIR /mu
COPY . .
RUN cargo build --release --locked --manifest-path spikes/Cargo.toml -p mldsa-handshake

USER nobody
ENTRYPOINT ["/mu/spikes/target/release/mldsa-handshake"]
