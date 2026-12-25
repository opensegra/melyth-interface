#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ViewportShading {
    Wireframe,
    #[default]
    Solid,
    Material,
    Rendered,
}

impl ViewportShading {
    pub const ALL: [Self; 4] = [Self::Wireframe, Self::Solid, Self::Material, Self::Rendered];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::Wireframe => "WIREFRAME",
            Self::Solid => "SOLID",
            Self::Material => "MATERIAL",
            Self::Rendered => "RENDERED",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Wireframe => "SHADING_WIRE",
            Self::Solid => "SHADING_SOLID",
            Self::Material => "SHADING_TEXTURE",
            Self::Rendered => "SHADING_RENDERED",
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            Self::Wireframe => "Wireframe: display only edges",
            Self::Solid => "Solid: display in solid mode",
            Self::Material => "Material Preview: display in material preview mode",
            Self::Rendered => "Rendered: display render preview",
        }
    }

    pub fn from_identifier(identifier: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|shading| shading.identifier() == identifier)
    }
}
