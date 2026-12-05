# FattuRead — Project specification and coding agent instructions

**Status:** Initial specification / implementation brief  
**Working name:** FattuRead (provisional; verify name availability before publishing)  
**Product:** Lightweight, offline, open-source Italian electronic invoice viewer  
**Platforms:** Linux, Windows, macOS  
**Languages:** Italian (`it`), English (`en`), French (`fr`), German (`de`)  
**Proposed license:** MIT (owner to confirm before public release)

## 1. Mission

Build the equivalent of a minimal PDF reader for Italian FatturaPA electronic invoices. A user should be able to double-click an invoice in their file manager, read a clean representation, zoom, print or save a PDF, and close the program. The original XML must remain untouched. No account, registration, import workflow, invoice database, or internet connection is necessary.

This is a read-only document viewer, not an accounting program, invoice editor, tax compliance service or electronic invoice transmission client. The design priorities, in order, are correctness and privacy, simplicity, cross-platform reliability, accessibility, and low resource use.

### Naming

Use `FattuRead` and `fatturead` as provisional display and package names. Keep the product name and bundle identifier centralized; use a placeholder reverse-DNS identifier such as `org.fatturead.viewer` until the maintainer selects the actual identifier. Alternatives: FatturaLens, FatturaView, FattuRead, FatturaLite, OpenFattura. None has been cleared for trademark or package-name availability.

## 2. Non-negotiable technical constraints

- Rust is the primary language; all file access, XML decoding, validation of input structure, invoice parsing, data modeling, and security-sensitive logic must be Rust.
- Use stable Rust, edition 2024, and Cargo. Declare and test the minimum supported Rust version after dependency selection. Commit `Cargo.lock` for reproducibility.
- **Do not use Qt**, C++/Qt bindings, Electron, a bundled Chromium engine, Python, or a separately running local HTTP server.
- Use Tauri 2 with its system WebView. Use plain HTML/CSS and minimal JavaScript for rendering and UI interactions; no React, Vue, Svelte, or other large frontend framework. Prefer static frontend assets and no Node runtime or npm build dependency if the selected Tauri tooling supports that layout. Cargo-based Tauri CLI is preferred.
- No database, cloud API, account, analytics, tracking, ads, remote assets, remote fonts, or automatic update checks in v0.1. Runtime must function offline. Build-time dependency downloads are allowed.
- The application source and application dependencies must be compatible with FOSS distribution; review licenses and provide required notices. System WebViews are platform prerequisites (WebView2 on Windows, WKWebView on macOS, WebKitGTK on Linux), not a claim that every OS component is open source. Document these dependencies honestly.
- Use minimal dependencies, with a reason for each. Avoid custom unsafe code. Do not write your own cryptographic or general XML parser.

### Initial dependencies to evaluate

| Dependency | Role |
|---|---|
| `tauri` v2 and `tauri-build` | Desktop shell, IPC, bundling |
| `tauri-plugin-dialog` | Native open/save dialogs |
| `tauri-plugin-single-instance` | Optional single-instance forwarding on Windows/Linux |
| `quick-xml` | Streaming XML parser; namespace and encoding support |
| `serde`, `serde_json` | Typed IPC, preferences and serialization |
| `rust_decimal` | Exact decimal arithmetic if needed; preserve original lexical values |
| `thiserror` | Typed, localizable errors |
| `base64` | Optional bounded attachment decoding, only when extraction is implemented |

Use the smallest compatible stable versions at scaffold time, lock dependencies, and record decisions. Evaluate the existing Rust `fatturapa` crate against official schemas and security requirements before writing extensive schema models; adopt it only if its license, behavior, resource limits and field coverage meet requirements. Do not silently add an invoice-generation feature just because a library supports it.

## 3. Deliverable scope

### v0.1 — required release features

