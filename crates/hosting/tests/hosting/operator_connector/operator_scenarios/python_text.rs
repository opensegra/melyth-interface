use melyth_action_values::io::export::property::PropertyValue;

pub fn python_text_of(reading: &PropertyValue) -> String {
    match reading {
        PropertyValue::Boolean(switch) => python_bool(*switch).to_owned(),
        PropertyValue::Booleans(switches) => {
            python_tuple(switches.iter().map(|switch| python_bool(*switch).to_owned()))
        }
        PropertyValue::Int(whole) => whole.to_string(),
        PropertyValue::Ints(wholes) => python_tuple(wholes.iter().map(i64::to_string)),
        PropertyValue::Float(number) => python_float(*number),
        PropertyValue::Floats(numbers) => python_tuple(numbers.iter().map(|number| python_float(*number))),
        PropertyValue::Text(text) | PropertyValue::Choice(text) => python_string(text),
        PropertyValue::Flags(names) => {
            format!("[{}]", names.iter().map(|name| python_string(name)).collect::<Vec<_>>().join(", "))
        }
    }
}

const fn python_bool(switch: bool) -> &'static str {
    if switch { "True" } else { "False" }
}

fn python_tuple(parts: impl Iterator<Item = String>) -> String {
    let parts: Vec<String> = parts.collect();

    match parts.len() {
        1 => format!("({},)", parts[0]),
        _ => format!("({})", parts.join(", ")),
    }
}

pub fn python_float(number: f64) -> String {
    if number.is_nan() {
        return "nan".to_owned();
    }
    if number.is_infinite() {
        return if number > 0.0 { "inf".to_owned() } else { "-inf".to_owned() };
    }
    if number == 0.0 {
        return if number.is_sign_negative() { "-0.0".to_owned() } else { "0.0".to_owned() };
    }

    let scientific = format!("{:e}", number.abs());
    let (mantissa, exponent_text) = scientific.split_once('e').unwrap_or((scientific.as_str(), "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: i64 = exponent_text.parse().unwrap_or(0);
    let sign = if number < 0.0 { "-" } else { "" };

    let body = if (-4..16).contains(&exponent) {
        fixed_notation(&digits, exponent + 1)
    } else {
        exponent_notation(&digits, exponent)
    };

    format!("{sign}{body}")
}

fn fixed_notation(digits: &str, point: i64) -> String {
    let length = digits.len() as i64;

    if point <= 0 {
        format!("0.{}{digits}", "0".repeat((-point) as usize))
    } else if point >= length {
        format!("{digits}{}.0", "0".repeat((point - length) as usize))
    } else {
        format!("{}.{}", &digits[..point as usize], &digits[point as usize..])
    }
}

fn exponent_notation(digits: &str, exponent: i64) -> String {
    let (first, rest) = digits.split_at(1);
    let fraction = if rest.is_empty() { String::new() } else { format!(".{rest}") };
    let exponent_sign = if exponent < 0 { '-' } else { '+' };

    format!("{first}{fraction}e{exponent_sign}{:02}", exponent.abs())
}

pub fn python_string(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') { '"' } else { '\'' };
    let mut quoted = String::with_capacity(text.len() + 2);

    quoted.push(quote);
    for character in text.chars() {
        match character {
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            _ if character == quote => {
                quoted.push('\\');
                quoted.push(character);
            }
            _ if is_python_unprintable(character) => quoted.push_str(&python_escape(character)),
            _ => quoted.push(character),
        }
    }

    quoted.push(quote);

    quoted
}

fn is_python_unprintable(character: char) -> bool {
    let code = character as u32;

    code < 0x20 || (0x7f..=0xa0).contains(&code) || code == 0xad || matches!(code, 0x2028 | 0x2029)
}

fn python_escape(character: char) -> String {
    let code = character as u32;

    match code {
        0..=0xff => format!("\\x{code:02x}"),
        0x100..=0xffff => format!("\\u{code:04x}"),
        _ => format!("\\U{code:08x}"),
    }
}

#[test]
fn floats_read_as_python_writes_them() {
    let cases = [
        (0.6666666269302368, "0.6666666269302368"),
        (2.0, "2.0"),
        (1e-5, "1e-05"),
        (0.0001, "0.0001"),
        (1e16, "1e+16"),
        (123456789012345.0, "123456789012345.0"),
        (-1.5e-7, "-1.5e-07"),
        (0.1, "0.1"),
    ];

    for (number, written) in cases {
        assert_eq!(python_float(number), written, "{number}");
    }
}

#[test]
fn tuples_strings_and_switches_read_as_python_writes_them() {
    assert_eq!(python_text_of(&PropertyValue::Floats(vec![2.0, 0.0])), "(2.0, 0.0)");
    assert_eq!(python_text_of(&PropertyValue::Ints(vec![3])), "(3,)");
    assert_eq!(python_text_of(&PropertyValue::Choice("BREAKDOWN".to_owned())), "'BREAKDOWN'");
    assert_eq!(python_text_of(&PropertyValue::Text("it's".to_owned())), "\"it's\"");
    assert_eq!(python_text_of(&PropertyValue::Boolean(true)), "True");
}
