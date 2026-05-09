FROM lukemathwalker/cargo-chef:0.1.77-rust-alpine3.22 AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
ENV SQLX_OFFLINE=true
RUN apk add --no-cache \
    build-base \
    musl-dev \
    pkgconfig \
    openssl-dev \
    openssl \
    perl \
    perl-utils \
    curl
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release

FROM alpine:3.22 AS server
WORKDIR /app
RUN apk add --no-cache \
    ca-certificates \
    curl
COPY --from=builder /app/target/release/server /usr/local/bin/server
CMD ["server"]

FROM alpine:3.22 AS edge
WORKDIR /app
RUN apk add --no-cache \
    ca-certificates \
    curl \
    python3 py3-pip
RUN pip3 install pymodbus --break-system-packages
COPY --from=builder /app/target/release/edge /usr/local/bin/edge
COPY ./infra/scripts/modbus_simulator.py /app/scripts/modbus_simulator.py