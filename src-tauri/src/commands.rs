use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// TODO: 用`#![allow(clippy::used_underscore_binding)]`来消除警告
use anyhow::{anyhow, Context};
use base64::engine::general_purpose;
use base64::Engine;
use image::ImageFormat;
use indexmap::IndexMap;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;
use tauri_specta::Event;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::sleep;
use walkdir::WalkDir;

use crate::config::Config;
use crate::download_manager::{calculate_block_num, process_img_data, IMAGE_DOMAIN};
use crate::errors::{CommandError, CommandResult};
use crate::events::{DownloadAllFavoritesEvent, UpdateDownloadedComicsEvent};
use crate::extensions::{AnyhowErrorToStringChain, AppHandleExt, WalkDirEntryExt};
use crate::jm_client::JmClient;
use crate::responses::{
    ComicInSearchRespData, GetUserProfileRespData, GetWeeklyInfoRespData, SearchRespData,
};
use crate::types::{
    CategoryTimeRange, ChapterInfo, ChapterPreviewImageRef, ChapterPreviewManifest, Comic,
    ComicInFavorite, ComicInSearch, ComicInWeekly, FavoriteSort, GetFavoriteResult,
    GetWeeklyResult, LocalFavoriteComic, PreviewImageData, SearchResult, SearchResultVariant,
    SearchSort,
};
use crate::{export, logger, utils};

const DEFAULT_SEARCH_PAGE_SIZE: usize = 80;
const TAG_SEARCH_PAGE_CONCURRENCY: usize = 4;

#[tauri::command]
#[specta::specta]
pub fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn get_config(app: AppHandle) -> Config {
    app.get_config().read().clone()
}

#[cfg(not(target_os = "android"))]
fn open_path_in_file_manager(app: &AppHandle, path: &str) -> anyhow::Result<()> {
    app.opener().reveal_item_in_dir(path)?;
    Ok(())
}

#[cfg(target_os = "android")]
fn open_path_in_file_manager(app: &AppHandle, path: &str) -> anyhow::Result<()> {
    let target = android_open_target(path);
    app.opener().open_path(target, None::<&str>)?;
    Ok(())
}

#[cfg(target_os = "android")]
fn android_open_target(path: &str) -> String {
    if path.starts_with("content://") || path.starts_with("file://") {
        return path.to_owned();
    }

    let target_path = android_open_path(path);
    let normalized_path = target_path.to_string_lossy().replace('\\', "/");
    format!("file://{normalized_path}")
}

#[cfg(target_os = "android")]
fn android_open_path(path: &str) -> PathBuf {
    let path_buf = PathBuf::from(path);

    if path_buf.is_dir() {
        return path_buf;
    }

    if path_buf.is_file() {
        if let Some(parent) = path_buf.parent() {
            return parent.to_path_buf();
        }
    }

    if let Some(parent) = path_buf.parent().filter(|parent| parent.exists()) {
        return parent.to_path_buf();
    }

    path_buf
}

#[tauri::command(async)]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn save_config(app: AppHandle, config: Config) -> CommandResult<()> {
    let config_state = app.get_config();
    let jm_client = app.get_jm_client();

    let proxy_changed = {
        let config_state = config_state.read();
        config_state.proxy_mode != config.proxy_mode
            || config_state.proxy_host != config.proxy_host
            || config_state.proxy_port != config.proxy_port
    };

    let enable_file_logger = config.enable_file_logger;
    let file_logger_changed = config_state.read().enable_file_logger != enable_file_logger;

    {
        let mut config_state = config_state.write();
        *config_state = config;
        config_state
            .save(&app)
            .map_err(|err| CommandError::from("保存配置失败", err))?;
        tracing::debug!("保存配置成功");
    }

    if proxy_changed {
        jm_client.reload_client();
    }

    if file_logger_changed {
        if enable_file_logger {
            logger::reload_file_logger()
                .map_err(|err| CommandError::from("重新加载文件日志失败", err))?;
        } else {
            logger::disable_file_logger()
                .map_err(|err| CommandError::from("禁用文件日志失败", err))?;
        }
    }

    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn login(
    app: AppHandle,
    username: String,
    password: String,
) -> CommandResult<GetUserProfileRespData> {
    let jm_client = app.get_jm_client();

    let user_profile = jm_client
        .login(&username, &password)
        .await
        .map_err(|err| CommandError::from("登录失败", err))?;

    Ok(user_profile)
}

#[tauri::command]
#[specta::specta]
pub async fn get_user_profile(app: AppHandle) -> CommandResult<GetUserProfileRespData> {
    let jm_client = app.get_jm_client();

    let user_profile = jm_client
        .get_user_profile()
        .await
        .map_err(|err| CommandError::from("获取用户信息失败", err))?;

    Ok(user_profile)
}

#[tauri::command]
#[specta::specta]
pub async fn search(
    app: AppHandle,
    keyword: String,
    page: i64,
    sort: SearchSort,
) -> CommandResult<SearchResultVariant> {
    let jm_client = app.get_jm_client();

    let search_resp = jm_client
        .search(&keyword, page, sort)
        .await
        .map_err(|err| CommandError::from("搜索失败", err))?;

    let search_result = SearchResultVariant::from_search_resp(&app, search_resp)
        .map_err(|err| CommandError::from("搜索失败", err))?;

    Ok(search_result)
}

