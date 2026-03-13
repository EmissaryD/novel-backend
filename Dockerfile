FROM rust:1.85-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY migrations ./migrations
COPY sql ./sql

RUN cargo build --locked --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 appuser

WORKDIR /app
COPY --from=builder /app/target/release/novel /usr/local/bin/novel

ENV APP_HOST=0.0.0.0 \
    APP_PORT=3000 \
    APP_LOG_LEVEL=info

EXPOSE 3000
USER appuser

CMD ["novel"]
