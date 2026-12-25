#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderLook {
    Plain,
    Expanded,
    Pressure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeaderSetting {
    pub identifier: &'static str,
    pub label: &'static str,
    pub look: HeaderLook,
}

pub const fn plain(identifier: &'static str, label: &'static str) -> HeaderSetting {
    HeaderSetting { identifier, label, look: HeaderLook::Plain }
}

pub const fn expanded(identifier: &'static str) -> HeaderSetting {
    HeaderSetting { identifier, label: "", look: HeaderLook::Expanded }
}

pub const fn pressure(identifier: &'static str) -> HeaderSetting {
    HeaderSetting { identifier, label: "", look: HeaderLook::Pressure }
}
