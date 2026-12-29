FROM node:24-alpine AS web
WORKDIR /src/apps/web
COPY apps/web/package.json apps/web/package-lock.json ./
RUN npm ci
COPY apps/web ./
RUN npm run build

FROM rust:1-bookworm AS server
WORKDIR /src
COPY . .
COPY --from=web /src/apps/web/dist apps/web/dist
RUN cargo build --release --locked -p airquiz-cli && mkdir /data

# glibc and nothing else: no shell, no package manager, not root.
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=server /src/target/release/airquiz-server /usr/local/bin/airquiz-server
COPY --from=server --chown=nonroot:nonroot /data /data
ENV AIRQUIZ_MODE=hosted AIRQUIZ_DATA_DIR=/data AIRQUIZ_LISTEN=0.0.0.0:8080
VOLUME /data
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=3s CMD ["/usr/local/bin/airquiz-server", "health"]
ENTRYPOINT ["/usr/local/bin/airquiz-server"]
CMD ["serve"]
