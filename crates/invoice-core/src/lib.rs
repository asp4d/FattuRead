#![forbid(unsafe_code)]

mod error;
mod limits;
mod model;
mod parser;

pub use error::InvoiceError;
pub use limits::ParseLimits;
pub use model::{InvoiceBody, InvoiceDocument, InvoiceFormat, InvoiceLine, Party};
pub use parser::parse_invoice;