#[tauri::command]
#[specta::specta]
pub async fn get_category_comics(
    app: AppHandle,
    category: String,
    page: i64,
    sort: SearchSort,
    time_range: CategoryTimeRange,
) -> CommandResult<SearchResult> {
    let jm_client = app.get_jm_client();

    let search_resp_data = jm_client
        .categories_filter(&category, page, sort, time_range)
        .await
        .map_err(|err| CommandError::from("分类浏览失败", err))?;

    SearchResult::from_resp_data(&app, search_resp_data)
        .map_err(|err| CommandError::from("分类浏览失败", err))
}

#[tauri::command]
#[specta::specta]
pub async fn get_tag_comics(
    app: AppHandle,
    tag: String,
    page: i64,
    sort: SearchSort,
    time_range: CategoryTimeRange,
) -> CommandResult<SearchResult> {
    let tags = parse_tag_query(&tag);
    if tags.is_empty() {
        return Ok(SearchResult::default());
    }

    if tags.len() > 1 {
        return get_multi_tag_comics(&app, &tags, page, sort, time_range)
            .await
            .map_err(|err| CommandError::from("标签浏览失败", err));
    }

    let jm_client = app.get_jm_client();

    let search_resp_data = jm_client
        .search_tag(&tags[0], page, sort, time_range)
        .await
        .map_err(|err| CommandError::from("标签浏览失败", err))?;

    SearchResult::from_resp_data(&app, search_resp_data)
        .map_err(|err| CommandError::from("标签浏览失败", err))
}

async fn get_multi_tag_comics(
    app: &AppHandle,
    tags: &[String],
    page: i64,
    sort: SearchSort,
    time_range: CategoryTimeRange,
) -> anyhow::Result<SearchResult> {
    let jm_client = app.get_jm_client().inner().clone();
    let mut tag_contents = Vec::with_capacity(tags.len());

    for tag in tags {
        let content =
            get_all_tag_search_content(&jm_client, tag, sort.clone(), time_range.clone()).await?;
        tag_contents.push(content);
    }

    let primary_content = tag_contents.remove(0);
    let other_id_sets = tag_contents
        .into_iter()
        .map(|content| {
            content
                .into_iter()
                .map(|comic| comic.id)
                .collect::<HashSet<_>>()
        })
        .collect::<Vec<_>>();

    let filtered_content = filter_content_by_tag_id_sets(primary_content, &other_id_sets);
    let total = filtered_content.len() as i64;
    let normalized_page = page.max(1);
    let start = ((normalized_page - 1) as usize).saturating_mul(DEFAULT_SEARCH_PAGE_SIZE);
    let content = filtered_content
        .into_iter()
        .skip(start)
        .take(DEFAULT_SEARCH_PAGE_SIZE)
        .collect();

    SearchResult::from_resp_data(
        app,
        SearchRespData {
            search_query: tags.join(" "),
            total,
            content,
        },
    )
}

async fn get_all_tag_search_content(
    jm_client: &JmClient,
    tag: &str,
    sort: SearchSort,
    time_range: CategoryTimeRange,
) -> anyhow::Result<Vec<ComicInSearchRespData>> {
    let first_page = jm_client
        .search_tag(tag, 1, sort.clone(), time_range.clone())
        .await?;
    let page_size = first_page.content.len().max(1);
    let page_count = search_page_count(first_page.total, page_size);
    let mut content = first_page.content;

    if page_count <= 1 {
        return Ok(content);
    }

    let sem = Arc::new(Semaphore::new(TAG_SEARCH_PAGE_CONCURRENCY));
    let mut join_set = JoinSet::new();

    for page in 2..=page_count {
        let permit = sem.clone();
        let jm_client = jm_client.clone();
        let tag = tag.to_owned();
        let sort = sort.clone();
        let time_range = time_range.clone();

        join_set.spawn(async move {
            let _permit = permit.acquire_owned().await?;
            let page_result = jm_client.search_tag(&tag, page, sort, time_range).await?;
            Ok::<_, anyhow::Error>((page, page_result))
        });
    }

    let mut remaining_pages = Vec::new();
    while let Some(result) = join_set.join_next().await {
        remaining_pages.push(result.context("等待标签分页任务失败")??);
    }
    remaining_pages.sort_by_key(|(page, _)| *page);

    for (_, mut page_result) in remaining_pages {
        content.append(&mut page_result.content);
    }

    Ok(content)
}

fn search_page_count(total: i64, page_size: usize) -> i64 {
    if total <= 0 {
        return 0;
    }

    let page_size = page_size as i64;
    ((total + page_size - 1) / page_size).max(1)
}

fn filter_content_by_tag_id_sets(
    primary_content: Vec<ComicInSearchRespData>,
    other_id_sets: &[HashSet<String>],
) -> Vec<ComicInSearchRespData> {
    primary_content
        .into_iter()
        .filter(|comic| other_id_sets.iter().all(|ids| ids.contains(&comic.id)))
        .collect()
}

