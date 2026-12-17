//! The pictures of the image lines: what the line of each URL shows, and the size of a picture in
//! cells.

use std::collections::HashMap;

use ratatui::layout::Size;

use crate::pane::Image;

/// The most columns of a picture.
const COLUMNS_MAX: u16 = 40;

/// The most rows of a picture.
const ROWS_MAX: u16 = 20;

/// The size of a cell in pixels, for a terminal that does not give one.
pub const CELL: Size = Size::new(10, 20);

/// The size in cells of a picture of `width` by `height` pixels, for a cell of `cell` pixels. Each
/// side rounds up and is at least 1. A larger picture gets smaller with its proportions, to at
/// most 40 columns and 20 rows.
#[must_use]
pub fn size_in_cells(width: u32, height: u32, cell: Size) -> Size {
    let (width, height) = (u64::from(width.max(1)), u64::from(height.max(1)));
    let cell_width = u64::from(cell.width.max(1));
    let cell_height = u64::from(cell.height.max(1));
    let (columns_max, rows_max) = (u64::from(COLUMNS_MAX), u64::from(ROWS_MAX));
    let (box_width, box_height) = (columns_max * cell_width, rows_max * cell_height);
    let (columns, rows) = if width <= box_width && height <= box_height {
        (width.div_ceil(cell_width), height.div_ceil(cell_height))
    } else if width * box_height >= height * box_width {
        let rows = (height * box_width).div_ceil(width * cell_height);
        (columns_max, rows)
    } else {
        let columns = (width * box_height).div_ceil(height * cell_width);
        (columns, rows_max)
    };
    let side = |cells: u64, most: u16| u16::try_from(cells).unwrap_or(most).min(most);
    Size::new(side(columns, COLUMNS_MAX), side(rows, ROWS_MAX))
}

/// What the line of a URL shows.
#[derive(Clone, Debug, PartialEq, Eq)]
enum State {
    /// The picture, which the terminal holds.
    Shown(Image),
    /// The URL after the reason why no picture came.
    Failed(String),
}

/// What the image line of each URL shows. A line whose URL is not here shows its URL. Every pane
/// shares one value.
#[derive(Clone, Debug, Default)]
pub struct Pictures {
    states: HashMap<String, State>,
}

impl Pictures {
    /// Shows `image`, which the terminal holds, in each line of `url`.
    pub fn show(&mut self, url: &str, image: Image) {
        self.states.insert(url.to_owned(), State::Shown(image));
    }

    /// Shows `reason` and the URL in each line of `url`.
    pub fn fail(&mut self, url: &str, reason: &str) {
        self.states
            .insert(url.to_owned(), State::Failed(reason.to_owned()));
    }

    /// The image that the lines of `url` show.
    pub(crate) fn image(&self, url: &str) -> Option<Image> {
        match self.states.get(url)? {
            State::Shown(image) => Some(*image),
            State::Failed(_) => None,
        }
    }

    /// The reason that the lines of `url` show.
    pub(crate) fn reason(&self, url: &str) -> Option<&str> {
        match self.states.get(url)? {
            State::Failed(reason) => Some(reason),
            State::Shown(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn the_size_in_cells() {
        let sizes = [(95, 41), (960, 480), (400, 800), (960, 1), (100, 100)]
            .map(|(width, height)| size_in_cells(width, height, CELL));
        assert_eq!(
            sizes.map(|size| (size.width, size.height)),
            [(10, 3), (40, 10), (20, 20), (40, 1), (10, 5)]
        );
    }

    proptest! {
        /// The box is never too large, and the picture fits it in at least one side.
        #[test]
        fn each_size_fits(
            width in 0_u32..=5000,
            height in 0_u32..=5000,
            cell_width in 0_u16..=60,
            cell_height in 0_u16..=120,
        ) {
            let size = size_in_cells(width, height, Size::new(cell_width, cell_height));
            prop_assert!((1..=COLUMNS_MAX).contains(&size.width), "{size}");
            prop_assert!((1..=ROWS_MAX).contains(&size.height), "{size}");
            let whole = |pixels: u32, cell: u16| pixels.max(1).div_ceil(u32::from(cell.max(1)));
            let (columns, rows) = (whole(width, cell_width), whole(height, cell_height));
            let fits = columns <= u32::from(COLUMNS_MAX) && rows <= u32::from(ROWS_MAX);
            prop_assert_eq!(
                fits,
                (u32::from(size.width), u32::from(size.height)) == (columns, rows)
            );
            prop_assert!(fits || size.width == COLUMNS_MAX || size.height == ROWS_MAX, "{size}");
        }
    }
}
