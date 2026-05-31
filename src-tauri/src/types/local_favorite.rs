use std::{collections::HashMap, path::PathBuf};

use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LocalFavoriteComic {
    pub id: i64,
    pub name: String,
    pub author: String,
    pub category_title: String,
    pub category_sub_title: String,
    pub description: Option<String>,
    pub image: String,
    pub is_downloaded: bool,
    pub comic_download_dir: Option<PathBuf>,
    pub added_at: i64,
}

impl LocalFavoriteComic {
    pub fn update_fields(&mut self, id_to_dir_map: &HashMap<i64, PathBuf>) {
        if let Some(comic_download_dir) = id_to_dir_map.get(&self.id) {
            self.comic_download_dir = Some(comic_download_dir.clone());
            self.is_downloaded = true;
        } else {
            self.comic_download_dir = None;
            self.is_downloaded = false;
        }
    }
}
