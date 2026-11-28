# ── Build stage ──────────────────────────────────────────────
FROM rust:1.95-slim AS builder

WORKDIR /workspace

# rekichu/data/があれば、rekichuのbuild.rsがそれを使う（なければリリースからダウンロードする）
COPY rekichu/ rekichu/
COPY lunar-rekichu-calendar/ lunar-rekichu-calendar/

WORKDIR /workspace/lunar-rekichu-calendar

RUN cargo build --release --bin app

# ── Runtime stage ─────────────────────────────────────────────
FROM debian:bookworm-slim

# DE440のデータはrekichuがバイナリに埋め込むので、appだけをコピーすればよい
COPY --from=builder /workspace/lunar-rekichu-calendar/target/release/app /usr/local/bin/app

EXPOSE 8080

CMD ["/usr/local/bin/app"]
