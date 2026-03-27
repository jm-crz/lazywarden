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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_at_160() {
        assert_eq!(LayoutMode::from_width(160), LayoutMode::Wide);
        assert_eq!(LayoutMode::from_width(200), LayoutMode::Wide);
    }

    #[test]
    fn medium_between_80_and_159() {
        assert_eq!(LayoutMode::from_width(80), LayoutMode::Medium);
        assert_eq!(LayoutMode::from_width(120), LayoutMode::Medium);
        assert_eq!(LayoutMode::from_width(159), LayoutMode::Medium);
    }

    #[test]
    fn narrow_below_80() {
        assert_eq!(LayoutMode::from_width(79), LayoutMode::Narrow);
        assert_eq!(LayoutMode::from_width(40), LayoutMode::Narrow);
    }
}
