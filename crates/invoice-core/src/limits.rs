/// Bounds for a single parse. Text limits count decoded UTF-8 bytes.
#[derive(Debug, Clone, Copy)]
pub struct ParseLimits {
    pub input_bytes: usize,
    pub depth: usize,
    pub events: usize,
    pub text_bytes: usize,
    pub attachment_bytes: usize,
    pub bodies: usize,
    pub lines: usize,
}

impl Default for ParseLimits {
    fn default() -> Self {
        Self {
            input_bytes: 32 * 1024 * 1024,
            depth: 128,
            events: 200_000,
            text_bytes: 1024 * 1024,
            attachment_bytes: 24 * 1024 * 1024,
            bodies: 100,
            lines: 20_000,
        }
    }
}
