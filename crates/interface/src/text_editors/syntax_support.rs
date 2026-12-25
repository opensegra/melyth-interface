const HIGHLIGHTED_EXTENSIONS: [&str; 8] = ["py", "osl", "glsl", "ini", "pov", "inc", "mcr", "mac"];

fn extension_of(name: &str) -> Option<&str> {
    let (_, extension) = name.rsplit_once('.')?;

    (!extension.is_empty()).then_some(extension)
}

pub fn supports_syntax_highlight(name: &str) -> bool {
    let Some(extension) = extension_of(name) else { return true };

    if extension.chars().all(|character| character.is_ascii_digit()) {
        return true;
    }

    HIGHLIGHTED_EXTENSIONS.iter().any(|known| known.eq_ignore_ascii_case(extension))
}
