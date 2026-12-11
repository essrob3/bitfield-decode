# bitfield-decode

Decodes packed integers into named fields. The spec lists fields from the most
significant bit downwards, and each width defaults to one bit.

    cargo run -- 11 --fields a,b,c,d
