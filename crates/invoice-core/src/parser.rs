use std::{collections::HashSet, io::ErrorKind as IoErrorKind};

use xml::{
    Encoding,
    attribute::OwnedAttribute,
    name::OwnedName,
    reader::{ErrorKind, ParserConfig, XmlEvent},
};

use crate::{
    InvoiceBody, InvoiceDocument, InvoiceError, InvoiceFormat, InvoiceLine, ParseLimits, Party,
};

const ORDINARY_NS: &str = "http://ivaservizi.agenziaentrate.gov.it/docs/xsd/fatture/v1.2";
const SIMPLIFIED_NS: &str = "http://ivaservizi.agenziaentrate.gov.it/docs/xsd/fatture/v1.0";

#[derive(Default)]
struct Element {
    name: String,
    text: String,
    children: Vec<Element>,
    has_child: bool,
}

impl Element {
    fn child(&self, name: &str) -> Option<&Self> {
        self.children.iter().find(|child| child.name == name)
    }

    fn required_child(&self, name: &str) -> Result<&Self, InvoiceError> {
        let mut matching = self.children.iter().filter(|child| child.name == name);
        match (matching.next(), matching.next()) {
            (Some(child), None) => Ok(child),
            _ => Err(InvoiceError::InvalidInvoiceStructure),
        }
    }

    fn value(&self, name: &str) -> Option<&str> {
        let child = self.child(name)?;
        (!child.has_child).then_some(child.text.as_str())
    }

    fn field(&self, name: &str) -> Option<String> {
        self.value(name).map(str::to_owned)
    }
}

struct Frame {
    element: Option<Element>,
    text_size: usize,
    attachment_payload: bool,
}

impl Frame {
    fn append(&mut self, text: &str, limits: &ParseLimits) -> Result<(), InvoiceError> {
        self.text_size = self.text_size.saturating_add(text.len());
        let limit = if self.attachment_payload {
            limits.attachment_bytes
        } else {
            limits.text_bytes
        };
        if self.text_size > limit {
            return Err(InvoiceError::ResourceLimit);
        }
        if let Some(element) = &mut self.element {
            element.text.push_str(text);
        }
        Ok(())
    }
}

