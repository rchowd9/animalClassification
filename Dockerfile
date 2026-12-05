# ---- build ----
FROM rust:1-slim-bookworm AS build
WORKDIR /app

# Build dependencies first so they're cached between code changes.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src

COPY src ./src
# askama compiles the HTML templates in; the CSS and htmx are embedded with include_str!.
COPY templates ./templates
COPY static ./static
# Touch main.rs so cargo rebuilds the real program, not the cached stub.
RUN touch src/main.rs && cargo test --release && cargo build --release

# ---- run ----
FROM debian:bookworm-slim
RUN useradd --system --no-create-home app
COPY --from=build /app/target/release/animal_classification /usr/local/bin/animal_classification
USER app
ENV PORT=8080
EXPOSE 8080
CMD ["animal_classification", "serve"]
