use bitfield::{decode, format_rows, parse_fields, total_width, DecodeError, Field, SpecError};

fn fields(spec: &str) -> Vec<Field> {
    parse_fields(spec).expect("spec should parse")
}

#[test]
fn single_bit_fields_read_msb_first() {
    let rows = decode(11, &fields("a,b,c,d")).unwrap();
    let values: Vec<u64> = rows.iter().map(|row| row.value).collect();
    assert_eq!(values, vec![1, 0, 1, 1]);
}

#[test]
fn widths_default_to_one_bit() {
    let parsed = fields("qr,opcode:4,rcode:4");
    assert_eq!(parsed[0].width, 1);
    assert_eq!(parsed[1].width, 4);
    assert_eq!(parsed[2].width, 4);
    assert_eq!(total_width(&parsed), 9);
}

#[test]
fn dns_header_fragment_slices() {
    // 0x2180 as 14 bits: 10 0001 1000 0000
    let spec = fields("qr:1,opcode:4,aa:1,tc:1,rd:1,ra:1,z:1,rcode:4");
    let rows = decode(0x2180, &spec).unwrap();
    assert_eq!(rows[0].value, 1);
    assert_eq!(rows[1].value, 0);
    assert_eq!(rows[2].value, 1);
    assert_eq!(rows[3].value, 1);
    assert_eq!(rows[4].value, 0);
    assert_eq!(rows[7].value, 0);
}

#[test]
fn values_wider_than_the_spec_are_rejected() {
    let error = decode(4, &fields("a:2")).unwrap_err();
    assert_eq!(error, DecodeError::OutOfRange { value: 4, width: 2 });
}

#[test]
fn specs_above_64_bits_are_rejected() {
    let names: Vec<String> = (0..65).map(|i| format!("f{i}")).collect();
    let spec = parse_fields(&names.join(",")).unwrap();
    assert_eq!(decode(0, &spec).unwrap_err(), DecodeError::TooWide(65));
}

#[test]
fn duplicate_names_are_rejected() {
    assert_eq!(parse_fields("a,a"), Err(SpecError::DuplicateName("a".to_string())));
}

#[test]
fn zero_width_is_rejected() {
    assert!(parse_fields("a:0").is_err());
}

#[test]
fn rows_render_with_a_header() {
    let rows = decode(11, &fields("a,b,c,d")).unwrap();
    let text = format_rows(&rows);
    assert!(text.starts_with("field"));
    assert_eq!(text.lines().count(), 5);
}
