use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub enum CategoryTimeRange {
    All,
    Today,
    Week,
    Month,
}

impl CategoryTimeRange {
    pub fn suffix(&self) -> &'static str {
        match self {
            CategoryTimeRange::All => "",
            CategoryTimeRange::Today => "_t",
            CategoryTimeRange::Week => "_w",
            CategoryTimeRange::Month => "_m",
        }
    }

    pub fn search_param(&self) -> &'static str {
        match self {
            CategoryTimeRange::All => "a",
            CategoryTimeRange::Today => "t",
            CategoryTimeRange::Week => "w",
            CategoryTimeRange::Month => "m",
        }
    }
}
