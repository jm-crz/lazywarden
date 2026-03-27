#[derive(Debug, Clone, PartialEq)]
pub enum LayoutMode {
    Wide,
    Medium,
    Narrow,
}

impl LayoutMode {
    pub fn from_width(width: u16) -> Self {
        if width >= 160 { LayoutMode::Wide }
        else if width >= 80 { LayoutMode::Medium }
        else { LayoutMode::Narrow }
    }
}
