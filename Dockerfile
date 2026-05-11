# ── Build stage ──────────────────────────────────────────────
FROM rust:1.95-slim AS builder

WORKDIR /workspace

COPY rekichu/ rekichu/
COPY lunar-rekichu-calendar/ lunar-rekichu-calendar/

WORKDIR /workspace/lunar-rekichu-calendar

RUN cargo build --release --bin app

# ── Runtime stage ─────────────────────────────────────────────
FROM debian:bookworm-slim

COPY --from=builder /workspace/lunar-rekichu-calendar/target/release/app /usr/local/bin/app
COPY --from=builder /workspace/rekichu/data/ /workspace/rekichu/data/

EXPOSE 8080

CMD ["/usr/local/bin/app"]
