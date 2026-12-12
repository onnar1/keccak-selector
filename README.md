# keccak-selector

keccak-selector computes Ethereum function selectors from readable Solidity signatures. The Keccak-256 permutation is implemented locally with Rust's standard library; no external crates or network access are involved.

## Quick start

cargo run --quiet -- "transfer(address,uint256)"

Output:

0xa9059cbb

Several signatures can be resolved in one invocation. CSV mode writes a header and quotes the signature field:

cargo run --quiet -- --csv "transfer(address,uint256)" "balanceOf(address)"

signature,selector
"transfer(address,uint256)",0xa9059cbb
"balanceOf(address)",0x70a08231

## Flags

| Flag | Argument | Effect |
| --- | --- | --- |
| `--csv` | none | Emit CSV with a header row. |
| `--help` | none | Print usage and exit 0. |
| `--version` | none | Print package version and exit 0. |

Signatures may also be read from stdin, one per line. Blank lines are ignored. If both argv and stdin are empty, the command exits 2.

## Output

Default output prints one selector per line:

0xa9059cbb

CSV mode always writes `signature,selector` first. The signature is quoted so commas inside parameter lists do not split fields.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Every signature resolved. |
| 1 | A signature was invalid or stdin could not be read. |
| 2 | Command-line usage was invalid. |

## Tests

cargo test

The suite checks the Keccak-256 empty-string vector and well-known ERC-20 selectors.

## Limitations

The parser accepts flat Solidity-style parameter lists. Tuple types and nested structures are rejected instead of normalized. Whitespace around commas is trimmed; internal spaces are not allowed in type names.
