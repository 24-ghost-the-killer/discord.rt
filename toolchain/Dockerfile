# The x86-64 Linux environment that Rattle needs. See README.md in this folder.
FROM debian:trixie-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
        bash ca-certificates curl diffutils file findutils gawk gcc git libc6-dev \
        make patch procps python3 rustup unzip xz-utils zip \
    && rm -rf /var/lib/apt/lists/*

# The compiler that Rattle's antt/rust-toolchain.toml names.
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo
RUN rustup toolchain install nightly-2026-08-15 --profile minimal \
        --component clippy --component rustfmt --target x86_64-unknown-linux-musl

ARG BAZELISK_VERSION=1.31.0
ARG BAZELISK_SHA256=37c6c243a5a0d2cb6a16a74012c108c47ae9eb5c0455251881e66e7f393a4ce1
RUN curl -fsSL -o /usr/local/bin/bazel \
        "https://github.com/bazelbuild/bazelisk/releases/download/v${BAZELISK_VERSION}/bazelisk-linux-amd64" \
    && echo "${BAZELISK_SHA256}  /usr/local/bin/bazel" | sha256sum --check \
    && chmod +x /usr/local/bin/bazel

WORKDIR /work
