FROM rust:1.75-bookworm as builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY ../proto ../proto

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/server .

CMD ["./server"]
