# FattuRead development rules

- Follow the roadmap and privacy requirements in [FattuRead_PROJECT_SPEC.md](FattuRead_PROJECT_SPEC.md).
- Use stable Rust, edition 2024, and Tauri 2 with local HTML, CSS and JavaScript. Keep the workspace lockfile current and the invoice core testable without desktop libraries. The runtime uses the system WebView and works offline.
- Keep invoice I/O, input limits, XML parsing and typed data in Rust. Open only user-selected local files and read them without writing or persisting invoice contents or paths. Use synthetic fixtures.
- Resolve XML namespaces, reject DTDs, bound input and parser work, and surface typed localized errors. Keep optional and lexical values intact. Insert document data through text nodes.
- Keep one current document, and scope Tauri commands and capabilities to the viewer. Keep Italian, English, French and German catalogs in sync.
- Verify printing through each platform’s native dialog and report actual results. Confirm the project name and license with the owner before publishing.
