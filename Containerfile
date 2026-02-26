# Build the manager binary
FROM rust AS builder
ARG TARGETOS
ARG TARGETARCH

WORKDIR /workspace
COPY Cargo.lock Cargo.lock
COPY Cargo.toml Cargo.toml
COPY src src

RUN cargo build --release

# Use distroless as minimal base image to package the manager binary
# Refer to https://github.com/GoogleContainerTools/distroless for more details
FROM gcr.io/distroless/static:nonroot
WORKDIR /
COPY --from=builder /workspace/ .

COPY ./test_scripts/success/* /scripts
ENTRYPOINT ["/db-backup-cli"]