fn parse_tag_query(tag: &str) -> Vec<String> {
    let separators = [' ', '\t', '\r', '\n', ',', '，', '、'];

    tag.split(|ch| separators.contains(&ch))
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .fold(Vec::new(), |mut tags, tag| {
            if !tags.iter().any(|existing| existing == tag) {
                tags.push(tag.to_owned());
            }
            tags
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comic(id: &str) -> ComicInSearchRespData {
        ComicInSearchRespData {
            id: id.to_owned(),
            ..Default::default()
        }
    }

    #[test]
    fn parse_tag_query_splits_and_deduplicates_tags() {
        assert_eq!(
            parse_tag_query("  纯爱 韩漫,中文，姐姐、纯爱  "),
            vec!["纯爱", "韩漫", "中文", "姐姐"]
        );
    }

    #[test]
    fn filter_content_by_tag_id_sets_keeps_only_comics_in_every_set() {
        let content = vec![comic("1"), comic("2"), comic("3")];
        let other_id_sets = vec![
            HashSet::from(["1".to_owned(), "2".to_owned()]),
            HashSet::from(["2".to_owned(), "3".to_owned()]),
        ];

        let filtered = filter_content_by_tag_id_sets(content, &other_id_sets);
        let ids = filtered
            .into_iter()
            .map(|comic| comic.id)
            .collect::<Vec<_>>();

        assert_eq!(ids, vec!["2"]);
    }
}

#[tauri::command]
#[specta::specta]
pub async fn get_comic(app: AppHandle, aid: i64) -> CommandResult<Comic> {
    let comic = utils::get_comic(app.clone(), aid)
        .await
        .map_err(|err| CommandError::from(&format!("获取ID为`{aid}`的漫画信息失败"), err))?;

    Ok(comic)
}

#[tauri::command]
#[specta::specta]
pub async fn get_chapter_preview_manifest(
    app: AppHandle,
    comic: Comic,
    chapter_id: i64,
) -> CommandResult<ChapterPreviewManifest> {
    let chapter_info = comic
        .chapter_infos
        .iter()
        .find(|chapter| chapter.chapter_id == chapter_id)
        .context(format!("未找到章节ID为`{chapter_id}`的章节信息"))
        .map_err(|err| CommandError::from("获取预览章节失败", err))?;

    let local_image_refs = chapter_info
        .chapter_download_dir
        .as_deref()
        .filter(|chapter_download_dir| chapter_download_dir.exists())
        .map(get_local_preview_image_refs)
        .transpose()
        .map_err(|err| CommandError::from("获取本地预览图片失败", err))?;

    let image_refs = match local_image_refs {
        Some(image_refs) if !image_refs.is_empty() => image_refs,
        _ => get_online_preview_image_refs(&app, chapter_id)
            .await
            .map_err(|err| CommandError::from("获取在线预览图片失败", err))?,
    };

    Ok(ChapterPreviewManifest {
        comic_id: comic.id,
        comic_title: comic.name.clone(),
        chapter_id,
        chapter_title: chapter_info.chapter_title.clone(),
        image_refs,
    })
}

#[tauri::command]
#[specta::specta]
pub async fn load_chapter_preview_image(
    app: AppHandle,
    image_ref: ChapterPreviewImageRef,
) -> CommandResult<PreviewImageData> {
    let (img_data, format) = match image_ref {
        ChapterPreviewImageRef::Local { path } => {
            let img_data = std::fs::read(&path)
                .context(format!("读取本地图片`{}`失败", path.display()))
                .map_err(|err| CommandError::from("加载本地预览图片失败", err))?;
            let format = image::guess_format(&img_data)
                .context(format!("识别本地图片`{}`格式失败", path.display()))
                .map_err(|err| CommandError::from("加载本地预览图片失败", err))?;

            (img_data, format)
        }
        ChapterPreviewImageRef::Online { url, block_num } => {
            let (src_img_data, src_format) = app
                .get_jm_client()
                .get_img_data_and_format(&url)
                .await
                .context(format!("下载在线预览图片`{url}`失败"))
                .map_err(|err| CommandError::from("加载在线预览图片失败", err))?;
            let download_format = app.get_config().read().download_format;
            process_img_data(download_format, block_num, src_img_data, src_format)
                .await
                .context(format!("处理在线预览图片`{url}`失败"))
                .map_err(|err| CommandError::from("加载在线预览图片失败", err))?
        }
    };

    let data_url = format!(
        "data:{};base64,{}",
        image_format_mime(format),
        general_purpose::STANDARD.encode(img_data)
    );

    Ok(PreviewImageData { data_url })
}

#[tauri::command(async)]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn get_local_favorite_comics(app: AppHandle) -> CommandResult<Vec<LocalFavoriteComic>> {
    let mut comics = read_local_favorite_comics(&app)
        .map_err(|err| CommandError::from("读取本地收藏失败", err))?;
    sync_local_favorite_comics(&app, &mut comics)
        .map_err(|err| CommandError::from("同步本地收藏状态失败", err))?;
    write_local_favorite_comics(&app, &comics)
        .map_err(|err| CommandError::from("保存本地收藏失败", err))?;

    Ok(comics)
}

#[tauri::command(async)]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn add_local_favorite_comic(
    app: AppHandle,
    mut comic: LocalFavoriteComic,
) -> CommandResult<Vec<LocalFavoriteComic>> {
    let mut comics = read_local_favorite_comics(&app)
        .map_err(|err| CommandError::from("读取本地收藏失败", err))?;

    if let Some(existing) = comics.iter().find(|favorite| favorite.id == comic.id) {
        comic.added_at = existing.added_at;
    } else if comic.added_at <= 0 {
        comic.added_at = current_timestamp_millis();
    }

    comics.retain(|favorite| favorite.id != comic.id);
    comics.push(comic);
    sync_local_favorite_comics(&app, &mut comics)
        .map_err(|err| CommandError::from("同步本地收藏状态失败", err))?;
    write_local_favorite_comics(&app, &comics)
        .map_err(|err| CommandError::from("保存本地收藏失败", err))?;

    Ok(comics)
}

