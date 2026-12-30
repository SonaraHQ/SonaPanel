# SonaPanel Web

See the metrics of your Lavalink nodes and change their [SonaraSrc](https://github.com/SonaraHQ/SonaraSrc) settings, from a browser or a phone. You run it next to your nodes. The settings need SonaraSrc 1.5.0 or later with a `configPassword`, the metrics work on any Lavalink 4 node.

## Docker

```bash
curl -O https://raw.githubusercontent.com/SonaraHQ/SonaPanel/main/web/compose.yml
curl -o sonapanel.toml https://raw.githubusercontent.com/SonaraHQ/SonaPanel/main/web/sonapanel.example.toml
```

Fill in `sonapanel.toml`, run `docker compose up -d`, then open http://localhost:8090.

On Windows or macOS, use [`compose.desktop.yml`](compose.desktop.yml) instead.

## Without Docker

Download `sonapanel-web-linux-x86_64.tar.gz`, or `aarch64` for ARM, from the [latest release](https://github.com/SonaraHQ/SonaPanel/releases/latest). It runs on every Linux distribution. Copy `sonapanel.example.toml` to `sonapanel.toml`, fill it in, then start `./sonapanel-web`.

## On your phone

Do not open the port to the internet without https. The simplest way is [Tailscale](https://tailscale.com/docs/features/tailscale-serve): run `tailscale serve --bg 8090`, open the address it gives on your phone, and add it to the home screen.

## License

[Apache License 2.0](LICENSE). The Archivo font is under the [SIL Open Font License](src/pages/assets/Archivo-OFL.txt).
