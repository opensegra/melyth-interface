use crate::operations::shelf_pick::ShelfPick;

pub const CATALOGS_CONTROL: &str = "catalogs";
pub const DISPLAY_CONTROL: &str = "display";
pub const TAB_CONTROL: &str = "tab";

#[derive(Clone, Debug, PartialEq)]
pub struct ShelfView {
    pub library: String,
    pub tab: String,
    pub hidden_catalogs: Vec<String>,
    pub preview_points: f32,
    pub shows_names: bool,
}

impl ShelfView {
    pub fn starting(preview_points: f32, shows_names: bool) -> Self {
        Self { library: "all".to_owned(), tab: String::new(), hidden_catalogs: Vec::new(), preview_points, shows_names }
    }

    pub fn adopt(&mut self, pick: &ShelfPick) -> bool {
        match pick {
            ShelfPick::Brush(_) | ShelfPick::BrushAsset(_) => false,
            ShelfPick::Tab(catalog) => self.show_tab(catalog),
            ShelfPick::Library(library) => {
                self.library = library.clone();

                true
            }
            ShelfPick::Catalog(catalog) => {
                self.toggle_catalog(catalog);

                true
            }
            ShelfPick::Names => {
                self.shows_names = !self.shows_names;

                true
            }
            ShelfPick::PreviewSize { points } => {
                self.preview_points = *points;

                true
            }
        }
    }

    fn show_tab(&mut self, chosen: &str) -> bool {
        if self.tab == chosen {
            return false;
        }

        self.tab = chosen.to_owned();

        true
    }

    fn toggle_catalog(&mut self, catalog: &str) {
        match self.hidden_catalogs.iter().position(|shown| shown == catalog) {
            Some(position) => {
                self.hidden_catalogs.remove(position);
            }
            None => {
                self.hidden_catalogs.push(catalog.to_owned());
                if self.tab == catalog {
                    self.tab.clear();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hiding_the_shown_catalog_clears_the_tab_and_showing_it_again_does_not() {
        let mut view = ShelfView::starting(48.0, true);
        let paint = ShelfPick::Catalog("Paint".to_owned());

        assert!(view.adopt(&ShelfPick::Tab("Paint".to_owned())));
        assert!(view.adopt(&paint));
        assert_eq!(view.tab, "");
        assert_eq!(view.hidden_catalogs, vec!["Paint".to_owned()]);

        assert!(view.adopt(&paint));
        assert!(view.hidden_catalogs.is_empty());
    }

    #[test]
    fn the_display_menu_toggles_names_and_takes_a_preview_size() {
        let mut view = ShelfView::starting(48.0, false);

        assert!(view.adopt(&ShelfPick::Names));
        assert!(view.shows_names);
        assert!(view.adopt(&ShelfPick::PreviewSize { points: 96.0 }));
        assert_eq!(view.preview_points, 96.0);
        assert!(!view.adopt(&ShelfPick::Brush("Draw".to_owned())));
    }
}