#[tauri::command(async)]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn remove_local_favorite_comic(
    app: AppHandle,
    comic_id: i64,
) -> CommandResult<Vec<LocalFavoriteComic>> {
    let mut comics = read_local_favorite_comics(&app)
        .map_err(|err| CommandError::from("读取本地收藏失败", err))?;
    comics.retain(|favorite| favorite.id != comic_id);
    sync_local_favorite_comics(&app, &mut comics)
        .map_err(|err| CommandError::from("同步本地收藏状态失败", err))?;
    write_local_favorite_comics(&app, &comics)
        .map_err(|err| CommandError::from("保存本地收藏失败", err))?;

    Ok(comics)
}

fn local_favorite_comics_path(app: &AppHandle) -> anyhow::Result<PathBuf> {
    Ok(app.path().app_data_dir()?.join("local_favorites.json"))
}

fn read_local_favorite_comics(app: &AppHandle) -> anyhow::Result<Vec<LocalFavoriteComic>> {
    let path = local_favorite_comics_path(app)?;
    if !path.exists() {
        return Ok(Vec::new());
    }

    let content =
        std::fs::read_to_string(&path).context(format!("读取`{}`失败", path.display()))?;
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }

    let mut comics = serde_json::from_str::<Vec<LocalFavoriteComic>>(&content)
        .context(format!("将`{}`反序列化为本地收藏失败", path.display()))?;
    normalize_local_favorite_comics(&mut comics);

    Ok(comics)
}

fn write_local_favorite_comics(
    app: &AppHandle,
    comics: &[LocalFavoriteComic],
) -> anyhow::Result<()> {
    let path = local_favorite_comics_path(app)?;
    let parent = path
        .parent()
        .context(format!("`{}`没有父目录", path.display()))?;
    std::fs::create_dir_all(parent).context(format!("创建目录`{}`失败", parent.display()))?;
    let content = serde_json::to_string_pretty(comics).context("将本地收藏序列化为JSON失败")?;
    std::fs::write(&path, content).context(format!("写入`{}`失败", path.display()))?;

    Ok(())
}

fn sync_local_favorite_comics(
    app: &AppHandle,
    comics: &mut Vec<LocalFavoriteComic>,
) -> anyhow::Result<()> {
    let id_to_dir_map = utils::create_id_to_dir_map(app).context("创建漫画ID到下载目录映射失败")?;
    comics
        .iter_mut()
        .for_each(|comic| comic.update_fields(&id_to_dir_map));
    normalize_local_favorite_comics(comics);

    Ok(())
}

fn normalize_local_favorite_comics(comics: &mut Vec<LocalFavoriteComic>) {
    comics.sort_by(|a, b| b.added_at.cmp(&a.added_at).then_with(|| a.id.cmp(&b.id)));
    let mut seen_ids = HashSet::new();
    comics.retain(|comic| seen_ids.insert(comic.id));
}

fn current_timestamp_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis().try_into().unwrap_or(i64::MAX))
        .unwrap_or_default()
}

fn get_local_preview_image_refs(
    chapter_download_dir: &Path,
) -> anyhow::Result<Vec<ChapterPreviewImageRef>> {
    let mut image_paths: Vec<PathBuf> = std::fs::read_dir(chapter_download_dir)
        .context(format!(
            "读取章节目录`{}`失败",
            chapter_download_dir.display()
        ))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_preview_image_path(path))
        .collect();

    image_paths.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

    let image_refs = image_paths
        .into_iter()
        .map(|path| ChapterPreviewImageRef::Local { path })
        .collect();

    Ok(image_refs)
}

async fn get_online_preview_image_refs(
    app: &AppHandle,
    chapter_id: i64,
) -> anyhow::Result<Vec<ChapterPreviewImageRef>> {
    let jm_client = app.get_jm_client();
    let (scramble_id, chapter_resp_data) = tokio::try_join!(
        jm_client.get_scramble_id(chapter_id),
        jm_client.get_chapter(chapter_id)
    )?;

    let image_refs = chapter_resp_data
        .images
        .into_iter()
        .filter_map(|filename| {
            let file_path = Path::new(&filename);
            let ext = file_path.extension()?.to_str()?.to_lowercase();
            let url = format!("https://{IMAGE_DOMAIN}/media/photos/{chapter_id}/{filename}");

            if ext == "gif" {
                return Some(ChapterPreviewImageRef::Online { url, block_num: 0 });
            }

            if ext != "webp" {
                return None;
            }

            let filename_without_ext = file_path.file_stem()?.to_str()?;
            let block_num = calculate_block_num(scramble_id, chapter_id, filename_without_ext);

            Some(ChapterPreviewImageRef::Online { url, block_num })
        })
        .collect();

    Ok(image_refs)
}

fn is_preview_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_lowercase)
        .is_some_and(|ext| matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "gif"))
}

fn image_format_mime(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::Png => "image/png",
        ImageFormat::WebP => "image/webp",
        ImageFormat::Gif => "image/gif",
        _ => "application/octet-stream",
    }
}

