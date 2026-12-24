# SonaPanel

A Windows app that shows and changes the [SonaraSrc](https://github.com/SonaraHQ/SonaraSrc) settings of your Lavalink nodes while they play.

- **Several nodes:** add each one with its address and its two passwords, then apply a change to one node or to all of them.
- **Temporary by design:** a change lasts until the node restarts. "Copy for application.yml" gives the lines that make it permanent.
- **Secrets stay on the node:** it only says whether a key is set. You can replace or clear it, never read it.
- **Passwords:** Windows keeps them in its credential store. The page of the app never receives them.

Each node needs SonaraSrc 1.5.0 or later, with a password for its config in `application.yml`:

```yaml
plugins:
  sonara:
    configPassword: "another password than the one of the node"
```

## Shared nodes

Whoever has the config password of a node can turn its sources off, replace its keys and send its searches to another server. Do not set one on a node you share with people you do not trust. The [SonaraSrc README](https://github.com/SonaraHQ/SonaraSrc/tree/dev#changing-the-config-at-runtime) lists the risks, such as the keys in the logs of the node.

## Build

You need Rust, Node.js, pnpm and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri build
```

The installer lands in `src-tauri/target/release/bundle/nsis`.
