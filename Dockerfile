FROM rust:1-slim-bookworm AS builder

WORKDIR /build

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY templates ./templates

RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN useradd -r -s /usr/sbin/nologin narampa

WORKDIR /app

COPY --from=builder /build/target/release/narampa-web /app/narampa-web
COPY static /app/static

RUN chown -R narampa:narampa /app
USER narampa

ENV HOST=0.0.0.0 \
    PORT=3000 \
    STATIC_DIR=/app/static \
    SITE_URL=https://narampa.biz.id

EXPOSE 3000

CMD ["/app/narampa-web"]
