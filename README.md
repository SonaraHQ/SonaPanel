# SonaPanel

A native Windows app, written in Rust, that shows and changes the [SonaraSrc](https://github.com/SonaraHQ/SonaraSrc) settings of your Lavalink nodes while they play. It is optional: SonaraSrc works the same without it.

![The settings of a node in SonaPanel](.github/screenshot.png)

- **Several nodes:** add each one with its address and its two passwords, then apply a change to one node or to all of them.
- **Temporary by design:** a change lasts until the node restarts. "Copy for application.yml" gives the lines that make it permanent.
- **Secrets stay on the node:** it only says whether a key is set. You can replace or clear it, never read it.
- **Languages:** English, French, German, Spanish, Italian, Portuguese, Dutch and Polish. The app starts in the first language of Windows that it speaks. What a node answers itself stays in English.
- **Passwords:** Windows keeps them in its credential store. They go to the node, and nowhere else.

## Install

1. Download `sonapanel.exe` from the [latest release](https://github.com/SonaraHQ/SonaPanel/releases/latest). It is a single file that runs without an installation.
2. Windows may warn about an unknown publisher, because the app is not signed. Choose "More info", then "Run anyway", or build it yourself with the steps below.
3. Update SonaraSrc to 1.5.0 or later on each node, and give its config a password in `application.yml`:

   ```yaml
   plugins:
     sonara:
       configPassword: "another password than the one of the node"
   ```

4. Restart the node, then add it in SonaPanel with its address and both passwords.

## Shared nodes

Whoever has the config password of a node can turn its sources off, replace its keys and send its searches to another server. Do not set one on a node you share with people you do not trust. The [SonaraSrc README](https://github.com/SonaraHQ/SonaraSrc#changing-the-config-at-runtime) lists the risks, such as the keys in the logs of the node.

## Build

You need [Rust](https://rustup.rs) with the MSVC toolchain and the Windows SDK.

```sh
cargo build --release
```

The app is `target/release/sonapanel.exe`. No GitHub workflow builds it: the releases come from this command.

The window is drawn with [egui](https://github.com/emilk/egui) and DirectX 12, without a web engine. To add a language, copy `src/text/en.rs`, translate it and list it in `src/text.rs`. A missing sentence does not compile.

## Contributing

Start from the `dev` branch and open your pull request against it. `dev` is kept up to date with `main`, and every change is tested there before a release.

## Security

Please report security issues privately through GitHub Security Advisories for this repository rather than opening a public issue.

## License

SonaPanel is under the [Apache License 2.0](LICENSE). The Archivo font is under the [SIL Open Font License](assets/Archivo-OFL.txt).
