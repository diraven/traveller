# The Rust version matches rust-toolchain.toml, so production is built with what
# CI and development test against.
FROM rust:1.100.1-alpine3.25 AS build

WORKDIR /build

# Dependencies first, so a source-only change reuses this layer.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
	&& cargo build --release --locked && rm -r src

COPY src ./src
# Cargo compares timestamps, and the copied sources can be older than the stubs.
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

FROM alpine:3.25

WORKDIR /app

# Kudos cards are drawn by the kudos site's own code in a headless Chromium.
# Inter is the face the site's system font stack lands on in development; the
# emoji font draws badge icons.
RUN apk add --no-cache ca-certificates chromium font-inter font-noto-emoji \
	&& adduser -D traveller

COPY --from=build /build/target/release/traveller /usr/local/bin/traveller
COPY migrations ./migrations

USER traveller
CMD ["traveller"]
