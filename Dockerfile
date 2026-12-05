# Multi-Stage Rust Production Dockerfile for Make Your Own AD (Pro v41)
FROM rust:1.82-slim AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release --bin make-your-own-ad-server

FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/make-your-own-ad-server /app/make-your-own-ad-server
COPY index.html manifest.json sw.js privacy-policy.html users-db.json assetlinks.json ./
COPY .well-known ./.well-known
ENV PORT=3000
EXPOSE 3000
CMD ["/app/make-your-own-ad-server"]
