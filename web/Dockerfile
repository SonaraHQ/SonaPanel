# The image:                  docker build -t ghcr.io/sonarahq/sonapanel-web .
# The archives of a release:  docker build --platform linux/amd64,linux/arm64 --target archive -o target/linux .
# The program is static: the same file runs on every distribution, with glibc or musl

FROM --platform=$BUILDPLATFORM tonistiigi/xx:1.10.0@sha256:40fe21f44bb8cddf1eb1226db190d0a984118f62ee02a91b77d99448d28264a6 AS xx

FROM --platform=$BUILDPLATFORM rust:1.100.1-alpine@sha256:1906bb6dd3d6de828a5b0707f06fb35c1f1de4e79c3bceb0193df54e7caa6d32 AS build
COPY --from=xx / /
RUN apk add --no-cache clang lld

WORKDIR /src
COPY . .

ARG TARGETPLATFORM
RUN xx-apk add --no-cache gcc musl-dev

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,id=sonapanel-web-$TARGETPLATFORM,target=/src/target \
    xx-cargo build --release --locked \
    && install "target/$(xx-cargo --print-target-triple)/release/sonapanel-web" /sonapanel \
    && xx-verify --static /sonapanel

RUN name="sonapanel-web-linux-$(xx-info march)" \
    && mkdir -p /out "/pack/$name" \
    && install /sonapanel "/pack/$name/sonapanel-web" \
    && install -m 644 LICENSE README.md sonapanel.example.toml src/pages/assets/Archivo-OFL.txt "/pack/$name/" \
    && tar -czf "/out/$name.tar.gz" -C /pack "$name"

FROM scratch AS archive
COPY --from=build /out /

FROM gcr.io/distroless/static-debian13:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5
WORKDIR /
COPY --from=build /sonapanel /sonapanel
ENTRYPOINT ["/sonapanel"]
