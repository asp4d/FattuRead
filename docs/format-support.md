# Format support

The initial reader uses the ordinary FPR12 and FPA12 schemas, revision 1.2.4, downloaded from the official FatturaPA portal on 2026-12-04. The root is `FatturaElettronica` in `http://ivaservizi.agenziaentrate.gov.it/docs/xsd/fatture/v1.2`. The schemas declare the root globally and use unqualified local elements. The viewer also accepts descendants in the same ordinary namespace for interoperability. Foreign namespaces cannot contribute fields to the display model. The root’s unqualified `versione` must agree with `FormatoTrasmissione`. The simplified root uses the separate `/v1.0` namespace and receives an unsupported-format error. [FPR12 1.2.4](https://www.fatturapa.gov.it/export/documenti/fatturapa/v1.5/Schema_VFPR12_v1.2.4.xsd) · [FPA12 1.2.4](https://www.fatturapa.gov.it/export/documenti/fatturapa/v1.5/Schema_VFPA12_v1.2.4.xsd) · [FSM10 1.0.3](https://www.fatturapa.gov.it/export/documenti/fatturapa/v1.5/Schema_VFSM10_v1.0.3.xsd)

| Group | Development preview |
| --- | --- |
| Transmission | Format identifier and basic structure |
| Parties | Supplier and customer organization or personal name |
| General data | Document type, date, number, currency and optional declared total |
| Items | Description, quantity, unit price, VAT rate and line total |
| Bodies | Separate view for each body, printed in input order |
| Pending field coverage | Addresses, identifiers, references, item adjustments, tax summary, payments, supplementary sections and attachment metadata |

Numeric values and IDs are carried as strings and missing optional values remain absent. Attachment content is discarded during parsing. The format checks are for document recognition and reading. XSD validation, SdI checks and signature verification are outside the preview.

Defaults are 32 MiB input, 128 element levels, 200,000 XML reader events, 1 MiB of decoded text per ordinary element, 100 bodies, and 20,000 line items per document. An ignored attachment payload has a separate 24 MiB decoded text limit within the overall input bound. Parser configuration also bounds tag and attribute sizes. DTDs are rejected before processing document content. UTF-8, UTF-16 LE and BE, ISO-8859-1, and US-ASCII are recognized. UTF-16 input without a BOM is recognized when it starts with an encoded `<`.
