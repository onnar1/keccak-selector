#[path = "error.rs"]
pub mod error;
#[path = "keccak.rs"]
pub mod keccak;

pub use self::error::SelectorError;

pub fn selector_hex(signature: &str) -> Result<String, SelectorError> {
    let bytes = selector_bytes(signature)?;
    Ok(format!(
        "0x{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3]
    ))
}

pub fn selector_bytes(signature: &str) -> Result<[u8; 4], SelectorError> {
    let normalized = normalize_signature(signature)?;
    let digest = keccak::keccak256(normalized.as_bytes());
    Ok([digest[0], digest[1], digest[2], digest[3]])
}

pub fn normalize_signature(signature: &str) -> Result<String, SelectorError> {
    let trimmed = signature.trim();
    if trimmed.is_empty() {
        return Err(SelectorError::EmptySignature);
    }
    let open = trimmed.find('(').ok_or(SelectorError::MissingParenthesis)?;
    if !trimmed.ends_with(')') {
        return Err(SelectorError::MissingParenthesis);
    }
    let name = trimmed[..open].trim();
    if name.is_empty() {
        return Err(SelectorError::EmptyName);
    }
    if !is_identifier(name) {
        return Err(SelectorError::InvalidName);
    }
    let params = &trimmed[open + 1..trimmed.len() - 1];
    if params.contains('(') || params.contains(')') {
        return Err(SelectorError::TupleParameter);
    }
    let mut normalized_params = Vec::new();
    if !params.trim().is_empty() {
        for raw in params.split(',') {
            let part = raw.trim();
            if part.is_empty() {
                return Err(SelectorError::EmptyParameter);
            }
            if !is_type(part) {
                return Err(SelectorError::InvalidParameter);
            }
            normalized_params.push(part);
        }
    }
    Ok(format!("{}({})", name, normalized_params.join(",")))
}

fn is_identifier(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' || c == '$' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn is_type(value: &str) -> bool {
    value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '[' | ']' | '_' | '$'))
}