pub fn parse_invoice(bytes: &[u8], limits: &ParseLimits) -> Result<InvoiceDocument, InvoiceError> {
    use InvoiceError::{InvalidEncoding, InvalidInvoiceStructure, InvalidXml, ResourceLimit};

    if bytes.len() > limits.input_bytes {
        return Err(ResourceLimit);
    }

    let utf16 = match bytes {
        [0, 0, 0xfe, 0xff, ..] | [0xff, 0xfe, 0, 0, ..] => return Err(InvalidEncoding),
        [0xff, 0xfe, ..] => Some((Encoding::Utf16Le, true)),
        [0xfe, 0xff, ..] => Some((Encoding::Utf16Be, true)),
        [b'<', 0, ..] => Some((Encoding::Utf16Le, false)),
        [0, b'<', ..] => Some((Encoding::Utf16Be, false)),
        _ => None,
    };
    if utf16.is_some() && !bytes.len().is_multiple_of(2) {
        return Err(InvalidEncoding);
    }

    let parser = ParserConfig::new()
        .override_encoding(utf16.filter(|(_, bom)| !bom).map(|(encoding, _)| encoding))
        .allow_multiple_root_elements(false)
        .ignore_comments(false)
        .max_name_length(1024)
        .max_attributes(256)
        .max_attribute_length(limits.text_bytes)
        .max_data_length(limits.text_bytes.max(limits.attachment_bytes))
        .create_reader(bytes);

    let mut frames: Vec<Frame> = Vec::new();
    let mut root = None;
    let mut format = None;
    let mut bodies = 0;
    let mut lines = 0;

    for (index, event) in parser.into_iter().enumerate() {
        if index >= limits.events {
            return Err(ResourceLimit);
        }
        match event.map_err(parser_error)? {
            XmlEvent::StartDocument { encoding, .. } => {
                check_encoding(&encoding, utf16.map(|(encoding, _)| encoding))?;
            }
            XmlEvent::Doctype { .. } => return Err(InvoiceError::DocumentTypeDeclaration),
            XmlEvent::StartElement {
                name, attributes, ..
            } => {
                if frames.len() >= limits.depth {
                    return Err(ResourceLimit);
                }
                check_attributes(&attributes)?;

                let parent = frames.last_mut();
                let (keep, attachment_payload) = if let Some(parent) = parent {
                    if let Some(parent) = parent.element.as_mut() {
                        parent.has_child = true;
                        let recognized =
                            matches!(name.namespace.as_deref(), None | Some(ORDINARY_NS));
                        let attachment_payload = recognized
                            && parent.name == "Allegati"
                            && name.local_name == "Attachment";
                        (recognized && !attachment_payload, attachment_payload)
                    } else {
                        (false, parent.attachment_payload)
                    }
                } else {
                    format = Some(read_format(&name, &attributes)?);
                    (true, false)
                };

                if keep && frames.len() == 1 && name.local_name == "FatturaElettronicaBody" {
                    bodies += 1;
                    if bodies > limits.bodies {
                        return Err(ResourceLimit);
                    }
                }
                if keep
                    && frames.len() == 3
                    && name.local_name == "DettaglioLinee"
                    && frames[1]
                        .element
                        .as_ref()
                        .is_some_and(|node| node.name == "FatturaElettronicaBody")
                    && frames[2]
                        .element
                        .as_ref()
                        .is_some_and(|node| node.name == "DatiBeniServizi")
                {
                    lines += 1;
                    if lines > limits.lines {
                        return Err(ResourceLimit);
                    }
                }

                frames.push(Frame {
                    element: keep.then(|| Element {
                        name: name.local_name,
                        ..Element::default()
                    }),
                    text_size: 0,
                    attachment_payload,
                });
            }
            XmlEvent::Characters(text) | XmlEvent::Whitespace(text) | XmlEvent::CData(text) => {
                if let Some(frame) = frames.last_mut() {
                    frame.append(&text, limits)?;
                }
            }
            XmlEvent::EndElement { .. } => {
                if let Some(element) = frames.pop().ok_or(InvalidXml)?.element {
                    if let Some(parent) = frames.last_mut() {
                        if let Some(parent) = &mut parent.element {
                            parent.children.push(element);
                        }
                    } else {
                        root = Some(element);
                    }
                }
            }
            XmlEvent::EndDocument => break,
            XmlEvent::ProcessingInstruction { .. } | XmlEvent::Comment(_) => (),
        }
    }

    let root = root.ok_or(InvalidXml)?;
    let format = format.ok_or(InvalidXml)?;
    let header = root.required_child("FatturaElettronicaHeader")?;
    let transmission = header.required_child("DatiTrasmissione")?;
    let expected = match format {
        InvoiceFormat::FPR12 => "FPR12",
        InvoiceFormat::FPA12 => "FPA12",
    };
    if transmission.value("FormatoTrasmissione") != Some(expected) || bodies == 0 {
        return Err(InvalidInvoiceStructure);
    }

    Ok(InvoiceDocument {
        format,
        supplier: party(header.required_child("CedentePrestatore")?)?,
        customer: party(header.required_child("CessionarioCommittente")?)?,
        bodies: root
            .children
            .iter()
            .filter(|element| element.name == "FatturaElettronicaBody")
            .map(body)
            .collect::<Result<_, _>>()?,
    })
}

