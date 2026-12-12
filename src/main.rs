use std::process::ExitCode;

use bitfield::{decode, format_rows, parse_fields};

const USAGE: &str = "\
usage: bitfield <value> --fields <spec>

  <value>   integer, accepts 11, 0b1011 or 0x0b
  --fields  comma separated names with optional widths: qr:1,opcode:4,rcode:4
  --help    print this message
";

struct Options {
    value: u64,
    fields: String,
}

fn parse_value(raw: &str) -> Result<u64, String> {
    let text = raw.trim().replace('_', "");
    let parsed = if let Some(rest) = text.strip_prefix("0b") {
        u64::from_str_radix(rest, 2)
    } else if let Some(rest) = text.strip_prefix("0x") {
        u64::from_str_radix(rest, 16)
    } else {
        text.parse::<u64>()
    };
    parsed.map_err(|_| format!("not an integer: {raw}"))
}

fn parse_args(args: &[String]) -> Result<Option<Options>, String> {
    let mut value: Option<u64> = None;
    let mut fields: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--help" || arg == "-h" {
            return Ok(None);
        } else if let Some(spec) = arg.strip_prefix("--fields=") {
            fields = Some(spec.to_string());
        } else if arg == "--fields" {
            index += 1;
            let spec = args.get(index).ok_or("--fields needs a value")?;
            fields = Some(spec.clone());
        } else if arg.starts_with('-') && arg.len() > 1 {
            return Err(format!("unknown option: {arg}"));
        } else if value.is_some() {
            return Err(format!("unexpected argument: {arg}"));
        } else {
            value = Some(parse_value(arg)?);
        }
        index += 1;
    }
    let value = value.ok_or("missing <value>")?;
    let fields = fields.ok_or("missing --fields")?;
    Ok(Some(Options { value, fields }))
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let Some(options) = parse_args(args)? else {
        print!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    };
    let fields = parse_fields(&options.fields).map_err(|error| error.to_string())?;
    let rows = decode(options.value, &fields).map_err(|error| error.to_string())?;
    print!("{}", format_rows(&rows));
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
