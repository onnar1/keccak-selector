#[path = "../src/lib.rs"]
mod tool;

use tool::{keccak::keccak256, normalize_signature, selector_bytes, selector_hex};

#[test]
fn empty_string_keccak_vector() {
    assert_eq!(
        hex(&keccak256(b"")),
        "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
    );
}

#[test]
fn transfer_selector_is_known_value() {
    assert_eq!(selector_hex("transfer(address,uint256)").unwrap(), "0xa9059cbb");
}

#[test]
fn balance_of_selector_bytes() {
    assert_eq!(selector_bytes("balanceOf(address)").unwrap(), [0x70, 0xa0, 0x82, 0x31]);
}

#[test]
fn whitespace_is_trimmed() {
    assert_eq!(
        normalize_signature(" transfer( address, uint256 ) ").unwrap(),
        "transfer(address,uint256)"
    );
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{:02x}", byte));
    }
    out
}
