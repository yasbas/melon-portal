# syntax=docker/dockerfile:1
#
# A ready-made image of the Melon Portal: the frontend and the release binary are built in
# builder stages, and the final image holds only what the app reads at runtime.
#
#   docker build -t melon-portal .
#   docker run -p 8000:8000 -e APP_KEY=... -e APP_URL=http://localhost:8000 melon-portal
#
# See README.md ("Run it with Docker") for the settings.

# --- Frontend: npm run build writes public/build ---
FROM node:24-bookworm-slim AS frontend
WORKDIR /build

COPY package.json package-lock.json ./
RUN npm ci

COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY modules ./modules
RUN npm run build

# --- Rust: the release binary, with migrations built in ---
FROM rust:1.100-slim-bookworm AS app
WORKDIR /build

COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
COPY src ./src
COPY database ./database
COPY modules ./modules
COPY resources ./resources

# The cache mounts keep downloaded crates and compiled dependencies between builds on the same machine...
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/build/target \
    CARGO_BUILD_BUILD_DIR=/build/target cargo build --release --locked \
    && cp target/release/app /build/melon-portal

# --- Runtime: a small Debian image, no compilers, non-root user ---
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --home-dir /app --uid 10001 melon

WORKDIR /app

COPY --from=app /build/melon-portal /app/melon-portal
COPY public ./public
COPY --from=frontend /build/public/build ./public/build
COPY resources/views ./resources/views
RUN mkdir -p storage/app storage/logs && chown -R melon:melon /app/storage

USER melon

ENV APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    DB_CONNECTION=sqlite \
    DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc

EXPOSE 8000

CMD ["/app/melon-portal"]