- Open local `.xml` files via native File > Open, drag-and-drop, command line (`fatturead /path/to/invoice.xml`), and OS Open With / file-manager association.
- Recognize ordinary Italian FatturaPA formats `FPR12` (private sector) and `FPA12` (public administration). Inspect content, not merely the extension. Verify root name, namespaces and format identifiers using official specifications.
- Support invoices with multiple `FatturaElettronicaBody` elements. Display all bodies separately, with the shared header and a selector or navigation affordance; print all bodies by default with an optional current-body action.
- Render a readable A4-oriented invoice with supplier/customer details, item table, tax and total information, payment details, and additional populated fields.
- Offer zoom in/out/reset, normal scrolling, text selection and copy; no document editing.
- Print using the native system print dialog. Offer a clearly labeled PDF-saving workflow where the OS supports it, without implying a direct PDF export implementation that does not exist. See section 7.
- Four complete interface and invoice-label translations. Switch language without restarting or reopening the invoice.
- Clear localized errors for invalid XML, unsupported documents, encoding failures, inaccessible files, and resource limits.
- Save only innocuous preferences (language, theme, zoom, window geometry). No persistent invoice contents or recent-file history by default.
- Open/close invoices, display filename in window title, and return to an empty state without requiring an import or database.

### v0.2 — separately scoped enhancements

- Simplified FatturaPA (`FSM10`, distinct root and schema); in v0.1 detect and report it as unsupported, not as malformed.
- `.xml.p7m` signed invoices: extract encapsulated XML using an audited CMS/PKCS#7 library. Distinguish extraction from signature verification and clearly label unverified signatures. Do not imply legal validation. No need for this feature to ship v0.1.
- Attachment export after explicit confirmation, with size and filename checks. In v0.1 display metadata and indicate that the original XML retains attachment contents; do not auto-open attachments.
- Find-in-document, optional raw XML view (escaped as text), optional alternative layout, direct deterministic PDF export if the print workflow is insufficient.

### Explicitly excluded

Invoice editing/creation, transmission to SdI, PEC integration, bookkeeping, dashboards, customer lists, tax calculation, payment processing, OCR, document storage, batch importing, fiscal certification and unrelated e-invoice formats. Do not implement them without a new product decision.

## 4. Architecture and repository layout

Use one Cargo workspace with a UI-independent core and a Tauri application. Keep parsing and tests executable without a WebView or GUI system libraries.

```text
fatturead/
├── AGENTS.md                 # Short persistent coding-agent rules
├── README.md
├── LICENSE                   # Once confirmed by maintainer
├── Cargo.toml                # Workspace
├── Cargo.lock
├── rust-toolchain.toml
├── crates/
│   └── invoice-core/
│       ├── Cargo.toml
│       ├── src/
│       │   ├── lib.rs
│       │   ├── decode.rs
│       │   ├── parser.rs
│       │   ├── model.rs
│       │   ├── limits.rs
│       │   └── error.rs
│       └── tests/
├── src-tauri/
│   ├── Cargo.toml
│   ├── build.rs
│   ├── tauri.conf.json
│   ├── capabilities/
│   ├── icons/
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── commands.rs
│       ├── file_open.rs
│       └── preferences.rs
├── frontend/
│   ├── index.html
│   ├── app.js
│   ├── render.js
│   ├── i18n.js
│   ├── styles.css
│   ├── print.css
│   └── locales/{it,en,fr,de}.json
├── fixtures/                 # Synthetic or officially reusable examples
├── docs/                     # Decisions, compatibility and release notes
└── .github/workflows/
```

Adjust file structure if necessary, but retain the testable core boundary. Keep all assets bundled. Prefer the official Tauri IPC APIs or narrowly scoped static frontend bridge; document the choice. No generic filesystem read/write or shell command exposed to the UI.

Data flow: user-selected path -> bounded file read in Rust -> encoding normalization -> safe XML parsing -> typed invoice model -> narrowly scoped IPC -> DOM rendering using text nodes -> print stylesheet/system print dialog. Pass decimal amounts as strings across IPC so JavaScript cannot silently lose precision. Keep one current document in memory; release it on close/replacement.

