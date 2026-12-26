# topsi-release

The `release` package of [topsinoty.com](https://github.com/topsinoty/portfolio): a WebAssembly component that provides `release@1` and brings its interface in `wit/release@1.wit`.

Install it from the system's terminal with `pkgm install https://topsinoty.github.io/topsi-release/<version>/package.toml`.

Tagging `v<version>` (matching `package.toml`) builds the component and publishes `package.toml` with `package.wasm` and `wit/` beside it to GitHub Pages under `<version>/` and to the GitHub release.

`wit/` and `topsi-core` are pinned to portfolio commit `d9584068b17b`.
