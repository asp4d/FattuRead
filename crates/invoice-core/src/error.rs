use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InvoiceError {
    InaccessibleFile,
    InvalidXml,
    InvalidInvoiceStructure,
    UnsupportedDocument,
    UnsupportedSimplifiedInvoice,
    InvalidEncoding,
    DocumentTypeDeclaration,
    ResourceLimit,
    Unavailable,
}