Suggested core API: `parse_invoice(bytes: &[u8], limits: &ParseLimits) -> Result<InvoiceDocument, InvoiceError>`. Define serializable error codes and safe contextual arguments; translate them in the UI. Never return an unchecked raw HTML string from parsed XML. Optional fields must remain optional, distinct from zero or empty text.

## 5. FatturaPA parsing and document fidelity

Use the official FatturaPA XSDs and technical documentation as the authority, not a few sample files. Record schema revisions and download dates in `docs/format-support.md`. Ordinary FatturaPA format identifiers are not the same as a specification revision number. Do not claim XSD or SdI validation unless actually implemented and tested.

Handle actual qualified and unqualified element forms allowed by the schema. Resolve namespace URIs rather than assuming a prefix such as `p:` or treating all similarly named elements as FatturaPA. Accept valid UTF-8, BOM and declared encodings supported by the decoder; support UTF-16 LE/BE via an appropriate transcoding path or report a clear unsupported encoding error. `quick-xml` low-level readers alone are insufficient for UTF-16. Ensure malformed encodings are not silently replaced.

Map and render these fields when present, preserving grouping and repeated values:

- Header: `DatiTrasmissione`, `CedentePrestatore`, `CessionarioCommittente`, optional tax representative, intermediary and issuer. Legal names or personal names, VAT number, fiscal code, addresses, contact data, recipient code and PEC.
- General data: `TipoDocumento`, `Divisa`, `Data`, `Numero`, `ImportoTotaleDocumento`, `Causale`, stamp duty, withholding, pension fund, discounts/charges, rounding, referenced orders/contracts/agreements/invoices, transport and delivery data.
- Items: `DettaglioLinee` including descriptions, quantity, unit, unit price, line adjustments, line amount, VAT percentage, nature code, article identifiers and relevant supplementary fields.
- Tax: `DatiRiepilogo`, taxable amount, tax, tax nature, collectability, rounding, and legal reference.
- Payments: `DatiPagamento` and every `DettaglioPagamento` (method, amount, dates, beneficiary, IBAN and other optional fields).
- Attachments: name, format, description and explicit non-extraction notice in v0.1. Do not send base64 payloads to the WebView.

Display exact source values for financial and legal fields; do not infer missing totals, overwrite declared totals, convert currencies, recalculate tax, or translate the invoice's free-text content. Preserve invoice identifiers, leading zeroes, codes, signs and decimal precision. Localize presentation of numeric/date values only when lossless and unambiguous. For unknown codes, display the original code; for known codes, display localized description plus original code. Use a supplementary details section to avoid silently hiding meaningful populated fields not covered by the summary layout. Maintain a schema coverage checklist and document intentionally omitted data. Distinguish a display warning from fiscal validity.

## 6. User interface and internationalization

Use one document window with an empty state and standard desktop menus. Edit > Settings and Help > About open separate system windows. No dashboard, sidebar or mandatory startup wizard. Use a readable system font, light/dark/system themes (paper remains legible), keyboard navigation, visible focus, adequate contrast, selectable text and semantic HTML tables/headings. Handle long item descriptions, addresses, translations, and high-DPI displays without clipping.

```text
File   Edit   View   Help
-------------------------------------------------------
                    INVOICE / FATTURA
  Supplier                            Customer
  Invoice number, date, type, currency
  ---------------------------------------------------
  Description      Quantity   Unit price   VAT   Total
  ...
  Tax summary                           Document total
  Payment terms / additional details
-------------------------------------------------------
```

Shortcuts: Ctrl/Cmd+O open, Ctrl/Cmd+P print, Ctrl/Cmd+W close document/window as appropriate, Ctrl/Cmd+Plus/Minus/0 zoom. Avoid overriding standard OS shortcuts without justification.

