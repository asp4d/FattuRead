# FattuRead

<p align="center">
  <img src="src-tauri/icons/icon.png" alt="FattuRead app icon">
</p>

FattuRead 0.1.1 is an offline desktop viewer for Italian FatturaPA electronic invoices. It opens local XML files in read-only mode. FattuRead, `fatturead`, and `org.fatturead.viewer` are provisional names and identifiers.

## Development preview

Open a file through **File → Open invoice** or pass its path at launch. **View sample invoice** opens a synthetic two-invoice document with a long item table. The body selector changes the invoice on screen. **Print** submits all invoice bodies to the system print dialog. **Save as PDF…** opens the same dialog with guidance on choosing a PDF destination when the system provides one. The **Edit** menu provides Copy and Select All. **Help → About** shows the app version and author links.

The preview reads ordinary FPR12 and FPA12 files and shows party names, document information, line items, and the stated document total when present. **Edit → Settings** and **Help → About** open separate desktop windows. Settings saves your language (Italian, English, French or German) and theme (System, Light or Dark) locally. Full field coverage, zoom and file-manager integration are subsequent milestones. [Format support](docs/format-support.md)

## Build and run

Install rustup and open a new terminal. On Linux and macOS, you can also activate its Cargo in your current shell by running `. "$HOME/.cargo/env"` after installation. [rustup installer](https://rustup.rs/)

From the project directory, install the pinned toolchain and check which versions your shell uses.

```sh
rustup toolchain install 1.94.0 --profile minimal --component rustfmt --component clippy
cargo --version
rustc --version
```

Cargo and rustc should each report `1.94.0`. If Cargo reports that `resolver = "3"` is invalid, the shell is finding an older Cargo on `PATH`. Reload the rustup environment or select the toolchain directly with `rustup run 1.94.0 cargo build --locked -p fatturead` after installing the platform prerequisites below.

Fetching Cargo dependencies requires build-time network access. The runtime uses the operating system’s WebView and local assets.

- On Debian/Ubuntu-based Linux, install the GTK and WebKitGTK development packages and compiler tools.

  ```sh
  sudo apt-get install build-essential pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libx11-dev
  ```

- On Windows, use the Rust MSVC toolchain, Microsoft C++ Build Tools with the Desktop development with C++ workload, and the Microsoft Edge WebView2 Runtime. An Evergreen standalone installer is available for offline setup. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) · [WebView2 distribution](https://developer.microsoft.com/microsoft-edge/webview2/)
- On macOS, install the Xcode Command Line Tools (`xcode-select --install`). WKWebView is provided by macOS. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

```sh
cargo build --locked -p fatturead
cargo run --locked -p fatturead
cargo run --locked -p fatturead -- fixtures/sample-invoice.xml
```

Cargo embeds the frontend directly. Once dependencies are cached, the same commands accept `--offline`. The Tauri CLI is optional for this preview. OS packaging is scheduled for a later milestone.

On Linux, build and launch the release executable from the project directory. It uses the installed GTK 3 and WebKitGTK 4.1 runtime libraries.

```sh
cargo build --locked --release -p fatturead
./target/release/fatturead fixtures/sample-invoice.xml
```

## Checks

```sh
cargo fmt --all -- --check
cargo test --locked -p invoice-core
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
node --test tests/locales.test.mjs
```

The core tests run without desktop libraries. Node 22 or later is needed only for the locale catalog and fallback tests. The [print checklist](docs/printing.md) records the tested environment and the remaining platform checks.

## License

FattuRead is licensed under the [MIT License](LICENSE).

## Author

Developed by **Alessandro Spadini**:

- **Website**: [spadini.dev](https://spadini.dev)
- **GitHub**: [@asp4d](https://github.com/asp4d)

## Donations

If you find InferDroid useful, you can support me on Ko-fi.

[![ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/H1K628T5SV)
