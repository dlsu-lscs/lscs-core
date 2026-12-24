# The API. The web app has its own in web/.
FROM rust:1.89.0-slim-trixie AS build
WORKDIR /app
# Build the libraries first, so they're reused when only our code changes.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && touch src/lib.rs \
    && cargo build --release --locked && rm -r src
COPY migrations migrations
COPY src src
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

FROM debian:trixie-slim
COPY --from=build /app/target/release/lscs-core /usr/local/bin/lscs-core
USER nobody
ENV PORT=8080
EXPOSE 8080
CMD ["sh", "-c", "lscs-core migrate && exec lscs-core serve"]