Provide complete translation catalogs from day one. Detect OS language at first launch, reduce regional locale codes to supported languages, and fall back to English. Allow persistent explicit choice: Italiano, English, Français, Deutsch. Update `document.lang` and all labels, menu items, tooltips, errors, document headings, and print labels when switching. Keep UI locale distinct from invoice content and currency; don't assume all invoices use EUR. Do not use flags to represent languages.

Example keys (translate remaining keys with native-quality terminology; have a human review legal terminology):

| Key | it | en | fr | de |
|---|---|---|---|---|
| `action.open` | Apri | Open | Ouvrir | Öffnen |
| `action.print` | Stampa | Print | Imprimer | Drucken |
| `action.save_pdf` | Salva come PDF | Save as PDF | Enregistrer en PDF | Als PDF speichern |
| `invoice.title` | Fattura | Invoice | Facture | Rechnung |
| `invoice.supplier` | Cedente/prestatore | Supplier | Fournisseur | Lieferant |
| `invoice.customer` | Cessionario/committente | Customer | Client | Kunde |
| `invoice.vat` | IVA | VAT | TVA | MwSt. |
| `invoice.taxable` | Imponibile | Taxable amount | Base imposable | Bemessungsgrundlage |
| `invoice.total` | Totale documento | Document total | Total du document | Rechnungsbetrag |

Test catalog key parity and runtime fallback. Use safe placeholder substitution; never concatenate translated sentence fragments or insert translations as HTML. Ensure native menu rebuilds, errors and document print output follow selected language; OS-owned print/file dialogs may follow OS language instead.

## 7. Printing and PDF output — validate first

Cross-platform printing is a release-critical technical risk. Before investing in complete UI or parser, build a small Tauri spike with a synthetic multi-page document. Invoke `window.print()`; the Rust WebView print method has platform limitations. Test on Windows/WebView2, Linux/WebKitGTK and macOS/WKWebView. Do not claim working print based on compilation or headless tests alone.

Use `@media print` and `@page` rules: A4 portrait default with sensible margins, black text on white, no app chrome, consistent column widths, repeated table headers where supported, page breaks between invoice bodies, and no clipped or lost content. Avoid fixed-height scroll containers in print. Long rows must split rather than disappear. Print must ignore screen zoom and honor the document language. Wait for rendering to finish before invoking the print dialog. Cancellation must leave the app unchanged.

The v0.1 PDF action may guide users to the OS print-to-PDF destination (e.g. system PDF output on macOS and Windows, or Print to File on supported Linux configurations). If no PDF destination exists, show a truthful localized explanation. Do not silently choose printers or output paths. Clearly distinguish this workflow from direct export. If portable PDF saving cannot be achieved reliably through print dialogs, propose a bounded platform adapter or a pure-Rust PDF renderer as a subsequent milestone; evaluate text embedding, font licensing, pagination, fidelity and dependency impact before adopting it.

## 8. File-manager integration and security

