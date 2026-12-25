macro_rules! shown_choice {
    ($name:ident default $default:ident { $($variant:ident => $identifier:literal, $title:literal;)+ }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name {
            $($variant,)+
        }

        impl Default for $name {
            fn default() -> Self {
                Self::$default
            }
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            pub fn identifier(self) -> &'static str {
                match self {
                    $(Self::$variant => $identifier,)+
                }
            }

            pub fn title(self) -> &'static str {
                match self {
                    $(Self::$variant => $title,)+
                }
            }

            pub fn from_identifier(identifier: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|choice| choice.identifier() == identifier)
            }
        }
    };
}
