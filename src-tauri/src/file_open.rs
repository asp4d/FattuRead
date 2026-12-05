use std::{
    fs::{self, OpenOptions},
    io::Read,
    path::Path,
};

use invoice_core::{InvoiceDocument, InvoiceError, ParseLimits, parse_invoice};
use serde::Serialize;

#[derive(Serialize)]
pub struct OpenedInvoice {
    filename: Option<String>,
    document: InvoiceDocument,
}

pub fn read_sample() -> Result<OpenedInvoice, InvoiceError> {
    let bytes = include_bytes!("../../fixtures/sample-invoice.xml");
    let document = parse_invoice(bytes, &ParseLimits::default())?;
    Ok(OpenedInvoice {
        filename: None,
        document,
    })
}

pub fn read_invoice(path: &Path) -> Result<OpenedInvoice, InvoiceError> {
    use InvoiceError::{InaccessibleFile, ResourceLimit};

    if path.file_name().is_none() || !fs::metadata(path).is_ok_and(|entry| entry.is_file()) {
        return Err(InaccessibleFile);
    }

    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // A selected regular file can be replaced by a FIFO before open().
        options.custom_flags(libc::O_NONBLOCK);
    }

    let file = options.open(path).map_err(|_| InaccessibleFile)?;
    let metadata = file.metadata().map_err(|_| InaccessibleFile)?;
    if !metadata.is_file() {
        return Err(InaccessibleFile);
    }

    let limits = ParseLimits::default();
    if metadata.len() > limits.input_bytes as u64 {
        return Err(ResourceLimit);
    }

    let mut bytes = Vec::new();
    file.take(limits.input_bytes as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| InaccessibleFile)?;

    let document = parse_invoice(&bytes, &limits)?;
    Ok(OpenedInvoice {
        filename: path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned()),
        document,
    })
}
