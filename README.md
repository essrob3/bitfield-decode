# bitfield-decode

Decodes packed integers into named fields. The spec lists fields from the most
significant bit downwards; a width may be attached with `:` and defaults to one
bit. Values accept decimal, `0b` and `0x` prefixes. A spec wider than 64 bits,
or a value that does not fit the declared widths, is reported as an error with
exit code 2 rather than truncated.

    cargo run -- 0x2180 --fields qr:1,opcode:4,aa:1,tc:1,rd:1,ra:1,z:1,rcode:4

Each row prints the field name, its width in bits, the decimal value and the hex
form. Run the unit tests with `cargo test`.