#[tauri::command(async)]
#[specta::specta]
pub async fn get_favorite_folder(
    app: AppHandle,
    folder_id: i64,
    page: i64,
    sort: FavoriteSort,
) -> CommandResult<GetFavoriteResult> {
    let jm_client = app.get_jm_client();

    let get_favorite_resp_data = jm_client
        .get_favorite_folder(folder_id, page, sort)
        .await
        .map_err(|err| CommandError::from("获取收藏夹失败", err))?;

    let get_favorite_result = GetFavoriteResult::from_resp_data(&app, get_favorite_resp_data)
        .map_err(|err| CommandError::from("获取收藏夹失败", err))?;

    Ok(get_favorite_result)
}

#[tauri::command(async)]
#[specta::specta]
pub async fn get_weekly_info(app: AppHandle) -> CommandResult<GetWeeklyInfoRespData> {
    let jm_client = app.get_jm_client();

    let weekly_info = jm_client
        .get_weekly_info()
        .await
        .map_err(|err| CommandError::from("获取每周必看信息失败", err))?;

    Ok(weekly_info)
}

#[tauri::command(async)]
#[specta::specta]
pub async fn get_weekly(
    app: AppHandle,
    category_id: String,
    type_id: String,
) -> CommandResult<GetWeeklyResult> {
    let jm_client = app.get_jm_client();

    let get_weekly_resp_data = jm_client
        .get_weekly(&category_id, &type_id)
        .await
        .map_err(|err| CommandError::from("获取每周必看失败", err))?;

    let get_weekly_result = GetWeeklyResult::from_resp_data(&app, get_weekly_resp_data)
        .map_err(|err| CommandError::from("获取每周必看失败", err))?;

    Ok(get_weekly_result)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(async)]
#[specta::specta]
pub fn create_download_task(app: AppHandle, comic: Comic, chapter_id: i64) -> CommandResult<()> {
    let download_manager = app.get_download_manager();
    let comic_title = comic.name.clone();

    download_manager
        .create_download_task(comic, chapter_id)
        .map_err(|err| {
            let err_title = format!("`{comic_title}`的章节ID为`{chapter_id}`的下载任务创建失败");
            CommandError::from(&err_title, err)
        })?;

    tracing::debug!("创建章节ID为`{chapter_id}`的下载任务成功");
    Ok(())
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(async)]
#[specta::specta]
pub fn pause_download_task(app: AppHandle, chapter_id: i64) -> CommandResult<()> {
    let download_manager = app.get_download_manager();

    download_manager
        .pause_download_task(chapter_id)
        .map_err(|err| {
            CommandError::from(&format!("暂停章节ID为`{chapter_id}`的下载任务失败"), err)
        })?;

    tracing::debug!("暂停章节ID为`{chapter_id}`的下载任务成功");
    Ok(())
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(async)]
#[specta::specta]
pub fn resume_download_task(app: AppHandle, chapter_id: i64) -> CommandResult<()> {
    let download_manager = app.get_download_manager();

    download_manager
        .resume_download_task(chapter_id)
        .map_err(|err| {
            CommandError::from(&format!("恢复章节ID为`{chapter_id}`的下载任务失败"), err)
        })?;

    tracing::debug!("恢复章节ID为`{chapter_id}`的下载任务成功");
    Ok(())
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(async)]
#[specta::specta]
pub fn cancel_download_task(app: AppHandle, chapter_id: i64) -> CommandResult<()> {
    let download_manager = app.get_download_manager();

    download_manager
        .cancel_download_task(chapter_id)
        .map_err(|err| {
            CommandError::from(&format!("取消章节ID为`{chapter_id}`的下载任务失败"), err)
        })?;

    tracing::debug!("取消章节ID为`{chapter_id}`的下载任务成功");
    Ok(())
}

#[tauri::command(async)]
#[specta::specta]
pub async fn download_comic(app: AppHandle, aid: i64) -> CommandResult<()> {
    let download_manager = app.get_download_manager();

    let comic = utils::get_comic(app.clone(), aid)
        .await
        .map_err(|err| CommandError::from(&format!("获取ID为`{aid}`的漫画信息失败"), err))?;

    let comic_title = &comic.name;

    let chapter_ids: Vec<i64> = comic
        .chapter_infos
        .iter()
        .filter(|chapter_info| chapter_info.is_downloaded != Some(true))
        .map(|chapter_info| chapter_info.chapter_id)
        .collect();

    if chapter_ids.is_empty() {
        let err = anyhow!("漫画`{comic_title}`的所有章节都已存在于下载目录，无需重复下载");
        return Err(CommandError::from("一键下载漫画失败", err));
    }

    for chapter_id in chapter_ids {
        download_manager
            .create_download_task(comic.clone(), chapter_id)
            .map_err(|err| CommandError::from("一键下载漫画失败", err))?;
    }

    tracing::debug!("一键下载漫画成功，已为所有需要下载的章节创建下载任务");
    Ok(())
}

