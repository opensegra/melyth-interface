use thiserror::Error;

#[derive(Debug, Error)]
pub enum RecordError {
    #[error(
        "the interface record at {path} could not be read ({cause}). It is the reference's recorded interface, kept in apps/melyth/reference/record"
    )]
    Unreadable { path: String, cause: String },
    #[error("line {line} of the interface record {path} is not a recorded region ({cause})")]
    Malformed { path: String, line: usize, cause: String },
    #[error("the recorded image {path} is not a PNG this reader decodes ({cause})")]
    Picture { path: String, cause: String },
    #[error("the reference's button header {path} names no button types. Check the path to UI_interface_c.hh")]
    NoButtonTypes { path: String },
}
