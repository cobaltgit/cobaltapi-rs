FROM rust:alpine AS build
ENV RUSTFLAGS="-C linker=gcc"
WORKDIR /usr/src/app
COPY . .
RUN apk add --no-cache gcc musl-dev
RUN cargo build --release

FROM scratch
COPY --from=build /usr/src/app/target/release/cobaltapi-rs /
COPY assets assets
COPY config.yml config.yml
CMD [ "/cobaltapi-rs" ]