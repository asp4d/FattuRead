use invoice_core::{InvoiceError, InvoiceFormat, ParseLimits, parse_invoice};

const SAMPLE: &str = include_str!("../../../fixtures/sample-invoice.xml");

fn parse(xml: &str) -> Result<invoice_core::InvoiceDocument, InvoiceError> {
    parse_invoice(xml.as_bytes(), &ParseLimits::default())
}

#[test]
fn reads_every_body_and_preserves_source_values() {
    let document = parse(SAMPLE).unwrap();
    assert_eq!(document.format, InvoiceFormat::FPR12);
    assert_eq!(
        document.supplier.organization.as_deref(),
        Some("Officina Demo & Figli")
    );
    assert_eq!(
        document.customer.organization.as_deref(),
        Some("Studio Città Dimostrativa")
    );
    assert_eq!(document.bodies.len(), 2);

    let first = &document.bodies[0];
    assert_eq!(first.number.as_deref(), Some("0001/DEMO"));
    assert_eq!(first.total.as_deref(), Some("151.28"));
    assert_eq!(first.lines[0].unit_price.as_deref(), Some("90.00000000"));
    assert_eq!(
        first.lines[2].description.as_deref(),
        Some("Materiale: carta & cartone · test <campione>")
    );
    assert_eq!(document.bodies[1].total, None);
    assert_eq!(document.bodies[1].lines.len(), 36);
}

#[test]
fn resolves_namespaces_and_checks_the_declared_format() {
    let fpa = SAMPLE
        .replace("FPR12", "FPA12")
        .replace("p:Fattura", "sample:Fattura")
        .replace("xmlns:p=", "xmlns:sample=");
    assert_eq!(parse(&fpa).unwrap().format, InvoiceFormat::FPA12);

    let default_namespace = SAMPLE
        .replace("p:FatturaElettronica", "FatturaElettronica")
        .replace("xmlns:p=", "xmlns=");
    assert_eq!(parse(&default_namespace).unwrap(), parse(SAMPLE).unwrap());

    let foreign = SAMPLE.replacen(
        "<Denominazione>",
        "<Denominazione xmlns=\"urn:foreign\">",
        1,
    );
    assert_eq!(parse(&foreign).unwrap().supplier.organization, None);

    let wrong_root = SAMPLE.replace(
        "http://ivaservizi.agenziaentrate.gov.it/docs/xsd/fatture/v1.2",
        "urn:foreign",
    );
    assert_eq!(parse(&wrong_root), Err(InvoiceError::UnsupportedDocument));
    let wrong_version = SAMPLE.replacen("FPR12", "FPA12", 1);
    assert_eq!(
        parse(&wrong_version),
        Err(InvoiceError::InvalidInvoiceStructure)
    );

    let simplified = "<FatturaElettronicaSemplificata xmlns=\"http://ivaservizi.agenziaentrate.gov.it/docs/xsd/fatture/v1.0\" versione=\"FSM10\"/>";
    assert_eq!(
        parse(simplified),
        Err(InvoiceError::UnsupportedSimplifiedInvoice)
    );
}

#[test]
fn accepts_boms_and_strict_utf16() {
    let utf8 = format!("\u{feff}{SAMPLE}");
    assert_eq!(parse(&utf8).unwrap(), parse(SAMPLE).unwrap());

    for little_endian in [true, false] {
        let xml = SAMPLE.replace("UTF-8", "UTF-16");
        let mut bytes = if little_endian {
            vec![0xff, 0xfe]
        } else {
            vec![0xfe, 0xff]
        };
        for code in xml.encode_utf16() {
            bytes.extend(if little_endian {
                code.to_le_bytes()
            } else {
                code.to_be_bytes()
            });
        }

        let limits = ParseLimits::default();
        assert_eq!(
            parse_invoice(&bytes, &limits).unwrap(),
            parse(SAMPLE).unwrap()
        );
        assert_eq!(
            parse_invoice(&bytes[2..], &limits).unwrap(),
            parse(SAMPLE).unwrap()
        );
        bytes.pop();
        assert_eq!(
            parse_invoice(&bytes, &limits),
            Err(InvoiceError::InvalidEncoding)
        );
    }

    let unknown = SAMPLE.replace("UTF-8", "UTF-8-typo");
    assert_eq!(parse(&unknown), Err(InvoiceError::InvalidEncoding));

    let mut bad_utf8 = SAMPLE.as_bytes().to_vec();
    let index = SAMPLE.find("Officina").unwrap();
    bad_utf8[index] = 0xff;
    assert_eq!(
        parse_invoice(&bad_utf8, &ParseLimits::default()),
        Err(InvoiceError::InvalidEncoding)
    );
}

#[test]
fn rejects_dtd_entities_and_malformed_trailing_content() {
    let dtd = SAMPLE.replace(
        "<p:FatturaElettronica ",
        "<!DOCTYPE p:FatturaElettronica [<!ENTITY demo 'value'>]><p:FatturaElettronica ",
    );
    assert_eq!(parse(&dtd), Err(InvoiceError::DocumentTypeDeclaration));

    for invalid in [
        format!("{SAMPLE}<extra/>"),
        format!("{SAMPLE}garbage"),
        SAMPLE.replace("</p:FatturaElettronica>", ""),
        SAMPLE.replace("&amp;", "&custom;"),
        SAMPLE.replace("&#xB7;", "&#0;"),
        SAMPLE.replacen(
            "versione=\"FPR12\"",
            "versione=\"FPR12\" versione=\"FPA12\"",
            1,
        ),
        SAMPLE.replacen(
            "versione=\"FPR12\"",
            "versione=\"FPR12\" xmlns:a=\"urn:same\" xmlns:b=\"urn:same\" a:x=\"1\" b:x=\"2\"",
            1,
        ),
        SAMPLE.replacen("<Denominazione>", "<unbound:Denominazione>", 1),
    ] {
        assert_eq!(parse(&invalid), Err(InvoiceError::InvalidXml));
    }
}

#[test]
fn enforces_bounds_on_input_structure_and_ignored_attachments() {
    let defaults = ParseLimits::default();
    for limits in [
        ParseLimits {
            input_bytes: 100,
            ..defaults
        },
        ParseLimits {
            depth: 3,
            ..defaults
        },
        ParseLimits {
            events: 20,
            ..defaults
        },
        ParseLimits {
            text_bytes: 36,
            ..defaults
        },
        ParseLimits {
            bodies: 1,
            ..defaults
        },
        ParseLimits {
            lines: 4,
            ..defaults
        },
    ] {
        assert_eq!(
            parse_invoice(SAMPLE.as_bytes(), &limits),
            Err(InvoiceError::ResourceLimit)
        );
    }

    let attachment = SAMPLE.replacen(
        "</FatturaElettronicaBody>",
        "<Allegati><NomeAttachment>sample.txt</NomeAttachment><Attachment>ZXNhbXBpbw==</Attachment></Allegati></FatturaElettronicaBody>",
        1,
    );
    let limits = ParseLimits {
        attachment_bytes: 11,
        ..defaults
    };
    assert_eq!(
        parse_invoice(attachment.as_bytes(), &limits),
        Err(InvoiceError::ResourceLimit)
    );
    assert_eq!(parse(&attachment).unwrap(), parse(SAMPLE).unwrap());
}