#[allow(clippy::cast_possible_wrap)]
#[tauri::command(async)]
#[specta::specta]
pub async fn download_all_favorites(app: AppHandle) -> CommandResult<()> {
    let config = app.get_config();
    let jm_client = app.get_jm_client().inner().clone();
    let download_manager = app.get_download_manager();

    let mut favorite_comics = Vec::new();
    // 发送正在获取收藏夹事件
    let _ = DownloadAllFavoritesEvent::GetFavoritesStart.emit(&app);
    // 获取收藏夹第一页
    let first_page = jm_client
        .get_favorite_folder(0, 1, FavoriteSort::FavoriteTime)
        .await
        .map_err(|err| CommandError::from("获取收藏夹失败", err))?;
    favorite_comics.extend(first_page.list);
    // 计算总页数
    let count = first_page.count;
    let total = first_page
        .total
        .parse::<i64>()
        .map_err(|err| CommandError::from("获取收藏夹失败", err))?;
    let page_count = (total / count) + 1;
    // 获取收藏夹剩余页
    let sem = Arc::new(Semaphore::new(5));
    let mut join_set = JoinSet::new();
    for page in 2..=page_count {
        let jm_client = jm_client.clone();
        let sem = sem.clone();
        join_set.spawn(async move {
            let _permit = sem.acquire().await?;
            let page = jm_client
                .get_favorite_folder(0, page, FavoriteSort::FavoriteTime)
                .await?;
            Ok::<_, anyhow::Error>(page)
        });
    }
    // 等待所有请求完成
    while let Some(Ok(get_favorite_result)) = join_set.join_next().await {
        // 如果有请求失败，直接返回错误
        let page = get_favorite_result.map_err(|err| CommandError::from("获取收藏夹失败", err))?;
        favorite_comics.extend(page.list);
    }
    // 至此，收藏夹已经全部获取完毕
    let total = favorite_comics.len() as i64;

    let interval_sec = config.read().download_all_favorites_interval_sec;
    for (i, favorite_comic) in favorite_comics.into_iter().enumerate() {
        let comic_title = &favorite_comic.name;
        let comic_id = match favorite_comic
            .id
            .parse::<i64>()
            .context("将id解析为i64失败")
        {
            Ok(id) => id,
            Err(err) => {
                let err_title = format!("下载收藏夹过程中，获取漫画`{comic_title}`失败，已跳过");
                let string_chain = err.to_string_chain();
                tracing::error!(err_title, message = string_chain);
                sleep(Duration::from_secs(interval_sec)).await;
                continue;
            }
        };

        let comic = match utils::get_comic(app.clone(), comic_id).await {
            Ok(comic) => comic,
            Err(err) => {
                let err_title = format!("下载收藏夹过程中，获取漫画`{comic_title}`失败，已跳过");
                let err = err.context("可能是频率太高，请手动去`配置`里调整`下载整个收藏夹时，每处理完一个收藏夹中的漫画后休息`");
                let string_chain = err.to_string_chain();
                tracing::error!(err_title, message = string_chain);
                sleep(Duration::from_secs(interval_sec)).await;
                continue;
            }
        };

        let current = (i + 1) as i64;
        let _ = DownloadAllFavoritesEvent::GetComicsProgress { current, total }.emit(&app);

        // 给每个漫画未下载的章节创建下载任务
        let chapter_infos: Vec<&ChapterInfo> = comic
            .chapter_infos
            .iter()
            .filter(|chapter_info| chapter_info.is_downloaded != Some(true))
            .collect();

        if chapter_infos.is_empty() {
            sleep(Duration::from_secs(interval_sec)).await;
            continue;
        }

        let _ = DownloadAllFavoritesEvent::StartCreateDownloadTasks {
            comic_id: comic.id,
            comic_title: comic.name.clone(),
            current: 0,
            total: chapter_infos.len() as i64,
        }
        .emit(&app);

        for (current, chapter_info) in chapter_infos.into_iter().enumerate() {
            let current = current as i64 + 1;
            let _ = download_manager.create_download_task(comic.clone(), chapter_info.chapter_id);

            let _ = DownloadAllFavoritesEvent::CreatingDownloadTask {
                comic_id: comic.id,
                current,
            }
            .emit(&app);

            sleep(Duration::from_millis(100)).await;
        }

        let _ = DownloadAllFavoritesEvent::EndCreateDownloadTasks { comic_id: comic.id }.emit(&app);

        sleep(Duration::from_secs(interval_sec)).await;
    }
    // 至此，所有收藏夹漫画的下载任务已经全部创建完毕
    let _ = DownloadAllFavoritesEvent::GetComicsEnd.emit(&app);

    Ok(())
}

