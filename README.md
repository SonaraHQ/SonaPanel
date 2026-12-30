# SonaPanel

A native app for Windows and Linux, written in Rust, that shows the metrics of your Lavalink nodes, and changes their [SonaraSrc](https://github.com/SonaraHQ/SonaraSrc) settings while they play. It is optional: SonaraSrc works the same without it.

![The settings of a node in SonaPanel](.github/screenshot.png)

- **Metrics:** players, processor and memory of each node over the last hour, on any Lavalink 4 node.
- **Several nodes:** add each one with its address and its passwords, then apply a change to one node or to all of them.
- **Temporary by design:** a change lasts until the node restarts. "Copy for application.yml" gives the lines that make it permanent.
- **Secrets stay on the node:** it only says whether a key is set. You can replace or clear it, never read it.
- **Languages:** English, French, German, Spanish, Italian, Portuguese, Dutch and Polish. The app starts in the first language of your system that it speaks. What a node answers itself stays in English.
- **Passwords:** your system keeps them in its credential store. They go to the node, and nowhere else.

## Install

1. Download the app from the [latest release](https://github.com/SonaraHQ/SonaPanel/releases/latest) and start it. It runs without an installation.
   - **Windows:** `sonapanel.exe`. Windows may warn about an unknown publisher, because the app is not signed. Choose "More info", then "Run anyway", or build it yourself with the steps below.
   - **Linux:** `sonapanel-linux-x86_64.tar.gz`, for x86-64 distributions from Ubuntu 22.04 or Debian 12 on. It needs OpenSSL 3, Vulkan or OpenGL, and a password store such as GNOME Keyring or KWallet.
2. Update SonaraSrc to 1.5.0 or later on each node, and give its config a password in `application.yml`:

   ```yaml
   plugins:
     sonara:
       configPassword: "another password than the one of the node"
   ```

3. Restart the node, then add it in SonaPanel with its address and both passwords.

## In a browser

[SonaPanel Web](web/README.md) shows the same metrics and settings in a browser or on a phone. You host it yourself, with Docker or on any Linux distribution.

## Shared nodes

Whoever has the config password of a node can turn its sources off, replace its keys and send its searches to another server. Do not set one on a node you share with people you do not trust. The [SonaraSrc README](https://github.com/SonaraHQ/SonaraSrc#changing-the-config-at-runtime) lists the risks, such as the keys in the logs of the node.

## Build

The app is in the [`app`](app) folder. You need [Rust](https://rustup.rs), and the Windows SDK on Windows or `gcc`, `pkg-config` and the OpenSSL headers on Linux.

```sh
cd app
cargo build --release
```

The result is in `app/target/release`. To make the Linux archive of a release on any system with Docker, from the root of the repository:

```sh
docker build -f app/linux/Dockerfile -o app/target/linux .
```

No GitHub workflow builds the app: the releases come from these commands. To add it to the menu of a Linux desktop, copy `sonapanel` to `~/.local/bin`, the `.desktop` file to `~/.local/share/applications` and the icon to `~/.local/share/icons`.

The window is drawn with [egui](https://github.com/emilk/egui) and DirectX 12, Vulkan or OpenGL, without a web engine. To add a language, copy `app/src/text/en.rs`, translate it and list it in `app/src/text/mod.rs`. A missing sentence does not compile.

## Contributing

Start from the `dev` branch and open your pull request against it. `dev` is kept up to date with `main`, and every change is tested there before a release.

## License

SonaPanel is under the [Apache License 2.0](LICENSE). The Archivo font is under the [SIL Open Font License](app/assets/Archivo-OFL.txt).
