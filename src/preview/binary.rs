pub struct BinaryPreview;

impl BinaryPreview {
    pub fn format_hex_dump(bytes: &[u8], max_bytes: usize) -> String {
        let bytes_to_show = bytes.len().min(max_bytes);
        let mut result = String::new();

        for (i, chunk) in bytes[..bytes_to_show].chunks(16).enumerate() {
            // Offset
            result.push_str(&format!("{:08x}  ", i * 16));

            // Hex bytes
            for (j, byte) in chunk.iter().enumerate() {
                if j == 8 {
                    result.push(' ');
                }
                result.push_str(&format!("{:02x} ", byte));
            }

            // Padding for incomplete rows
            for _ in chunk.len()..16 {
                result.push_str("   ");
            }
            if chunk.len() <= 8 {
                result.push(' ');
            }

            // ASCII representation
            result.push_str(" |");
            for byte in chunk {
                let c = if byte.is_ascii_graphic() || *byte == b' ' {
                    *byte as char
                } else {
                    '.'
                };
                result.push(c);
            }
            result.push('|');
            result.push('\n');
        }

        if bytes.len() > max_bytes {
            result.push_str(&format!("\n... {} more bytes", bytes.len() - max_bytes));
        }

        result
    }

    pub fn detect_file_type(bytes: &[u8]) -> &'static str {
        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            "PNG image"
        } else if bytes.starts_with(b"\xff\xd8\xff") {
            "JPEG image"
        } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
            "GIF image"
        } else if bytes.starts_with(b"\x1f\x8b") {
            "GZIP compressed"
        } else if bytes.starts_with(b"PK\x03\x04") {
            "ZIP archive"
        } else if bytes.starts_with(b"\x7fELF") {
            "ELF binary"
        } else if bytes.starts_with(b"MZ") {
            "Windows executable"
        } else {
            "Unknown binary format"
        }
    }
}
