FROM rust:slim-bookworm AS builder

ARG SERVICE_NAME

WORKDIR /workspace

RUN apt-get update && apt-get install -y pkg-config libssl-dev curl ca-certificates && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY gateway ./gateway
COPY services ./services
COPY shared ./shared
COPY tests ./tests

RUN cargo build --release --locked --bin ${SERVICE_NAME}

FROM debian:bookworm-slim

ARG SERVICE_NAME

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/* \
    && useradd -m -u 1001 observatory_user

WORKDIR /app

COPY --from=builder /workspace/target/release/${SERVICE_NAME} /app/service

USER observatory_user

EXPOSE 8000

CMD ["/app/service"]