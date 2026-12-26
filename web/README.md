# SonaPanel Web

The [SonaraSrc](https://github.com/SonaraHQ/SonaraSrc) settings of your Lavalink nodes in a browser, phone included. You run it next to your nodes: the browser only talks to the panel, and the panel talks to the nodes.

It is separate from [SonaPanel](../README.md), the app for Windows and Linux: neither needs the other, and they share no code.

- **Only what you touch:** a field you did not change is never sent, also with "Apply to all nodes".
- **Temporary by design:** a change lasts until the node restarts. "Lines for application.yml" gives what makes it permanent.
- **Secrets stay on the node:** the panel only says whether a key is set.
- **Written in Rust:** the pages come ready from the server. One small script hides the buttons while there is nothing to apply, and the panel works without it.
- **Eight languages:** the panel follows the one of your browser.

## Set up

You need [Docker](https://docs.docker.com/get-started/get-docker/), or [one file](#without-docker) without it. Each node needs SonaraSrc 1.5.0 or later, with a `configPassword` under `plugins.sonara` in its `application.yml`.

1. In a new folder, take the compose file and the settings:

   ```bash
   curl -O https://raw.githubusercontent.com/SonaraHQ/SonaPanel/main/web/compose.yml
   curl -o sonapanel.toml https://raw.githubusercontent.com/SonaraHQ/SonaPanel/main/web/sonapanel.example.toml
   ```

   With Docker Desktop on Windows or macOS, take `compose.desktop.yml` in place of `compose.yml` and save it under the name `compose.yml`. A node on the same machine is then at `http://host.docker.internal:2333`, not `localhost`.

2. Fill in `sonapanel.toml`: the password of the panel, then your nodes. Start the panel:

   ```bash
   docker compose up -d
   ```

3. Open http://localhost:8090.

A change in `sonapanel.toml` needs `docker compose restart`, which also signs everybody out. To update, run `docker compose pull && docker compose up -d`.

| Variable | Default | What it is |
|---|---|---|
| `HTTP_ADDR` | `127.0.0.1:8090` | The address the panel listens on |
| `SONAPANEL_CONFIG` | `sonapanel.toml` | The path of the settings |

- **On Linux, the container shares the network of the machine**, so `localhost` in `sonapanel.toml` is the machine itself. A node that only listens there works too.
- **`sonapanel.toml` holds passwords in clear.** The container reads it as the user 65532: on Linux, `sudo chown 65532 sonapanel.toml && sudo chmod 600 sonapanel.toml` keeps the other users out.

## Without Docker

One file runs on every Linux distribution, Alpine included, with nothing to install. The [latest release](https://github.com/SonaraHQ/SonaPanel/releases/latest) has one for `x86_64` and one for `aarch64`, such as a Raspberry Pi with a 64-bit system:

```bash
curl -LO "https://github.com/SonaraHQ/SonaPanel/releases/latest/download/sonapanel-web-linux-$(uname -m).tar.gz"
tar -xzf "sonapanel-web-linux-$(uname -m).tar.gz"
cd "sonapanel-web-linux-$(uname -m)"
cp sonapanel.example.toml sonapanel.toml
chmod 600 sonapanel.toml
```

Fill in `sonapanel.toml`, then start `./sonapanel-web`.

## On your phone

The panel only answers on its own machine by default. Do not open its port to the internet: over plain http, the password travels in clear. Put https in front of it instead.

- **[Tailscale](https://tailscale.com/docs/features/tailscale-serve):** `tailscale serve --bg 8090` gives an https address that only your own devices reach. This is the safest choice.
- **A Cloudflare tunnel or a reverse proxy:** point it to `http://localhost:8090`. Anyone can then see the sign-in page, so take a long password.

Then open the address on the phone and add it to the home screen: it opens like an app.

## Before you share the password

Whoever has it can turn sources off, replace keys and send searches to another server, on every node of the panel. After 10 wrong passwords in a minute, nobody can sign in for the rest of that minute. The browsers already signed in keep working.

Lavalink logs the body of each request, new keys included. Set `logging.request.includePayload` to `false` in the `application.yml` of your nodes to keep them out.

## Build

In this `web` folder, `cargo run --release` starts the panel with [Rust](https://rustup.rs). With Docker, the first command builds the image and the second both archives of a release, into `target/linux`:

```bash
docker build -t ghcr.io/sonarahq/sonapanel-web .
docker build --platform linux/amd64,linux/arm64 --target archive -o target/linux .
```

A push to `dev` publishes the image as `test`, and a release as its version and `latest`.

## License

[Apache License 2.0](LICENSE). The Archivo font is under the [SIL Open Font License](src/pages/assets/Archivo-OFL.txt).
