# syntax=docker/dockerfile:1

# 1. Build everything with Rust: the browser app (wasm) and the server
FROM rust:1-slim AS build
WORKDIR /app
RUN rustup target add wasm32-unknown-unknown
COPY Cargo.toml Cargo.lock ./
COPY .cargo ./.cargo
COPY crates ./crates
COPY xtask ./xtask
RUN cargo xtask web \
    && cargo build --release --package badgemaxxing-server

# 2. Tiny runtime image: the server binary + the static page, running as non-root
FROM gcr.io/distroless/cc-debian12:nonroot
WORKDIR /app
COPY --from=build /app/target/release/badgemaxxing /app/badgemaxxing
COPY --from=build /app/dist /app/dist
ENV HOST=0.0.0.0 PORT=8787 STATIC_DIR=/app/dist
EXPOSE 8787
ENTRYPOINT ["/app/badgemaxxing"]
