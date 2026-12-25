use melyth_foundation::names::name_words::words_after;

pub const CACHE_FAMILY: &str = "physics_cache";

pub const CACHE_SITE_PREFIX: &str = "physics_cache.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheOperatorSite {
    pub card: usize,
    pub operator: String,
}

impl CacheOperatorSite {
    pub fn id(&self) -> String {
        format!("{CACHE_SITE_PREFIX}{}.{}", self.card, self.operator)
    }

    pub fn parse(id: &str) -> Option<CacheOperatorSite> {
        Self::of_rest(words_after(id, &[CACHE_FAMILY], '.')?)
    }

    pub fn of_rest(rest: &str) -> Option<CacheOperatorSite> {
        let (card, operator) = rest.split_once('.')?;

        Some(CacheOperatorSite { card: card.parse().ok()?, operator: operator.to_owned() })
    }
}
