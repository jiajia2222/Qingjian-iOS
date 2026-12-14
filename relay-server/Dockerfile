FROM rust:1.100-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM alpine:3.21
RUN addgroup -S qingjian && adduser -S qingjian -G qingjian
COPY --from=builder /app/target/release/qingjian-clipboard-relay /usr/local/bin/qingjian-clipboard-relay
USER qingjian
ENV RELAY_LISTEN=0.0.0.0:53320
EXPOSE 53320
ENTRYPOINT ["/usr/local/bin/qingjian-clipboard-relay"]