#[allow(clippy::cast_possible_wrap)]
#[tauri::command(async)]
#[specta::specta]
pub async fn update_downloaded_comics(app: AppHandle) -> CommandResult<()> {
    let config = app.get_config();
    let download_manager = app.get_download_manager();

    // 从下载目录中获取已下载的漫画
    let downloaded_comics = get_downloaded_comics(app.clone());

    let total = downloaded_comics.len() as i64;
    let interval_sec = config.read().update_downloaded_comics_interval_sec;
    let _ = UpdateDownloadedComicsEvent::GetComicStart { total }.emit(&app);

    for (i, downloaded_comic) in downloaded_comics.into_iter().enumerate() {
        let comic_title = &downloaded_comic.name;
        let comic_id = downloaded_comic.id;
        let current = (i + 1) as i64;
        let _ = UpdateDownloadedComicsEvent::GetComicProgress { current, total }.emit(&app);

        let comic = match utils::get_comic(app.clone(), comic_id)
            .await
            .context(format!("获取ID为`{comic_id}`的漫画失败"))
        {
            Ok(comic) => comic,
            Err(err) => {
                let err_title = format!("更新库存过程中，获取漫画`{comic_title}`失败，已跳过");
                let err = err.context("可能是频率太高，请手动去`配置`里调整`更新库存时，每处理完一个已下载的漫画后休息`");
                let string_chain = err.to_string_chain();
                tracing::error!(err_title, message = string_chain);
                sleep(Duration::from_secs(interval_sec)).await;
                continue;
            }
        };

        // 至少有一个章节已下载
        let has_downloaded_chapter = comic
            .chapter_infos
            .iter()
            .any(|chapter_info| chapter_info.is_downloaded == Some(true));

        if !has_downloaded_chapter {
            sleep(Duration::from_secs(interval_sec)).await;
            continue;
        }

        let chapter_infos: Vec<&ChapterInfo> = comic
            .chapter_infos
            .iter()
            .filter(|chapter| chapter.is_downloaded != Some(true))
            .collect();

        if chapter_infos.is_empty() {
            sleep(Duration::from_secs(interval_sec)).await;
            continue;
        }

        let _ = UpdateDownloadedComicsEvent::CreateDownloadTasksStart {
            comic_id: comic.id,
            comic_title: comic.name.clone(),
            current: 0,
            total: chapter_infos.len() as i64,
        }
        .emit(&app);

        for (i, chapter_info) in chapter_infos.into_iter().enumerate() {
            let chapter_id = chapter_info.chapter_id;
            let current = (i + 1) as i64;

            let _ = download_manager.create_download_task(comic.clone(), chapter_id);

            let _ = UpdateDownloadedComicsEvent::CreateDownloadTaskProgress {
                comic_id: comic.id,
                current,
            }
            .emit(&app);

            sleep(Duration::from_millis(100)).await;
        }

        let _ =
            UpdateDownloadedComicsEvent::CreateDownloadTasksEnd { comic_id: comic.id }.emit(&app);

        sleep(Duration::from_secs(interval_sec)).await;
    }

    let _ = UpdateDownloadedComicsEvent::GetComicEnd.emit(&app);

    Ok(())
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(async)]
#[specta::specta]
pub fn show_path_in_file_manager(app: AppHandle, path: &str) -> CommandResult<()> {
    open_path_in_file_manager(&app, path)
        .context(format!("在文件管理器中打开`{path}`失败"))
        .map_err(|err| CommandError::from("在文件管理器中打开失败", err))?;
    Ok(())
}

#[tauri::command(async)]
#[specta::specta]
pub async fn sync_favorite_folder(app: AppHandle) -> CommandResult<()> {
    let jm_client = app.get_jm_client();
    // 同步收藏夹的方式是随便收藏一个漫画
    // 调用两次toggle是因为要把新收藏的漫画取消收藏
    let task1 = jm_client.toggle_favorite_comic(468_984);
    let task2 = jm_client.toggle_favorite_comic(468_984);
    let (resp1, resp2) =
        tokio::try_join!(task1, task2).map_err(|err| CommandError::from("同步收藏夹失败", err))?;
    if resp1.toggle_type == resp2.toggle_type {
        let toggle_type = resp1.toggle_type;
        let err_title = "同步收藏夹失败";
        let err = anyhow!("两个请求都是`{toggle_type:?}`操作");
        return Err(CommandError::from(err_title, err));
    }

    Ok(())
}

#[allow(clippy::needless_pass_by_value)]
#[allow(clippy::too_many_lines)]
#[tauri::command(async)]
#[specta::specta]
pub fn get_downloaded_comics(app: AppHandle) -> Vec<Comic> {
    let download_dir = app.get_config().read().download_dir.clone();
    // 遍历下载目录，获取所有漫画元数据文件的路径和修改时间
    let mut metadata_path_with_modify_time = Vec::new();
    for entry in WalkDir::new(&download_dir)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();

        if !entry.is_comic_metadata() {
            continue;
        }

        let metadata = match path
            .metadata()
            .map_err(anyhow::Error::from)
            .context(format!("获取`{}`的metadata失败", path.display()))
        {
            Ok(metadata) => metadata,
            Err(err) => {
                let err_title = "获取已下载漫画的过程中遇到错误，已跳过";
                let string_chain = err.to_string_chain();
                tracing::error!(err_title, message = string_chain);
                continue;
            }
        };

        let modify_time = match metadata
            .modified()
            .map_err(anyhow::Error::from)
            .context(format!("获取`{}`的修改时间失败", path.display()))
        {
            Ok(modify_time) => modify_time,
            Err(err) => {
                let err_title = "获取已下载漫画的过程中遇到错误，已跳过";
                let string_chain = err.to_string_chain();
                tracing::error!(err_title, message = string_chain);
                continue;
            }
        };

        metadata_path_with_modify_time.push((path.to_path_buf(), modify_time));
    }
    // 按照文件修改时间排序，最新的排在最前面
    metadata_path_with_modify_time.sort_by(|(_, a), (_, b)| b.cmp(a));

    let mut downloaded_comics = Vec::new();
    for (metadata_path, _) in metadata_path_with_modify_time {
        match Comic::from_metadata(&metadata_path).context(format!(
            "从元数据`{}`转为Comic失败",
            metadata_path.display()
        )) {
            Ok(comic) => downloaded_comics.push(comic),
            Err(err) => {
                let err_title = "获取已下载漫画的过程中遇到错误，已跳过";
                let string_chain = err.to_string_chain();
                tracing::error!(err_title, message = string_chain);
            }
        }
    }
    // 按照漫画ID分组，以方便去重
    let mut comics_by_id: IndexMap<i64, Vec<Comic>> = IndexMap::new();
    for comic in downloaded_comics {
        comics_by_id.entry(comic.id).or_default().push(comic);
    }

    let mut unique_comics = Vec::new();
    for (_comic_id, mut comics) in comics_by_id {
        // 该漫画ID对应的所有漫画下载目录，可能有多个版本，所以需要去重
        let comic_download_dirs: Vec<&PathBuf> = comics
            .iter()
            .filter_map(|comic| comic.comic_download_dir.as_ref())
            .collect();

        if comic_download_dirs.is_empty() {
            // 其实这种情况不应该发生，因为漫画元数据文件应该总是有下载目录的
            continue;
        }

        // 选第一个作为保留的漫画
        let chosen_download_dir = comic_download_dirs[0];

        if comics.len() > 1 {
            let dir_paths_string = comic_download_dirs
                .iter()
                .map(|path| format!("`{}`", path.display()))
                .collect::<Vec<String>>()
                .join(", ");
            // 如果有重复的漫画，打印错误信息
            let comic_title = &comics[0].name;
            let err_title = "获取已下载漫画的过程中遇到错误";
            let string_chain = anyhow!("所有版本路径: [{dir_paths_string}]")
                .context(format!(
                    "此次获取已下载漫画的结果中只保留版本`{}`",
                    chosen_download_dir.display()
                ))
                .context(format!(
                    "漫画`{comic_title}`在下载目录里有多个版本，请手动处理，只保留一个版本"
                ))
                .to_string_chain();
            tracing::error!(err_title, message = string_chain);
        }
        // 取第一个作为保留的漫画
        let chosen_comic = comics.remove(0);
        unique_comics.push(chosen_comic);
    }

    unique_comics
}

