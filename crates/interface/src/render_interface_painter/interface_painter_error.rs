#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum InterfacePainterError {
    #[error(
        "the icon atlas is {width}x{height} pixels but holds {byte_count} bytes. Pass width x height x 4 RGBA bytes"
    )]
    IconAtlasSize { width: u32, height: u32, byte_count: usize },
    #[error("the picture is {width}x{height} pixels but holds {byte_count} bytes. Pass width x height x 4 RGBA bytes")]
    PictureSize { width: u32, height: u32, byte_count: usize },
    #[error(
        "the picture is {width}x{height} pixels but this GPU holds at most {largest_side_pixels} pixels a side. Shrink it first"
    )]
    PictureTooLarge { width: u32, height: u32, largest_side_pixels: u32 },
}
