use serde::Serialize;

use crate::ffi_view::view::view_core::View;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, melyth_field_reflect_derive::FieldReflect)]
pub struct CapturedSamples {
    pub taken: u32,
    pub total: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, melyth_field_reflect_derive::FieldReflect)]
pub struct CapturedViewState {
    pub shading: &'static str,
    pub samples: Option<CapturedSamples>,
    pub converged: bool,
    pub compiling_materials: bool,
    pub refused_shader: Option<String>,
    pub covered: bool,
    pub size: [u32; 2],
    pub camera: Option<String>,
}

impl View {}
