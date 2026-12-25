const BINARY_UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
const BINARY_BASE: f64 = 1024.0;

pub fn format_byte_unit(bytes: u64) -> String {
    let mut scaled = bytes as f64;
    let mut order = 0usize;

    while scaled >= BINARY_BASE && order + 1 < BINARY_UNITS.len() {
        scaled /= BINARY_BASE;
        order += 1;
    }

    let decimals = order.saturating_sub(1);
    let figure = strip_trailing_zeros(&format!("{scaled:.decimals$}"));

    format!("{figure} {}", BINARY_UNITS[order])
}

fn strip_trailing_zeros(figure: &str) -> String {
    let Some(point) = figure.find('.') else {
        return figure.to_owned();
    };

    let first_decimal = point + 1;
    let mut last = figure.len();

    while last > first_decimal + 1 && figure.as_bytes()[last - 1] == b'0' {
        last -= 1;
    }

    figure[..last].to_owned()
}
