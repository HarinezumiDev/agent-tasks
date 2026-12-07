FROM rust:1-bookworm AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
RUN mkdir src && printf 'fn main() {}\n' > src/main.rs && cargo build --release && rm -rf src

COPY . .
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/agent-tasks /usr/local/bin/agent-tasks

ENV DATABASE_URL=sqlite:///data/agent-tasks.db \
    BIND_ADDR=0.0.0.0:3000

VOLUME ["/data"]
EXPOSE 3000

CMD ["agent-tasks"]
