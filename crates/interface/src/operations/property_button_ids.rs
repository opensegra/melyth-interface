pub const FILE_OPEN_FAMILY: &str = "properties_file_open";

pub const KEYFRAME_DECORATOR_PREFIX: &str = "decorator.keyframe:";
pub const UNKEY_DECORATOR_PREFIX: &str = "decorator.unkey:";
pub const FILE_OPEN_PREFIX: &str = "properties_file_open.";

pub fn keyframe_decorator_id(path: &str) -> String {
    format!("{KEYFRAME_DECORATOR_PREFIX}{path}")
}

pub fn unkey_decorator_id(path: &str) -> String {
    format!("{UNKEY_DECORATOR_PREFIX}{path}")
}

pub const DECORATOR_FAMILY: &str = "decorator";
const KEYFRAME_DECORATOR: &str = "keyframe";
const UNKEY_DECORATOR: &str = "unkey";

pub fn decorated_path_of<'id>(rest: &'id str, verb: &str) -> Option<&'id str> {
    rest.split_once(':').filter(|(named, path)| *named == verb && !path.is_empty()).map(|(_, path)| path)
}

pub fn keyframed_path_of(operator: &str) -> Option<&str> {
    let (family, rest) = operator.split_once('.')?;

    (family == DECORATOR_FAMILY).then(|| decorated_path_of(rest, KEYFRAME_DECORATOR)).flatten()
}

pub fn unkeyed_path_of(operator: &str) -> Option<&str> {
    let (family, rest) = operator.split_once('.')?;

    (family == DECORATOR_FAMILY).then(|| decorated_path_of(rest, UNKEY_DECORATOR)).flatten()
}

pub fn keyframe_verb() -> &'static str {
    KEYFRAME_DECORATOR
}

pub fn unkey_verb() -> &'static str {
    UNKEY_DECORATOR
}

pub fn file_open_id(kind: &str, index: usize) -> String {
    format!("{FILE_OPEN_PREFIX}{kind}.{index}")
}

pub fn file_open_of_rest(rest: &str) -> Option<(&str, usize)> {
    let (kind, index) = rest.split_once('.')?;

    Some((kind, index.parse().ok()?))
}
