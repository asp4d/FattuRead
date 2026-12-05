# Desktop architecture

**Status** · Accepted for the development preview

Use Tauri 2 with locally bundled HTML, CSS and JavaScript. The system WebView keeps FattuRead’s assets small and uses the OS’s rendering and accessibility support. WebView behavior varies across WebKitGTK, WebView2 and WKWebView, so print output requires native verification. A bundled Chromium shell or separate HTTP server adds deployment and runtime overhead. Qt is outside the project constraints.

The Cargo workspace defaults to the GUI-independent `invoice-core` package. The desktop target uses Tauri’s global IPC API with local-only capabilities for the document viewer, Settings and About. The native menu reads the same language catalogs as the WebViews. Settings saves preferences and notifies the other windows when they change. About links open the two fixed author URLs through the system browser. Rust obtains a path from the native picker or the process arguments. The viewer receives the display filename, typed invoice data and error codes. File reads and parsing run on blocking workers. Screen and print layouts consume the same model through text nodes.

## Direct dependencies

| Crate | Locked version | Declared license | Role |
| --- | --- | --- | --- |
| `tauri` | 2.13.0 | Apache-2.0 OR MIT | System WebView shell and scoped IPC |
| `tauri-build` | 2.8.0 | Apache-2.0 OR MIT | Embeds assets, metadata and capability configuration |
| `tauri-plugin-dialog` | 2.9.0 | Apache-2.0 OR MIT | Rust-side native file picker |
| `serde` | 1.0.229 | MIT OR Apache-2.0 | Serialization for models and errors |
| `serde_json` | 1.0.154 | MIT OR Apache-2.0 | Loads bundled translations for the native menu |
| `xml` | 1.4.0 | MIT | Streaming XML, namespace resolution and encoding support |
| `libc` | 0.2.191 | MIT OR Apache-2.0 | Unix `O_NONBLOCK` flag when opening a candidate invoice |
| `open` | 5.4.5 | MIT | Opens the fixed author URLs in the system browser |

Rust 1.94.0 is the declared minimum for the locked workspace and is required by the selected dialog release. Dialog 2.9 and Tauri 2.13 use compatible GTK bindings. Licenses in the table are from the selected crate manifests. The transitive license review and distribution notices are release work. [Tauri upstream](https://github.com/tauri-apps/tauri) · [Tauri capabilities](https://v2.tauri.app/security/capabilities/)

The `xml` crate supplies pull events with resolved namespaces, parser limits and built-in UTF-16 decoding. The reader rejects the DTD event, checks resource limits and builds the viewer’s projection. `quick-xml` was considered and would require a separate UTF-16 decoder and more document-level event validation in the viewer. `fatturapa` 0.2.2 is MIT-licensed and has high-level schema models. Its `from_reader` buffers the input and its public read entry points supply no caller-configurable depth or event limits. Use the bounded projection for the preview and evaluate field coverage against official XSDs as it grows. [xml crate](https://docs.rs/xml/1.4.0/xml/) · [quick-xml crate](https://docs.rs/quick-xml/0.42.0/quick_xml/) · [fatturapa source](https://docs.rs/crate/fatturapa/0.2.2/source/src/lib.rs)
