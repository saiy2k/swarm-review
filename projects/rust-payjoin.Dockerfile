FROM rust:1.100.1-slim-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates && useradd -m dev
USER dev
WORKDIR /home/dev
RUN mkdir rust-payjoin
WORKDIR rust-payjoin
# Use this image's Rust, not the nightly one the project asks for, and leave out debug info to save memory.
ENV RUSTUP_TOOLCHAIN=1.100.1 CARGO_PROFILE_DEV_DEBUG=0
ARG COMMIT
RUN git init -q && git fetch -q --depth 1 https://github.com/payjoin/rust-payjoin $COMMIT && git checkout -q FETCH_HEAD
RUN cp Cargo-recent.lock Cargo.lock && cargo test -q --locked -p payjoin --lib --no-run
LABEL test="cargo test -q --offline --locked -p payjoin --lib"
# Building the tests needs almost 1g, the usual limit.
LABEL memory=1500m
