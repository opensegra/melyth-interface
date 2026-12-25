use crate::popup::menu_list_spec::MenuListSpec;

pub const SCROLL_ARROW_POINTS: f32 = 12.0;
pub const SCROLL_MARGIN_POINTS: f32 = SCROLL_ARROW_POINTS + 2.0;
pub const SCROLL_INTERVAL_SECONDS: f64 = 0.1;
pub const SEPARATOR_HEIGHT_POINTS: f32 = 7.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollEdge {
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowPlace {
    pub column: usize,
    pub top: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuRowPlaces {
    places: Vec<RowPlace>,
    columns: usize,
    first_top_points: f32,
    rows_fit_in_points: f32,
    content_height_points: f32,
    scrolled_points: f32,
}

impl MenuRowPlaces {
    pub fn of_rows(spec: &MenuListSpec, first_top_points: f32, rows_fit_in_points: f32) -> Self {
        let row_height_points = spec.row_height_points();
        let mut places = Vec::with_capacity(spec.rows.len());
        let mut column = 0;
        let mut top = first_top_points;
        let mut content_bottom = first_top_points;

        for (index, row) in spec.rows.iter().enumerate() {
            if spec.column_per_heading && row.heading {
                column += usize::from(index > 0);
                top = first_top_points;
            } else if row.starts_group {
                top += SEPARATOR_HEIGHT_POINTS;
            }

            places.push(RowPlace { column, top });
            top += row_height_points;
            content_bottom = content_bottom.max(top);
        }

        let columns = places.last().map_or(1, |place| place.column + 1);

        Self {
            places,
            columns,
            first_top_points,
            rows_fit_in_points: rows_fit_in_points.max(row_height_points),
            content_height_points: content_bottom - first_top_points,
            scrolled_points: 0.0,
        }
    }

    pub fn place_of(&self, index: usize) -> Option<RowPlace> {
        let place = self.places.get(index)?;

        Some(RowPlace { column: place.column, top: place.top - self.scrolled_points })
    }

    pub fn count(&self) -> usize {
        self.places.len()
    }

    pub fn columns(&self) -> usize {
        self.columns
    }

    pub fn shown_height_points(&self) -> f32 {
        self.content_height_points.min(self.rows_fit_in_points)
    }

    pub fn scrollable_points(&self) -> f32 {
        (self.content_height_points - self.rows_fit_in_points).max(0.0)
    }

    pub fn clips_top(&self) -> bool {
        self.scrolled_points > 0.0
    }

    pub fn clips_bottom(&self) -> bool {
        self.scrolled_points < self.scrollable_points()
    }

    pub fn is_clipped(&self) -> bool {
        self.scrollable_points() > 0.0
    }

    pub fn hides_row(&self, top_points: f32, height_points: f32) -> bool {
        let top = self.first_top_points;
        let bottom = top + self.shown_height_points();

        if top_points + height_points < top || top_points > bottom {
            return true;
        }

        if self.clips_top() && top_points + height_points < top + SCROLL_MARGIN_POINTS {
            return true;
        }

        self.clips_bottom() && top_points > bottom - SCROLL_MARGIN_POINTS
    }

    pub fn scroll_by(&mut self, points: f32) -> bool {
        if !self.is_clipped() {
            return false;
        }

        let wanted = (self.scrolled_points + points).clamp(0.0, self.scrollable_points());
        if wanted == self.scrolled_points {
            return false;
        }

        self.scrolled_points = wanted;

        true
    }

    pub fn scroll_edge_at(&self, y_points: f32) -> Option<ScrollEdge> {
        if !self.is_clipped() {
            return None;
        }

        let top = self.first_top_points;
        let bottom = top + self.shown_height_points();

        if self.clips_top() && y_points < top + SCROLL_MARGIN_POINTS {
            return Some(ScrollEdge::Top);
        }

        if self.clips_bottom() && y_points > bottom - SCROLL_MARGIN_POINTS {
            return Some(ScrollEdge::Bottom);
        }

        None
    }

    pub fn scroll_row_into_view(&mut self, index: usize, row_height_points: f32) -> bool {
        let Some(place) = self.places.get(index).copied() else { return false };
        if !self.is_clipped() {
            return false;
        }

        let top_room = if self.clips_top() { SCROLL_MARGIN_POINTS } else { 0.0 };
        let bottom_room = if self.clips_bottom() { SCROLL_MARGIN_POINTS } else { 0.0 };
        let shown_top = self.first_top_points + self.scrolled_points + top_room;
        let shown_bottom = self.first_top_points + self.scrolled_points + self.shown_height_points() - bottom_room;

        if place.top < shown_top {
            return self.scroll_by(place.top - shown_top);
        }

        if place.top + row_height_points > shown_bottom {
            return self.scroll_by(place.top + row_height_points - shown_bottom);
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};

    use super::*;

    fn clipped_places(rows: usize, fits_in_points: f32) -> MenuRowPlaces {
        let spec = MenuListSpec { rows: (0..rows).map(|_| MenuRow::default()).collect(), ..MenuListSpec::default() };

        MenuRowPlaces::of_rows(&spec, 0.0, fits_in_points)
    }

    #[test]
    fn only_a_row_wholly_under_the_scroll_arrow_is_hidden() {
        let places = clipped_places(20, 100.0);
        let row_height = 20.0;

        assert!(places.clips_bottom());
        assert!(!places.clips_top());
        assert!(!places.hides_row(80.0, row_height));
        assert!(places.hides_row(100.0 - SCROLL_MARGIN_POINTS + 1.0, row_height));
        assert!(!places.hides_row(100.0 - SCROLL_MARGIN_POINTS - 1.0, row_height));
    }

    #[test]
    fn the_scroll_margin_is_the_arrow_plus_two_points() {
        assert_eq!(SCROLL_MARGIN_POINTS, SCROLL_ARROW_POINTS + 2.0);
    }
}
