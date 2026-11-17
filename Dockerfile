# build web
FROM node:22-slim AS web
WORKDIR /app/web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ ./
RUN npm run build

# build server
FROM rust:1-slim AS server
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release -p ontology-server

# final image
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=server /app/target/release/ontology-server /app/ontology-server
COPY --from=web /app/web/dist /app/web/dist
RUN mkdir -p /data
ENV PORT=8080 WEB_DIR=/app/web/dist DATA_FILE=/data/ontology.json
EXPOSE 8080
CMD ["/app/ontology-server"]
