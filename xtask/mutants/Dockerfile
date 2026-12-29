# The image of `cargo xtask mutants` (spec 048 §4.3), built by that command. The tag of the base
# image and the components and targets below follow rust-toolchain.toml; `xtask` tests that.
FROM rust:1.100.0-slim-bookworm@sha256:bb875b0f8ce726053e259034848c471840e96bfe591fd52556178ae9a05e6126

# git and procps (`kill`) are run by the tests.
RUN apt-get update \
    && apt-get install -y --no-install-recommends git procps \
    && rm -rf /var/lib/apt/lists/*

# The run has no network, so everything rust-toolchain.toml lists is installed here.
RUN rustup component add rustfmt clippy rust-analyzer llvm-tools rust-src \
    && rustup target add x86_64-unknown-none aarch64-unknown-none riscv64gc-unknown-none-elf \
        aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf

RUN cargo install --locked --version 27.1.0 cargo-mutants \
    && cargo install --locked --version 0.9.151 cargo-nextest

# An unprivileged user, as in CI. The dependency volume is first mounted over the empty
# registry directory and takes its owner from it.
RUN useradd --create-home mutants \
    && rm -rf /usr/local/cargo/registry /usr/local/cargo/.global-cache \
        /usr/local/cargo/.package-cache* \
    && mkdir /usr/local/cargo/registry /work /out \
    && chown mutants /usr/local/cargo/registry /work /out \
    && chmod -R a+w /usr/local/rustup /usr/local/cargo
USER mutants
