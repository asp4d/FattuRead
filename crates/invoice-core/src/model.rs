use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum InvoiceFormat {
    FPR12,
    FPA12,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct InvoiceDocument {
    pub format: InvoiceFormat,
    pub supplier: Party,
    pub customer: Party,
    pub bodies: Vec<InvoiceBody>,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Party {
    pub organization: Option<String>,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct InvoiceBody {
    pub document_type: Option<String>,
    pub currency: Option<String>,
    pub date: Option<String>,
    pub number: Option<String>,
    pub total: Option<String>,
    pub lines: Vec<InvoiceLine>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct InvoiceLine {
    pub description: Option<String>,
    pub quantity: Option<String>,
    pub unit_price: Option<String>,
    pub vat_rate: Option<String>,
    pub total: Option<String>,
}
