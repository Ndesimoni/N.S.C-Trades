# ── The bot, as a container ────────────────────────────────────────────────
#
# Built and run by `docker compose --profile server up -d` on the server.
# On his Mac nothing uses this -- `cargo run -p nsc-work-man` as before.
#
# Two stages: one with the Rust toolchain that compiles, one with only what
# the bot needs at run time. The toolchain is ~1.5 GB and none of it is
# needed once the binary exists.
#
# BUILDS ON INTEL AND ARM ALIKE. Oracle's free servers are ARM; nothing here
# names an architecture, so Docker builds for whichever machine it is on.
# ───────────────────────────────────────────────────────────────────────────

# The same Rust as rust-toolchain.toml. A different one is a different
# compiler, and clippy has disagreed between versions before.
FROM rust:1.89.0-slim-bookworm AS build

WORKDIR /src
COPY . .

# The bot, the history downloader, and the simulator. rustls throughout, so
# no OpenSSL to install.
RUN cargo build --release -p nsc-work-man --bin nsc-work-man --bin history \
 && cargo build --release -p nsc-backtest


FROM debian:bookworm-slim

# Chromium draws the cards. The fonts are what it falls back on when the
# Google fonts a card asks for are slow to arrive -- without any, text draws
# as empty boxes.
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      chromium fonts-dejavu-core fonts-liberation ca-certificates tzdata \
 && rm -rf /var/lib/apt/lists/*

# Not root. The bot runs as user 1000, which is also the first user on an
# Ubuntu server -- so the folders mounted from the host are writable by both.
RUN useradd --uid 1000 --create-home nsc

WORKDIR /app
COPY --from=build /src/target/release/nsc-work-man /usr/local/bin/
COPY --from=build /src/target/release/history      /usr/local/bin/
COPY --from=build /src/target/release/nsc-backtest /usr/local/bin/

# The card templates are part of the program. config/, preview/ and data/
# are NOT copied in: they are mounted from the host, because the bot writes
# to them -- a level he sends from his phone lands in config/pairs/, and a
# rebuild must never throw it away.
COPY assets ./assets

RUN mkdir -p preview data && chown -R nsc:nsc /app
USER nsc

ENV TZ=UTC
CMD ["nsc-work-man"]
