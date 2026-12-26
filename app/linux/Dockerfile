# Builds the Linux archive of a release:
#   docker build -f app/linux/Dockerfile -o app/target/linux .
# An old system keeps the app running on the distributions that came after it

FROM ubuntu:22.04 AS build

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl gcc libc6-dev libssl-dev pkg-config

RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none
ENV PATH="/root/.cargo/bin:${PATH}"

WORKDIR /src
COPY . .
WORKDIR /src/app

ARG JOBS=8
RUN cargo build --release --locked --jobs "$JOBS"

RUN mkdir -p /out /pack/sonapanel \
    && install target/release/sonapanel /pack/sonapanel/ \
    && install -m 644 linux/dev.sonarahq.sonapanel.desktop ../LICENSE /pack/sonapanel/ \
    && install -m 644 assets/icon.png /pack/sonapanel/dev.sonarahq.sonapanel.png \
    && tar -czf /out/sonapanel-linux-x86_64.tar.gz -C /pack sonapanel

FROM scratch
COPY --from=build /out /