- Open files received at launch and while the application is running. On Windows/Linux support file path arguments and forwarding from second instances; on macOS handle the native file-open event as well as command-line paths. Confirm exact Tauri APIs against the pinned version. Preserve paths with Unicode, spaces and non-UTF-8 platform paths where possible; do not use shell string interpolation. Queue open requests until the frontend is ready.
- Register support for XML through appropriate OS package metadata, with user-controlled Open With/default selection. `.xml` is a generic extension: never force all XML files to open in FattuRead. Reject unrelated XML gracefully. Check behavior using installed packages, not just development mode.
- Treat every document as hostile input. Read regular files selected by the user; no directory traversal, URI fetching, archive auto-extraction or background directory scanning. Bound actual bytes read, not only file metadata. Perform parsing off the UI thread; cancel or discard stale results.
- Initial configurable safety limits: 32 MiB input, depth 128, 200,000 XML events/nodes as defined in the implementation, 1 MiB per ordinary text field, maximum 100 invoice bodies and 20,000 line items, with an explicitly separate bound for ignored attachment payloads. Validate against representative invoices and adjust documented limits if necessary. Check limits before large allocation where feasible.
- Reject DTDs and arbitrary named entities; accept predefined XML entities and valid numeric character references. Never fetch external entities, schemas, stylesheets or URLs. Ignore untrusted stylesheet processing instructions. Reject trailing invalid XML and truncated structures; test full well-formedness, namespace resolution and duplicate attributes as appropriate. Do not rely on a filename regex or simple string scan as the only XML safety control.
- Never render raw invoice XML as a WebView document or use invoice text in `innerHTML`, script, CSS or URL attributes. Render using `textContent` and structured DOM nodes. Treat URLs and IBANs as inert text unless the user explicitly copies them.
- Restrict Tauri capabilities and IPC commands to local application UI; deny remote navigation, popups, unnecessary plugins and network capabilities; configure a restrictive CSP compatible with the selected Tauri IPC transport. No broad filesystem permissions. Rust commands must enforce their own path and size constraints; allow only paths supplied through approved dialog/drop/OS-open flows (prefer opaque handles or backend-managed selection). Do not expose a generic `read_file(path)` to arbitrary frontend code.
- Do not log full XML, personal information, filenames/paths containing customer information, or payment details. Use synthetic fixtures only. No invoice cache, recent files, crash uploads, or thumbnails. Never modify original invoices. If attachments are later supported, sanitize filenames and require explicit save location; no automatic opening or execution.

## 9. Testing, packaging, and release criteria

Core tests: valid FPR12 and FPA12, multiple bodies and payments, tax exemptions, discounts, withholding, reverse charge and credit notes, foreign currencies, missing optional totals, negative and high-precision decimals, Unicode and XML escaping, namespace prefixes, BOM/UTF-16, malformed XML, unrelated XML, unsupported FSM10, DTD/entity attacks, excessive nesting, oversized input and attachment payloads, and hostile HTML-looking descriptions. Use golden typed-model fixtures and assert all source values preserved. Add a parser fuzz target or property tests for panic-free bounded handling of arbitrary bytes. Include no real personal data.

GUI/manual acceptance tests on all three platforms:

- Open, drop, close and reopen invoices without an internet connection; installed-app file association works when invoked via Open With, including an already running instance.
- Compare sample output to the source XML and official schema field meanings. Multi-body invoice shows and prints every body. Missing amounts remain missing, not zero.
- Print to real or virtual printer and inspect PDF output for a one-page and multi-page invoice; verify page breaks, totals, all lines, page edges, long descriptions and accented characters in all languages. Record failures by platform and WebView version.
- Switch all four languages, including errors and printing; restart to check preferences. Test keyboard and screen-reader access.
- Verify original invoice SHA-256 before/after viewing; no unexpected network requests; no leftover app-created invoice copies in normal operation. Explain system print spooler and OS cache behavior separately.
- Measure startup, peak RAM and package size in release builds on representative machines; report real measurements, not estimates. Initial aspirational targets: first usable window within 2 seconds warm, parsing a 1 MiB file within 250 ms on an ordinary modern machine. Report hardware and conditions; optimize only measured bottlenecks.

CI: format (`cargo fmt --all -- --check`), lint (`cargo clippy` with warnings denied for project targets), core tests, workspace tests on appropriate desktop runners, locale parity and dependency/license checks (e.g. cargo-deny and cargo-audit). Use platform-native build runners with pinned, maintained action versions and minimal permissions. Package via Tauri for Windows x64 (MSI/NSIS), macOS arm64 and x64 (DMG/app), Linux x64 (deb and AppImage where practical). Treat Linux arm64/Windows arm64 as follow-up unless tested. Document Linux WebKitGTK prerequisites and Windows WebView2 offline installation option; verify macOS signing/notarization and Windows signing requirements. Unsigned development artifacts must be labeled; don't tell users to disable security features. Signing credentials are never committed. Produce SHA-256 checksums, license notices and a changelog. Do not promise universal compatibility before testing.

## 10. Instructions to the coding agent: setup and milestones

