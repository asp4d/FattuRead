# Print spike acceptance

The sample has two invoice bodies. The first contains an explicit total, accented text and escaped XML characters. The second has enough rows to exercise multiple pages and its document total is absent. The print action calls `window.print()` after rendering settles. CSS sets an A4 portrait layout and starts each invoice body on a new page.

## Linux results

Tested on Linux Mint 22.3 x86-64 with WebKitGTK 2.52.6 and GTK 3.24.41 on a virtual X11 display. The native picker and a launch path with spaces and accents both opened the sample. Closing and reopening worked, and the source XML’s SHA-256 matched after viewing and printing.

The native print dialog opened and cancel retained the selected invoice. GTK **Print to File** produced a three-page A4 PDF with German labels, both bodies, all 36 rows in the longer body and the first body’s stated total. WebKitGTK omitted the table headings on the continuation page. [WebKit issue 17205](https://bugs.webkit.org/show_bug.cgi?id=17205)

With Dark selected in **Edit → Settings**, a second GTK **Print to File** test produced three A4 pages in black on white. The PDF included both invoice bodies and all 36 rows in the longer body, with the second body selected on screen. The source XML hash matched after printing.

The WebView uses a private session and the viewer keeps its document in memory. The GTK picker and print dialog recorded the selected file and PDF destination in the OS recent-files list during testing. System print services manage their own spool files.

## Windows and macOS

Run this checklist on Windows with WebView2 and on macOS with WKWebView. Record the OS build, WebView version, print destination and any discrepancies.

1. Start FattuRead and open the bundled sample. Close it, then reopen `fixtures/sample-invoice.xml` through the native file picker.
2. Select the second invoice using the selector above the document, then choose **File → Print**. Cancel once and verify that the selected invoice and scroll position stay in place.
3. Choose **Save as PDF…** and continue to the system dialog. Select **Microsoft Print to PDF** if available on Windows, or **PDF → Save as PDF** on macOS. Capture any failures to open the dialog or output destination.
4. Inspect the PDF at A4 size. Expect the first invoice followed by the second, repeated table headers where supported, visible first and last rows, correct page edges, and a blank space where the second invoice total would otherwise appear.
5. In **Edit → Settings**, switch through Italian, English, French and German. Inspect print headings, accented characters and invoice text in each language. Check a long description that wraps at a page boundary. Confirm that the Dark theme prints with black text on white.
6. Compare the opened XML’s SHA-256 before and after the test. Record cancellation behavior and any printer or PDF-spooler side effects.

Installed file associations, physical-printer checks and broader accessibility verification are release acceptance items.
