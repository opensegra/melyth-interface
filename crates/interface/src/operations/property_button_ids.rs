use crate::panels::properties_content::StackKind;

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

pub fn file_open_id(kind: &str, stack: StackKind, index: usize) -> String {
    format!("{FILE_OPEN_PREFIX}{kind}.{}.{index}", stack.id())
}

pub fn file_open_of_rest(rest: &str) -> Option<(&str, StackKind, usize)> {
    let (kind, place) = rest.split_once('.')?;
    let (stack, index) = place.split_once('.')?;

    Some((kind, StackKind::of_id(stack)?, index.parse().ok()?))
}