**Implement the project, do not merely restate this specification.** Work in small, reviewable increments. If a repository already exists, inspect it and preserve unrelated changes. Do not invent test results, claim to have built on an OS unavailable to you, publish packages, or push commits without permission.

### Milestone 0 — scaffold and technical spike

1. Inspect available tools and repository; record actual Rust/Tauri versions and platform prerequisites. Check dependency licenses and relevant official documentation. Create a short architecture decision record documenting Tauri, its system-WebView tradeoff and alternatives; no Qt.
2. Initialize the workspace and scaffold a minimal Tauri window, local assets, four complete catalogs for the initial UI, project README and short `AGENTS.md` repeating hard constraints. Create `.gitignore` and a toolchain file. Mark the proposed license and working name as provisional if not confirmed.
3. Implement a synthetic invoice screen, language switcher, and a real print action with print stylesheet. Test whatever platform is available and write an explicit manual checklist for the other two. Determine whether print-to-PDF is sufficient; do not silently substitute a fake export button.
4. Add a minimal core crate with typed model/error skeleton, synthetic XML fixtures and working unit test. Add open-file wiring with controlled IPC. Run formatting, tests and a build on available platforms. Supply exact build/run commands in README.

### Milestone 1 — invoice core and reader

Implement safe FPR12/FPA12 parsing, complete typed representation, localized invoice view, zoom/selection, errors, and multi-body support. Write regression/security tests and schema coverage documentation before extending feature scope.

### Milestone 2 — desktop lifecycle and printing

Complete OS file-open behavior, native menu/shortcuts, preference persistence, print/PDF workflow, accessibility and privacy checks. Confirm translations and print output across platforms.

### Milestone 3 — distribution

Complete the CI matrix, package installation tests, dependency and license review, performance baseline, documentation and reproducible-build notes. Release v0.1 only after required platform acceptance criteria pass or explicitly label incomplete platforms as experimental.

**For the first coding session:** complete milestone 0 as far as the actual environment allows. Finish with a concise report: files created/changed, architecture decisions, commands executed and actual results, unresolved blockers, and next milestone. Make build assumptions and manual testing gaps explicit. Do not implement accounting features or optional enhancements during scaffolding.

## 11. Reference links

Use current official documentation and verify the APIs against pinned versions rather than assuming that examples for older versions still work.

- FatturaPA portal and technical specifications: <https://www.fatturapa.gov.it/>
- Italian Revenue Agency: <https://www.agenziaentrate.gov.it/>
- Tauri 2 documentation: <https://v2.tauri.app/>
- Tauri prerequisites: <https://v2.tauri.app/start/prerequisites/>
- Tauri configuration and file associations: <https://v2.tauri.app/reference/config/>
- Native dialogs: <https://v2.tauri.app/plugin/dialog/>
- Single instance: <https://v2.tauri.app/plugin/single-instance/>
- Capabilities: <https://v2.tauri.app/reference/acl/capability/>
- WebView print API and platform caveat: <https://docs.rs/tauri/latest/tauri/webview/struct.WebviewWindow.html>
- Quick XML: <https://docs.rs/quick-xml/latest/quick_xml/>
- Existing FatturaPA Rust crate (evaluate, not a mandatory dependency): <https://docs.rs/fatturapa/latest/fatturapa/>
- Cargo: <https://doc.rust-lang.org/cargo/>

## 12. Owner decisions pending

This brief deliberately defaults to Tauri 2, MIT, a minimal static web frontend, the working name FattuRead, ordinary unsigned XML as the first release, and optional P7M/simplified-invoice support later. These choices are recommendations, not confirmed owner requirements. Before public distribution, confirm the final name/identifier, license, target OS versions/architectures, signing strategy, native-language terminology, and whether direct PDF file generation (rather than system print-to-PDF) is mandatory. The Rust/no-Qt constraint, Linux/Windows/macOS support, four specified languages, and a simple read-only XML viewing/printing workflow are fixed requirements.
