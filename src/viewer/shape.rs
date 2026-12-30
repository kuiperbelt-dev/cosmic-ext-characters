//! How the window is laid out at its width.

/// The sidebar and the detail pane beside the grid, without their spacing.
const SIDEBAR: u32 = 224;
const DETAIL: u32 = 300;
const CELL: u32 = 48;
pub const MAX_COLS: usize = 10;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Sidebar, grid and detail side by side.
    Wide,
    /// The detail is a strip under the grid.
    Medium,
    /// The sidebar is out of the way too, and opens over the grid.
    Narrow,
}

pub fn shape(width: u32) -> Shape {
    match width {
        880.. => Shape::Wide,
        648.. => Shape::Medium,
        _ => Shape::Narrow,
    }
}

/// Cells in a row of the grid. `sidebar`: a window with room for the sidebar beside the grid shows it.
pub fn cols(width: u32, sidebar: bool) -> usize {
    let sp = cosmic::theme::spacing();
    let gap = u32::from(sp.space_xxs);
    // The window's own padding and the grid pane's.
    let padding = 2 * gap + 2 * u32::from(sp.space_xs);
    let shown = if sidebar { SIDEBAR + gap } else { 0 };
    let side = match shape(width) {
        Shape::Wide => shown + DETAIL + gap,
        Shape::Medium => shown,
        Shape::Narrow => 0,
    };
    ((width.saturating_sub(side + padding) / CELL) as usize).clamp(4, MAX_COLS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panes_fold_away_as_the_window_narrows() {
        assert_eq!(shape(880), Shape::Wide);
        assert_eq!(shape(879), Shape::Medium);
        assert_eq!(shape(648), Shape::Medium);
        assert_eq!(shape(647), Shape::Narrow);
    }

    #[test]
    fn the_grid_has_as_many_cells_as_fit() {
        assert_eq!(cols(1080, true), 10);
        // 880 - 232 - 308 - 40 = 300.
        assert_eq!(cols(880, true), 6);
        // Without the sidebar: 880 - 308 - 40 = 532.
        assert_eq!(cols(880, false), 10);
        // 700 - 232 - 40 = 428.
        assert_eq!(cols(700, true), 8);
        // A narrow window has no room taken for the sidebar: 360 - 40 = 320.
        assert_eq!(cols(360, true), 6);
        assert_eq!(cols(100, true), 4);
    }
}