#[tauri::command(async)]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn export_cbz(app: AppHandle, comic: Comic) -> CommandResult<()> {
    let comic_title = &comic.name;
    export::cbz(&app, &comic)
        .context(format!("漫画`{comic_title}`导出cbz失败"))
        .map_err(|err| CommandError::from("导出cbz失败", err))?;
    Ok(())
}

#[tauri::command(async)]
#[specta::specta]
#[allow(clippy::needless_pass_by_value)]
pub fn export_pdf(app: AppHandle, comic: Comic) -> CommandResult<()> {
    let comic_title = &comic.name;
    export::pdf(&app, &comic)
        .context(format!("漫画`{comic_title}`导出pdf失败"))
        .map_err(|err| CommandError::from("导出pdf失败", err))?;
    Ok(())
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(async)]
#[specta::specta]
pub fn get_logs_dir_size(app: AppHandle) -> CommandResult<u64> {
    let logs_dir = logger::logs_dir(&app)
        .context("获取日志目录失败")
        .map_err(|err| CommandError::from("获取日志目录大小失败", err))?;
    let logs_dir_size = std::fs::read_dir(&logs_dir)
        .context(format!("读取日志目录`{}`失败", logs_dir.display()))
        .map_err(|err| CommandError::from("获取日志目录大小失败", err))?
        .filter_map(Result::ok)
        .filter_map(|entry| entry.metadata().ok())
        .map(|metadata| metadata.len())
        .sum::<u64>();
    tracing::debug!("获取日志目录大小成功");
    Ok(logs_dir_size)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(async)]
#[specta::specta]
pub fn get_synced_comic(app: AppHandle, mut comic: Comic) -> CommandResult<Comic> {
    let id_to_dir_map = utils::create_id_to_dir_map(&app)
        .context("创建漫画ID到下载目录映射失败")
        .map_err(|err| {
            CommandError::from(&format!("漫画`{}`同步Comic的字段失败", comic.name), err)
        })?;

    comic.update_fields(&id_to_dir_map).map_err(|err| {
        CommandError::from(&format!("漫画`{}`同步Comic的字段失败", comic.name), err)
    })?;

    Ok(comic)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(async)]
#[specta::specta]
pub fn get_synced_comic_in_favorite(
    app: AppHandle,
    mut comic: ComicInFavorite,
) -> CommandResult<ComicInFavorite> {
    let id_to_dir_map = utils::create_id_to_dir_map(&app)
        .context("创建漫画ID到下载目录映射失败")
        .map_err(|err| {
            let err_title = format!("漫画`{}`同步ComicInFavorite的字段失败", comic.name);
            CommandError::from(&err_title, err)
        })?;

    comic.update_fields(&id_to_dir_map);

    Ok(comic)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(async)]
#[specta::specta]
pub fn get_synced_comic_in_search(
    app: AppHandle,
    mut comic: ComicInSearch,
) -> CommandResult<ComicInSearch> {
    let id_to_dir_map = utils::create_id_to_dir_map(&app)
        .context("创建漫画ID到下载目录映射失败")
        .map_err(|err| {
            let err_title = format!("漫画`{}`同步ComicInSearch的字段失败", comic.name);
            CommandError::from(&err_title, err)
        })?;

    comic.update_fields(&id_to_dir_map);

    Ok(comic)
}

#[allow(clippy::needless_pass_by_value)]
#[tauri::command(async)]
#[specta::specta]
pub fn get_synced_comic_in_weekly(
    app: AppHandle,
    mut comic: ComicInWeekly,
) -> CommandResult<ComicInWeekly> {
    let id_to_dir_map = utils::create_id_to_dir_map(&app)
        .context("创建漫画ID到下载目录映射失败")
        .map_err(|err| {
            let err_title = format!("漫画`{}`同步ComicInWeekly的字段失败", comic.name);
            CommandError::from(&err_title, err)
        })?;

    comic.update_fields(&id_to_dir_map);

    Ok(comic)
}
