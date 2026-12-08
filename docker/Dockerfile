# Dieser Kontext wird von scripts/build-docker.sh mit fertigen Spiel-Artefakten
# und nur dem kleinen server/-Crate gefüllt. Bevy wird hier nicht kompiliert.
ARG RUST_IMAGE=rust:1-slim-bookworm
ARG RUNTIME_IMAGE=debian:bookworm-slim
FROM ${RUST_IMAGE} AS builder
ARG BUILD_JOBS=4
WORKDIR /build
COPY server/Cargo.toml server/Cargo.lock ./
COPY server/src ./src
RUN cargo build --release --locked --jobs ${BUILD_JOBS}

FROM ${RUNTIME_IMAGE}
WORKDIR /app
COPY --from=builder /build/target/release/bombdamoon-server /app/bombdamoon-server
COPY public/ /app/public/
COPY entrypoint.sh /app/entrypoint.sh
RUN chmod 755 /app/entrypoint.sh && mkdir -p /data/leaderboard
ENV BIND_ADDR=0.0.0.0:8080 PUBLIC_DIR=/app/public DATABASE_PATH=/data/leaderboard/leaderboard.sqlite3 PUID=10001 PGID=10001
VOLUME ["/data"]
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 CMD ["/app/bombdamoon-server", "--health-check"]
ENTRYPOINT ["/app/entrypoint.sh"]
