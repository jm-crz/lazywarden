#[derive(Debug, Clone, PartialEq)]
pub enum LayoutMode {
    Wide,    // ≥80 cols: two-column (folders left, items+detail stacked right)
    Narrow,  // <80 cols: three panes stacked vertically
}

impl LayoutMode {
    pub fn from_width(width: u16) -> Self {
        if width >= 80 { LayoutMode::Wide }
        else { LayoutMode::Narrow }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_at_80_and_above() {
        assert_eq!(LayoutMode::from_width(80), LayoutMode::Wide);
        assert_eq!(LayoutMode::from_width(120), LayoutMode::Wide);
        assert_eq!(LayoutMode::from_width(200), LayoutMode::Wide);
    }

    #[test]
    fn narrow_below_80() {
        assert_eq!(LayoutMode::from_width(79), LayoutMode::Narrow);
        assert_eq!(LayoutMode::from_width(40), LayoutMode::Narrow);
    }
}