fn read_format(
    name: &OwnedName,
    attributes: &[OwnedAttribute],
) -> Result<InvoiceFormat, InvoiceError> {
    use InvoiceError::{
        InvalidInvoiceStructure, UnsupportedDocument, UnsupportedSimplifiedInvoice,
    };

    match (name.namespace.as_deref(), name.local_name.as_str()) {
        (Some(SIMPLIFIED_NS), "FatturaElettronicaSemplificata") => {
            return Err(UnsupportedSimplifiedInvoice);
        }
        (Some(ORDINARY_NS), "FatturaElettronica") => (),
        _ => return Err(UnsupportedDocument),
    }

    match attributes
        .iter()
        .find(|attribute| {
            attribute.name.namespace.is_none() && attribute.name.local_name == "versione"
        })
        .map(|attribute| attribute.value.as_str())
    {
        Some("FPR12") => Ok(InvoiceFormat::FPR12),
        Some("FPA12") => Ok(InvoiceFormat::FPA12),
        Some(_) => Err(UnsupportedDocument),
        None => Err(InvalidInvoiceStructure),
    }
}

fn check_attributes(attributes: &[OwnedAttribute]) -> Result<(), InvoiceError> {
    let mut names = HashSet::with_capacity(attributes.len());
    for attribute in attributes {
        let name = &attribute.name;
        if !names.insert((name.namespace.as_deref(), name.local_name.as_str())) {
            return Err(InvoiceError::InvalidXml);
        }
    }
    Ok(())
}

fn check_encoding(label: &str, utf16: Option<Encoding>) -> Result<(), InvoiceError> {
    let label = label.to_ascii_lowercase();
    match (label.as_str(), utf16) {
        ("utf-16" | "utf16", Some(_))
        | ("utf-16le", Some(Encoding::Utf16Le))
        | ("utf-16be", Some(Encoding::Utf16Be))
        | ("utf-8" | "utf8" | "iso-8859-1" | "latin1" | "us-ascii" | "ascii", None) => Ok(()),
        _ => Err(InvoiceError::InvalidEncoding),
    }
}

fn parser_error(error: xml::reader::Error) -> InvoiceError {
    match error.kind() {
        ErrorKind::Utf8(_) => InvoiceError::InvalidEncoding,
        ErrorKind::Io(error) if error.kind() == IoErrorKind::InvalidData => {
            InvoiceError::InvalidEncoding
        }
        // xml 1.4 exposes these diagnostics through its public Syntax error.
        ErrorKind::Syntax(message)
            if message.starts_with("Unsupported encoding:")
                || message.starts_with("Declared encoding ") =>
        {
            InvoiceError::InvalidEncoding
        }
        ErrorKind::Syntax(message)
            if message
                == "This document is larger/more complex than allowed by the parser's configuration" =>
        {
            InvoiceError::ResourceLimit
        }
        _ => InvoiceError::InvalidXml,
    }
}

fn party(element: &Element) -> Result<Party, InvoiceError> {
    let name = element
        .required_child("DatiAnagrafici")?
        .required_child("Anagrafica")?;
    Ok(Party {
        organization: name.field("Denominazione"),
        given_name: name.field("Nome"),
        family_name: name.field("Cognome"),
    })
}

fn body(element: &Element) -> Result<InvoiceBody, InvoiceError> {
    let general = element
        .required_child("DatiGenerali")?
        .required_child("DatiGeneraliDocumento")?;
    let goods = element.required_child("DatiBeniServizi")?;
    Ok(InvoiceBody {
        document_type: general.field("TipoDocumento"),
        currency: general.field("Divisa"),
        date: general.field("Data"),
        number: general.field("Numero"),
        total: general.field("ImportoTotaleDocumento"),
        lines: goods
            .children
            .iter()
            .filter(|element| element.name == "DettaglioLinee")
            .map(line)
            .collect(),
    })
}

fn line(element: &Element) -> InvoiceLine {
    InvoiceLine {
        description: element.field("Descrizione"),
        quantity: element.field("Quantita"),
        unit_price: element.field("PrezzoUnitario"),
        vat_rate: element.field("AliquotaIVA"),
        total: element.field("PrezzoTotale"),
    }
}
