use std::{error::Error, fmt};

use mwbot::{
    Bot,
    generators::{
        EmbeddedIn, Generator, categories::CategoryMembers, link::LinksHere, search::Search,
    },
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    sync::{Mutex, OnceLock},
    time::Duration,
};

use crate::AppResult;

#[derive(Clone, Copy, Debug)]
pub enum PageListKind {
    CategoryMembers,
    Backlinks,
    Transclusions,
    Search,
}

#[derive(Clone, Copy, Debug)]
pub enum ApiPageListKind {
    Watchlist,
    Contributions,
    LinksOnPage,
    CategoriesOnPage,
    RedirectsToPage,
}

pub async fn api_page_list(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
    kind: ApiPageListKind,
    value: &str,
    namespaces: &[i64],
    limit: usize,
) -> Result<Vec<NormalizedTitle>, String> {
    let client = authenticated_client(wiki_url, user_agent, access_token)
        .await
        .map_err(|error| error.to_string())?;
    let (module, name, key, argument) = match kind {
        ApiPageListKind::Watchlist => ("list", "watchlistraw", "watchlistraw", ""),
        ApiPageListKind::Contributions => ("list", "usercontribs", "usercontribs", "ucuser"),
        ApiPageListKind::LinksOnPage => ("prop", "links", "links", "titles"),
        ApiPageListKind::CategoriesOnPage => ("prop", "categories", "categories", "titles"),
        ApiPageListKind::RedirectsToPage => ("prop", "redirects", "redirects", "titles"),
    };
    let limit_parameter = match kind {
        ApiPageListKind::Watchlist => "wrlimit",
        ApiPageListKind::Contributions => "uclimit",
        ApiPageListKind::LinksOnPage => "pllimit",
        ApiPageListKind::CategoriesOnPage => "cllimit",
        ApiPageListKind::RedirectsToPage => "rdlimit",
    };
    let namespace_parameter = match kind {
        ApiPageListKind::Watchlist => "wrnamespace",
        ApiPageListKind::Contributions => "ucnamespace",
        ApiPageListKind::LinksOnPage => "plnamespace",
        ApiPageListKind::CategoriesOnPage => "clnamespace",
        ApiPageListKind::RedirectsToPage => "rdnamespace",
    };
    let mut params = vec![
        ("action".to_owned(), "query".to_owned()),
        (module.to_owned(), name.to_owned()),
        (limit_parameter.to_owned(), "max".to_owned()),
        ("formatversion".to_owned(), "2".to_owned()),
    ];
    if !argument.is_empty() {
        params.push((argument.to_owned(), value.to_owned()));
    }
    if !namespaces.is_empty() && !matches!(kind, ApiPageListKind::CategoriesOnPage) {
        params.push((
            namespace_parameter.to_owned(),
            namespaces
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join("|"),
        ));
    }
    let mut titles = Vec::new();
    let mut seen = HashSet::new();
    let mut requests = 0;
    while titles.len() < limit && requests < 20 {
        requests += 1;
        let response: Value = client
            .get(params.clone())
            .await
            .map_err(|error| error.to_string())?;
        for title in api_list_titles(&response, module, key) {
            if seen.insert(title.to_owned()) {
                titles.push(title.to_owned());
            }
            if titles.len() == limit {
                break;
            }
        }
        let Some(next) = response.get("continue").and_then(Value::as_object) else {
            break;
        };
        params.retain(|(key, _)| key != "continue" && !key.ends_with("continue"));
        for (key, value) in next {
            if let Some(value) = value.as_str() {
                params.push((key.clone(), value.to_owned()));
            }
        }
        if !next.keys().any(|key| key != "continue") {
            break;
        }
    }
    let mut pages = normalize_titles_impl(wiki_url, user_agent, access_token, &titles, false)
        .await
        .map_err(|error| error.to_string())?;
    if !namespaces.is_empty() {
        pages.retain(|page| page.namespace.is_some_and(|id| namespaces.contains(&id)));
    }
    Ok(pages)
}

fn api_list_titles<'a>(response: &'a Value, module: &str, key: &str) -> Vec<&'a str> {
    let items = if module == "list" {
        response.pointer(&format!("/query/{key}"))
    } else {
        response.pointer(&format!("/query/pages/0/{key}"))
    };
    items
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("title").and_then(Value::as_str))
        .collect()
}

pub struct UserIdentity {
    pub central_id: String,
    pub username: String,
}

pub struct PageSnapshot {
    pub page_id: u64,
    pub title: String,
    pub namespace: i64,
    pub content_model: String,
    pub redirect: bool,
    pub protection: Vec<PageProtection>,
    pub editable: bool,
    pub revision_id: u64,
    pub revision_timestamp: String,
    pub server_timestamp: String,
    pub full_url: String,
    pub content: String,
}

pub struct PageProtection {
    pub kind: String,
    pub level: String,
    pub expiry: String,
}

pub struct ParsedPreview {
    pub html: String,
    pub title: String,
    pub module_styles: Vec<String>,
}

#[derive(Deserialize)]
struct ParseResponse {
    parse: ParseResult,
}

#[derive(Deserialize)]
struct ParseResult {
    title: String,
    text: ParseText,
    #[serde(default)]
    modulestyles: Vec<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ParseText {
    Modern(String),
    Legacy {
        #[serde(rename = "*")]
        html: String,
    },
}

pub async fn parse_preview(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
    title: &str,
    text: &str,
) -> Result<ParsedPreview, mwapi::Error> {
    let client = authenticated_client(wiki_url, user_agent, access_token).await?;
    let response: ParseResponse = client
        .post([
            ("action", "parse"),
            ("title", title),
            ("text", text),
            ("contentmodel", "wikitext"),
            ("prop", "text|modules|jsconfigvars"),
            ("preview", "1"),
            ("disableeditsection", "1"),
            ("useskin", "vector"),
            ("formatversion", "2"),
        ])
        .await?;
    Ok(ParsedPreview {
        html: match response.parse.text {
            ParseText::Modern(html) | ParseText::Legacy { html } => html,
        },
        title: response.parse.title,
        module_styles: response.parse.modulestyles,
    })
}

#[derive(Clone, Debug)]
pub struct NormalizedTitle {
    pub requested_title: String,
    pub title: String,
    pub page_id: Option<u64>,
    pub namespace: Option<i64>,
    pub redirect: bool,
    pub invalid_reason: Option<String>,
}

#[derive(Debug)]
pub enum PageLoadError {
    EmptyTitle,
    Missing,
    Invalid(String),
    MissingRevision,
    MissingContent,
    UnsupportedContentModel(String),
    Api(mwapi::Error),
}

impl fmt::Display for PageLoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let write_message = |formatter: &mut fmt::Formatter<'_>, key: &str, args: &[&str]| {
            formatter.write_str(&crate::localization::required_with_args(key, args))
        };
        match self {
            Self::EmptyTitle => write_message(formatter, "findsmith-api-page-title-required", &[]),
            Self::Missing => write_message(
                formatter,
                "findsmith-api-the-requested-page-does-not-exist",
                &[],
            ),
            Self::Invalid(reason) if !reason.is_empty() => write_message(
                formatter,
                "findsmith-api-page-title-invalid-reason",
                &[reason],
            ),
            Self::Invalid(_) => write_message(formatter, "findsmith-api-page-title-invalid", &[]),
            Self::MissingRevision => formatter.write_str("The page has no readable revision."),
            Self::MissingContent => formatter.write_str("The page content could not be loaded."),
            Self::UnsupportedContentModel(model) => {
                write_message(formatter, "findsmith-api-page-model-unsupported", &[model])
            }
            Self::Api(error) => write_message(
                formatter,
                "findsmith-api-mediawiki-request-error",
                &[&error.to_string()],
            ),
        }
    }
}

impl Error for PageLoadError {}

impl From<mwapi::Error> for PageLoadError {
    fn from(error: mwapi::Error) -> Self {
        Self::Api(error)
    }
}

#[derive(Deserialize)]
struct GlobalUserInfoResponse {
    query: GlobalUserInfoQuery,
}

#[derive(Deserialize)]
struct GlobalUserInfoQuery {
    globaluserinfo: GlobalUserInfo,
}

#[derive(Deserialize)]
struct GlobalUserInfo {
    id: u64,
    name: String,
}

#[derive(Deserialize)]
struct UserInfoResponse {
    query: UserInfoQuery,
}

#[derive(Deserialize)]
struct UserInfoQuery {
    userinfo: UserInfo,
}

#[derive(Deserialize)]
struct UserInfo {
    #[serde(default)]
    groups: Vec<String>,
    #[serde(default)]
    rights: Vec<String>,
    #[serde(default)]
    blockedby: Option<String>,
    #[serde(default)]
    messages: bool,
}

pub struct EditPermissions {
    pub can_read: bool,
    pub can_edit: bool,
    pub can_minor: bool,
    pub can_bot: bool,
    pub blocked: bool,
    pub new_messages: bool,
}

pub async fn edit_permissions(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
) -> Result<EditPermissions, mwapi::Error> {
    let client = authenticated_client(wiki_url, user_agent, access_token).await?;
    let response: UserInfoResponse = client
        .get([
            ("action", "query"),
            ("meta", "userinfo"),
            ("uiprop", "rights|groups|blockinfo|hasmsg"),
        ])
        .await?;
    let user = response.query.userinfo;
    Ok(EditPermissions {
        can_read: user.rights.iter().any(|right| right == "read"),
        can_edit: user.rights.iter().any(|right| right == "edit"),
        can_minor: user.rights.iter().any(|right| right == "minoredit"),
        can_bot: can_mark_bot_edit(&user),
        blocked: user.blockedby.is_some(),
        new_messages: user.messages,
    })
}

fn can_mark_bot_edit(user: &UserInfo) -> bool {
    user.groups
        .iter()
        .any(|group| matches!(group.as_str(), "bot" | "flood" | "flooder"))
        && user.rights.iter().any(|right| right == "bot")
}

/// Namespace that a structural rule's title defaults to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TitleNamespace {
    Template,
    Category,
}

impl TitleNamespace {
    fn id(self) -> i64 {
        match self {
            Self::Template => 10,
            Self::Category => 14,
        }
    }

    fn canonical_prefix(self) -> &'static str {
        match self {
            Self::Template => "Template",
            Self::Category => "Category",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum TitleError {
    Invalid,
    Request(String),
}

#[derive(Debug, Deserialize)]
struct TitleQueryResponse {
    #[serde(default)]
    query: Option<TitleQuery>,
}

#[derive(Debug, Default, Deserialize)]
struct TitleQuery {
    #[serde(default)]
    normalized: Vec<TitleRename>,
    #[serde(default)]
    pages: Vec<TitlePage>,
}

#[derive(Debug, Deserialize)]
struct TitleRename {
    from: String,
    to: String,
}

#[derive(Debug, Deserialize)]
struct TitlePage {
    #[serde(default)]
    title: String,
    #[serde(default)]
    ns: i64,
    #[serde(default)]
    invalid: bool,
}

const MAX_CACHED_TITLES: usize = 10_000;

type TitleCache = HashMap<(String, TitleNamespace, String), String>;

fn title_cache() -> &'static Mutex<TitleCache> {
    static TITLES: OnceLock<Mutex<TitleCache>> = OnceLock::new();
    TITLES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Normalizes a title the way the wiki does (localized namespace names and
/// aliases, first-letter case, underscores), as MediaWiki resolves a
/// transclusion or category link: a title without a namespace prefix is placed
/// in `namespace`, and a leading colon selects the main namespace.
pub async fn normalize_in_namespace(
    wiki_url: &str,
    user_agent: &str,
    input: &str,
    namespace: TitleNamespace,
) -> Result<String, TitleError> {
    let input = input.trim();
    let key = (wiki_url.to_owned(), namespace, input.to_owned());
    if let Some(title) = title_cache()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .get(&key)
    {
        return Ok(title.clone());
    }
    let explicit = input.strip_prefix(':').unwrap_or(input).to_owned();
    let prefixed = format!("{}:{explicit}", namespace.canonical_prefix());
    let client = client_builder(wiki_url, user_agent)
        .build()
        .await
        .map_err(|error| TitleError::Request(error.to_string()))?;
    let titles = format!("{explicit}|{prefixed}");
    let response: TitleQueryResponse = client
        .get([
            ("action", "query"),
            ("titles", titles.as_str()),
            ("formatversion", "2"),
        ])
        .await
        .map_err(|error| TitleError::Request(error.to_string()))?;
    let title = resolve_namespaced_title(
        &response.query.unwrap_or_default(),
        &explicit,
        &prefixed,
        namespace,
        input.starts_with(':'),
    )?;
    let mut cache = title_cache()
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    if cache.len() >= MAX_CACHED_TITLES {
        cache.clear();
    }
    cache.insert(key, title.clone());
    Ok(title)
}

fn resolve_namespaced_title(
    query: &TitleQuery,
    explicit: &str,
    prefixed: &str,
    namespace: TitleNamespace,
    main_namespace: bool,
) -> Result<String, TitleError> {
    let page = |requested: &str| {
        let title = query
            .normalized
            .iter()
            .find(|rename| rename.from == requested)
            .map_or(requested, |rename| rename.to.as_str());
        query.pages.iter().find(|page| page.title == title)
    };
    let as_written = page(explicit);
    // A prefix that names another namespace is kept, as in `{{Project:Example}}`.
    let chosen = match as_written {
        Some(page) if main_namespace || page.ns != 0 => Some(page),
        _ => page(prefixed).filter(|page| page.ns == namespace.id()),
    };
    match chosen {
        Some(page) if !page.invalid && !page.title.is_empty() => Ok(page.title.clone()),
        _ => Err(TitleError::Invalid),
    }
}

fn edit_clients() -> &'static Mutex<HashMap<(String, String), mwapi::Client>> {
    static CLIENTS: OnceLock<Mutex<HashMap<(String, String), mwapi::Client>>> = OnceLock::new();
    CLIENTS.get_or_init(|| Mutex::new(HashMap::new()))
}

#[allow(clippy::too_many_arguments)]
pub async fn edit_existing_page(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
    username: &str,
    title: &str,
    text: &str,
    revision_id: u64,
    revision_timestamp: &str,
    start_timestamp: &str,
    summary: &str,
    minor: bool,
    bot: bool,
) -> Result<u64, mwapi::Error> {
    // Cloned clients share mwapi's CSRF token cache. Keep the cache bounded and server-side.
    let key = (wiki_url.to_owned(), access_token.to_owned());
    let cached = edit_clients()
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .get(&key)
        .cloned();
    let client = if let Some(client) = cached {
        client
    } else {
        // Edits are never retried automatically: a retry could save the same text twice.
        let client = client_builder(wiki_url, user_agent)
            .set_oauth2_token(access_token)
            .set_assert(mwapi::Assert::User)
            .set_retry_limit(0)
            .build()
            .await?;
        let mut clients = edit_clients()
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if clients.len() >= 128 {
            clients.clear();
        }
        clients.insert(key, client.clone());
        client
    };
    let mut params = vec![
        ("action".to_owned(), "edit".to_owned()),
        ("title".to_owned(), title.to_owned()),
        ("text".to_owned(), text.to_owned()),
        ("summary".to_owned(), summary.to_owned()),
        ("assertuser".to_owned(), username.to_owned()),
        ("baserevid".to_owned(), revision_id.to_string()),
        ("basetimestamp".to_owned(), revision_timestamp.to_owned()),
        ("starttimestamp".to_owned(), start_timestamp.to_owned()),
        ("nocreate".to_owned(), "1".to_owned()),
    ];
    if minor {
        params.push(("minor".to_owned(), "1".to_owned()));
    }
    if bot {
        params.push(("bot".to_owned(), "1".to_owned()));
    }
    let response: Value = client.post_with_token("csrf", params).await?;
    if response.pointer("/edit/result").and_then(Value::as_str) != Some("Success") {
        let code = if response.pointer("/edit/captcha").is_some() {
            "captcha"
        } else if response.pointer("/edit/spamblacklist").is_some() {
            "spamdetected"
        } else if response.pointer("/edit/abusefilter").is_some() {
            "abusefilter-warning"
        } else {
            "edit-failed"
        };
        return Err(mwapi::Error::ApiError(mwapi::ApiError {
            code: code.to_owned(),
            text: "MediaWiki did not save the edit.".to_owned(),
            data: None,
        }));
    }
    response
        .pointer("/edit/newrevid")
        .and_then(Value::as_u64)
        .ok_or_else(|| {
            mwapi::Error::Unknown("MediaWiki did not return the new revision ID.".to_owned())
        })
}

pub struct RecentRevision {
    pub revision_id: u64,
    pub user: String,
    pub comment: String,
    /// Hex SHA-1 of the revision content; empty when the wiki hides it.
    pub sha1: String,
}

/// Newest-first revisions after a base revision. `complete` is true only when
/// every revision back to the base was listed.
pub struct RevisionHistory {
    pub revisions: Vec<RecentRevision>,
    pub complete: bool,
}

/// Upper bound on history requests, so a busy page cannot keep a check running.
const MAX_HISTORY_REQUESTS: usize = 10;

#[derive(Deserialize)]
struct RecentRevisionsResponse {
    #[serde(default)]
    query: Option<RecentRevisionsQuery>,
    #[serde(default, rename = "continue")]
    continuation: Option<HashMap<String, Value>>,
}

#[derive(Deserialize)]
struct RecentRevisionsQuery {
    pages: Vec<RecentRevisionsPage>,
}

#[derive(Deserialize)]
struct RecentRevisionsPage {
    #[serde(default)]
    revisions: Vec<ApiRecentRevision>,
}

#[derive(Deserialize)]
struct ApiRecentRevision {
    revid: u64,
    #[serde(default)]
    user: String,
    #[serde(default)]
    comment: String,
    #[serde(default)]
    sha1: String,
}

/// Lists revision metadata newer than `base_revision`, newest first, to find
/// out whether an interrupted edit request reached the wiki. Page text is not
/// requested. Without a base revision only the latest revision is listed and
/// the history is never complete.
pub async fn revisions_since(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
    title: &str,
    base_revision: Option<u64>,
) -> Result<RevisionHistory, mwapi::Error> {
    let client = authenticated_client(wiki_url, user_agent, access_token).await?;
    let mut params: Vec<(String, String)> = [
        ("action", "query"),
        ("prop", "revisions"),
        ("rvprop", "ids|user|comment|sha1"),
        ("titles", title),
        ("formatversion", "2"),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value.to_owned()))
    .collect();
    match base_revision {
        Some(base) => {
            params.push(("rvlimit".to_owned(), "max".to_owned()));
            params.push(("rvendid".to_owned(), base.to_string()));
        }
        None => params.push(("rvlimit".to_owned(), "1".to_owned())),
    }
    let mut revisions = Vec::new();
    for _ in 0..MAX_HISTORY_REQUESTS {
        let response: RecentRevisionsResponse = client.get(params.clone()).await?;
        revisions.extend(
            response
                .query
                .into_iter()
                .flat_map(|query| query.pages)
                .flat_map(|page| page.revisions)
                .filter(|revision| base_revision.is_none_or(|base| revision.revid > base))
                .map(|revision| RecentRevision {
                    revision_id: revision.revid,
                    user: revision.user,
                    comment: revision.comment,
                    sha1: revision.sha1,
                }),
        );
        let Some(next) = response.continuation else {
            return Ok(RevisionHistory {
                revisions,
                complete: base_revision.is_some(),
            });
        };
        if base_revision.is_none() {
            break;
        }
        params.retain(|(key, _)| key != "continue" && !key.ends_with("continue"));
        for (key, value) in next {
            if let Some(value) = value.as_str() {
                params.push((key, value.to_owned()));
            }
        }
    }
    Ok(RevisionHistory {
        revisions,
        complete: false,
    })
}

/// Number of revisions shown in the History tab.
pub const PAGE_HISTORY_LIMIT: usize = 50;

/// One revision in a page's history. Hidden users and summaries are `None`.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct HistoryRevision {
    pub revision_id: u64,
    pub timestamp: String,
    pub user: Option<String>,
    pub comment: Option<String>,
    pub minor: bool,
    pub size: u64,
    /// Change in bytes from the previous revision; `None` for the oldest one listed
    /// when older revisions exist.
    pub size_change: Option<i64>,
}

#[derive(Deserialize)]
struct PageHistoryResponse {
    #[serde(default)]
    query: Option<PageHistoryQuery>,
}

#[derive(Deserialize)]
struct PageHistoryQuery {
    pages: Vec<PageHistoryPage>,
}

#[derive(Deserialize)]
struct PageHistoryPage {
    #[serde(default)]
    revisions: Vec<ApiHistoryRevision>,
}

#[derive(Deserialize)]
struct ApiHistoryRevision {
    revid: u64,
    #[serde(default)]
    parentid: u64,
    #[serde(default)]
    timestamp: String,
    #[serde(default)]
    user: Option<String>,
    #[serde(default)]
    userhidden: bool,
    #[serde(default)]
    comment: Option<String>,
    #[serde(default)]
    commenthidden: bool,
    #[serde(default)]
    minor: bool,
    #[serde(default)]
    size: u64,
}

/// Lists the newest [`PAGE_HISTORY_LIMIT`] revisions of a page, newest first.
/// Only metadata is requested, never page text.
pub async fn page_history(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
    title: &str,
) -> Result<Vec<HistoryRevision>, mwapi::Error> {
    let client = authenticated_client(wiki_url, user_agent, access_token).await?;
    // One extra revision gives the size change of the oldest one shown.
    let limit = (PAGE_HISTORY_LIMIT + 1).to_string();
    let response: PageHistoryResponse = client
        .get([
            ("action", "query"),
            ("prop", "revisions"),
            ("rvprop", "ids|timestamp|user|comment|flags|size"),
            ("rvlimit", limit.as_str()),
            ("titles", title),
            ("formatversion", "2"),
        ])
        .await?;
    Ok(history_revisions(
        response
            .query
            .into_iter()
            .flat_map(|query| query.pages)
            .flat_map(|page| page.revisions)
            .collect(),
    ))
}

fn history_revisions(revisions: Vec<ApiHistoryRevision>) -> Vec<HistoryRevision> {
    let sizes: Vec<u64> = revisions.iter().map(|revision| revision.size).collect();
    revisions
        .into_iter()
        .enumerate()
        .take(PAGE_HISTORY_LIMIT)
        .map(|(index, revision)| {
            let previous = sizes.get(index + 1).copied();
            // The page's first revision has no parent and starts from zero bytes.
            let previous = previous.or((revision.parentid == 0).then_some(0));
            HistoryRevision {
                revision_id: revision.revid,
                timestamp: revision.timestamp,
                user: revision.user.filter(|_| !revision.userhidden),
                comment: revision.comment.filter(|_| !revision.commenthidden),
                minor: revision.minor,
                size: revision.size,
                size_change: previous.map(|previous| revision.size as i64 - previous as i64),
            }
        })
        .collect()
}

/// Number of linking pages shown in the What links here tab.
pub const BACKLINKS_LIMIT: usize = 100;

/// A page that links to the current page.
#[derive(Debug, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct Backlink {
    pub title: String,
    #[serde(rename(deserialize = "ns"))]
    pub namespace: i32,
    #[serde(default)]
    pub redirect: bool,
}

/// The first linking pages, and whether there are more.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct Backlinks {
    pub pages: Vec<Backlink>,
    pub more: bool,
}

#[derive(Deserialize)]
struct BacklinksResponse {
    #[serde(default)]
    query: Option<BacklinksQuery>,
    #[serde(default, rename = "continue")]
    continuation: Option<Value>,
}

#[derive(Deserialize)]
struct BacklinksQuery {
    #[serde(default)]
    backlinks: Vec<Backlink>,
}

/// Lists the first [`BACKLINKS_LIMIT`] pages in any namespace that link to a page,
/// including redirects to it, like Special:WhatLinksHere.
pub async fn page_backlinks(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
    title: &str,
) -> Result<Backlinks, mwapi::Error> {
    let client = authenticated_client(wiki_url, user_agent, access_token).await?;
    let limit = BACKLINKS_LIMIT.to_string();
    let response: BacklinksResponse = client
        .get([
            ("action", "query"),
            ("list", "backlinks"),
            ("bltitle", title),
            ("bllimit", limit.as_str()),
            ("formatversion", "2"),
        ])
        .await?;
    Ok(Backlinks {
        pages: response
            .query
            .map(|query| query.backlinks)
            .unwrap_or_default(),
        more: response.continuation.is_some(),
    })
}

/// Number of log entries shown in the Logs tab.
pub const PAGE_LOGS_LIMIT: usize = 50;

/// One log entry about a page. Hidden users, summaries, and targets are `None`.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct LogEntry {
    pub log_id: u64,
    pub timestamp: String,
    /// Log type, such as `move` or `protect`.
    pub log_type: String,
    /// The wiki's name for the log in the interface language, such as "Move log".
    pub log_name: String,
    /// Log action, such as `move_redir`.
    pub action: Option<String>,
    pub user: Option<String>,
    pub comment: Option<String>,
    /// The new title of a move.
    pub target_title: Option<String>,
}

/// The newest log entries about a page, and whether there are more.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub struct PageLogs {
    pub entries: Vec<LogEntry>,
    pub more: bool,
}

#[derive(Deserialize)]
struct LogEventsResponse {
    #[serde(default)]
    query: Option<LogEventsQuery>,
    #[serde(default, rename = "continue")]
    continuation: Option<Value>,
}

#[derive(Deserialize)]
struct LogEventsQuery {
    #[serde(default)]
    logevents: Vec<ApiLogEvent>,
}

#[derive(Deserialize)]
struct ApiLogEvent {
    #[serde(default)]
    logid: u64,
    #[serde(default)]
    timestamp: String,
    #[serde(default, rename = "type")]
    log_type: String,
    #[serde(default)]
    action: Option<String>,
    #[serde(default)]
    actionhidden: bool,
    #[serde(default)]
    user: Option<String>,
    #[serde(default)]
    userhidden: bool,
    #[serde(default)]
    comment: Option<String>,
    #[serde(default)]
    commenthidden: bool,
    #[serde(default)]
    params: Option<Value>,
}

#[derive(Deserialize)]
struct AllMessagesResponse {
    #[serde(default)]
    query: Option<AllMessagesQuery>,
}

#[derive(Deserialize)]
struct AllMessagesQuery {
    #[serde(default)]
    allmessages: Vec<AllMessage>,
}

#[derive(Deserialize)]
struct AllMessage {
    name: String,
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    missing: bool,
}

/// Lists the newest [`PAGE_LOGS_LIMIT`] log entries about a page, like
/// Special:Log with the page filled in. Log names come from the wiki's own
/// `log-name-*` messages in `language`.
pub async fn page_logs(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
    title: &str,
    language: &str,
) -> Result<PageLogs, mwapi::Error> {
    let client = authenticated_client(wiki_url, user_agent, access_token).await?;
    let limit = PAGE_LOGS_LIMIT.to_string();
    let response: LogEventsResponse = client
        .get([
            ("action", "query"),
            ("list", "logevents"),
            ("letitle", title),
            ("leprop", "ids|type|user|timestamp|comment|details"),
            ("lelimit", limit.as_str()),
            ("formatversion", "2"),
        ])
        .await?;
    let more = response.continuation.is_some();
    let events = response
        .query
        .map(|query| query.logevents)
        .unwrap_or_default();
    let mut types: Vec<&str> = events.iter().map(|event| event.log_type.as_str()).collect();
    types.sort_unstable();
    types.dedup();
    let mut names = HashMap::new();
    if !types.is_empty() {
        let keys = types
            .iter()
            .map(|log_type| format!("log-name-{log_type}"))
            .collect::<Vec<_>>()
            .join("|");
        // Log names are only labels, so a failure falls back to the log types.
        let messages: Result<AllMessagesResponse, _> = client
            .get([
                ("action", "query"),
                ("meta", "allmessages"),
                ("ammessages", keys.as_str()),
                ("amlang", language),
                ("formatversion", "2"),
            ])
            .await;
        if let Ok(messages) = messages {
            names = log_names(messages);
        }
    }
    Ok(PageLogs {
        entries: events
            .into_iter()
            .map(|event| log_entry(event, &names))
            .collect(),
        more,
    })
}

fn log_names(response: AllMessagesResponse) -> HashMap<String, String> {
    response
        .query
        .into_iter()
        .flat_map(|query| query.allmessages)
        .filter(|message| !message.missing)
        .filter_map(|message| {
            let log_type = message.name.strip_prefix("log-name-")?.to_owned();
            Some((log_type, message.content?))
        })
        .collect()
}

fn log_entry(event: ApiLogEvent, names: &HashMap<String, String>) -> LogEntry {
    let target_title = event
        .params
        .as_ref()
        .and_then(|params| params.get("target_title"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|_| !event.actionhidden);
    LogEntry {
        log_id: event.logid,
        timestamp: event.timestamp,
        log_name: names
            .get(&event.log_type)
            .cloned()
            .unwrap_or_else(|| event.log_type.clone()),
        log_type: event.log_type,
        action: event.action,
        user: event.user.filter(|_| !event.userhidden),
        comment: event.comment.filter(|_| !event.commenthidden),
        target_title,
    }
}

#[derive(Deserialize)]
struct PageResponse {
    curtimestamp: String,
    query: PageQuery,
}

#[derive(Deserialize)]
struct NormalizeResponse {
    query: NormalizeQuery,
}

#[derive(Deserialize)]
struct NormalizeQuery {
    #[serde(default)]
    normalized: Vec<TitleMapping>,
    #[serde(default)]
    redirects: Vec<TitleMapping>,
    pages: Vec<NormalizePage>,
}

#[derive(Deserialize)]
struct TitleMapping {
    from: String,
    to: String,
}

#[derive(Deserialize)]
struct NormalizePage {
    #[serde(default)]
    pageid: u64,
    #[serde(default)]
    ns: i64,
    title: String,
    #[serde(default)]
    missing: bool,
    #[serde(default)]
    redirect: bool,
    #[serde(default)]
    invalid: bool,
    #[serde(default)]
    invalidreason: String,
}

#[derive(Deserialize)]
struct PageQuery {
    pages: Vec<ApiPage>,
}

#[derive(Deserialize)]
struct ApiPage {
    #[serde(default)]
    pageid: u64,
    #[serde(default)]
    ns: i64,
    title: String,
    #[serde(default)]
    contentmodel: String,
    #[serde(default)]
    fullurl: String,
    #[serde(default)]
    redirect: bool,
    #[serde(default)]
    missing: bool,
    #[serde(default)]
    invalid: bool,
    #[serde(default)]
    invalidreason: String,
    #[serde(default)]
    protection: Vec<ApiProtection>,
    #[serde(default)]
    actions: ApiActions,
    #[serde(default)]
    revisions: Vec<ApiRevision>,
}

#[derive(Default, Deserialize)]
struct ApiActions {
    #[serde(default)]
    edit: bool,
}

#[derive(Deserialize)]
struct ApiProtection {
    #[serde(rename = "type")]
    kind: String,
    level: String,
    expiry: String,
}

#[derive(Deserialize)]
struct ApiRevision {
    revid: u64,
    timestamp: String,
    slots: ApiSlots,
}

#[derive(Deserialize)]
struct ApiSlots {
    main: ApiSlot,
}

#[derive(Deserialize)]
struct ApiSlot {
    contentmodel: String,
    #[serde(rename = "content", alias = "*")]
    content: Option<String>,
}

pub async fn owner_identity(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
) -> AppResult<UserIdentity> {
    let client = authenticated_client(wiki_url, user_agent, access_token).await?;
    let response: GlobalUserInfoResponse = client
        .get([("action", "query"), ("meta", "globaluserinfo")])
        .await?;
    let user = response.query.globaluserinfo;
    if user.id == 0 || user.name.trim().is_empty() {
        return Err("OWNER_ACCESS_TOKEN returned an invalid global user".into());
    }

    Ok(UserIdentity {
        central_id: user.id.to_string(),
        username: user.name,
    })
}

pub async fn load_page(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
    title: &str,
) -> Result<PageSnapshot, PageLoadError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(PageLoadError::EmptyTitle);
    }
    let client = authenticated_client(wiki_url, user_agent, access_token).await?;
    let response: PageResponse = client
        .get([
            ("action", "query"),
            ("prop", "info|revisions"),
            ("inprop", "protection|url"),
            ("intestactions", "edit"),
            ("rvprop", "ids|timestamp|content|contentmodel"),
            ("rvslots", "main"),
            ("titles", title),
            ("curtimestamp", "1"),
            ("formatversion", "2"),
        ])
        .await?;
    let page = response
        .query
        .pages
        .into_iter()
        .next()
        .ok_or(PageLoadError::Missing)?;
    if page.invalid {
        return Err(PageLoadError::Invalid(page.invalidreason));
    }
    if page.missing {
        return Err(PageLoadError::Missing);
    }
    let revision = page
        .revisions
        .into_iter()
        .next()
        .ok_or(PageLoadError::MissingRevision)?;
    let content_model = if revision.slots.main.contentmodel.is_empty() {
        page.contentmodel
    } else {
        revision.slots.main.contentmodel
    };
    if content_model != "wikitext" {
        return Err(PageLoadError::UnsupportedContentModel(content_model));
    }
    let content = revision
        .slots
        .main
        .content
        .ok_or(PageLoadError::MissingContent)?;

    Ok(PageSnapshot {
        page_id: page.pageid,
        title: page.title,
        namespace: page.ns,
        content_model,
        redirect: page.redirect,
        protection: page
            .protection
            .into_iter()
            .map(|protection| PageProtection {
                kind: protection.kind,
                level: protection.level,
                expiry: protection.expiry,
            })
            .collect(),
        editable: page.actions.edit,
        revision_id: revision.revid,
        revision_timestamp: revision.timestamp,
        server_timestamp: response.curtimestamp,
        full_url: page.fullurl,
        content,
    })
}

pub async fn normalize_titles(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
    titles: &[String],
) -> Result<Vec<NormalizedTitle>, mwapi::Error> {
    normalize_titles_impl(wiki_url, user_agent, access_token, titles, true).await
}

async fn normalize_titles_impl(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
    titles: &[String],
    follow_redirects: bool,
) -> Result<Vec<NormalizedTitle>, mwapi::Error> {
    const BATCH_SIZE: usize = 50;
    let client = authenticated_client(wiki_url, user_agent, access_token).await?;
    let mut output = Vec::with_capacity(titles.len());

    for batch in titles.chunks(BATCH_SIZE) {
        let mut params = vec![("action", "query"), ("titles", ""), ("formatversion", "2")];
        let joined = batch.join("|");
        params[1].1 = &joined;
        if follow_redirects {
            params.push(("redirects", "1"));
        }
        let response: NormalizeResponse = client.get(params).await?;
        output.extend(resolve_normalized_batch(batch, response.query));
    }
    Ok(output)
}

pub async fn page_list(
    bot: &Bot,
    kind: PageListKind,
    value: &str,
    namespaces: &[i64],
    limit: usize,
) -> Result<Vec<NormalizedTitle>, mwbot::Error> {
    let namespaces: Vec<u32> = namespaces
        .iter()
        .filter_map(|namespace| u32::try_from(*namespace).ok())
        .collect();
    let mut pages = match kind {
        PageListKind::CategoryMembers => {
            let generator = CategoryMembers::new(value.to_owned());
            if namespaces.is_empty() {
                generator.generate(bot)
            } else {
                generator.namespace(namespaces).generate(bot)
            }
        }
        PageListKind::Backlinks => {
            let generator = LinksHere::new(vec![value.to_owned()]);
            if namespaces.is_empty() {
                generator.generate(bot)
            } else {
                generator.namespaces(namespaces).generate(bot)
            }
        }
        PageListKind::Transclusions => {
            let generator = EmbeddedIn::new(value.to_owned());
            if namespaces.is_empty() {
                generator.generate(bot)
            } else {
                generator.namespace(namespaces).generate(bot)
            }
        }
        PageListKind::Search => {
            let generator = Search::new(value.to_owned());
            if namespaces.is_empty() {
                generator.generate(bot)
            } else {
                generator.namespace(namespaces).generate(bot)
            }
        }
    };
    let mut output = Vec::new();
    while output.len() < limit
        && let Some(page) = pages.next().await
    {
        let page = page?;
        let title = page.title().to_owned();
        output.push(NormalizedTitle {
            requested_title: title.clone(),
            title,
            page_id: page.id().await?.map(u64::from),
            namespace: Some(i64::from(page.namespace())),
            redirect: page.is_redirect().await?,
            invalid_reason: None,
        });
    }
    Ok(output)
}

pub async fn page_list_bot(
    wiki_url: &str,
    username: &str,
    access_token: &str,
    user_agent: &str,
) -> Result<Bot, mwbot::ConfigError> {
    let script_path = wiki_url.strip_suffix("api.php").unwrap_or(wiki_url);
    Bot::builder(script_path.to_owned())
        .set_oauth2_token(username.to_owned(), access_token.to_owned())
        .set_user_agent(user_agent.to_owned())
        .set_mark_as_bot(false)
        .set_respect_nobots(true)
        .build()
        .await
}

pub async fn user_groups(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
) -> Result<Vec<String>, mwapi::Error> {
    let client = authenticated_client(wiki_url, user_agent, access_token).await?;
    let response: UserInfoResponse = client
        .get([
            ("action", "query"),
            ("meta", "userinfo"),
            ("uiprop", "groups"),
        ])
        .await?;
    Ok(response.query.userinfo.groups)
}

fn resolve_normalized_batch(batch: &[String], query: NormalizeQuery) -> Vec<NormalizedTitle> {
    let normalized: HashMap<_, _> = query
        .normalized
        .into_iter()
        .map(|mapping| (mapping.from, mapping.to))
        .collect();
    let redirects: HashMap<_, _> = query
        .redirects
        .into_iter()
        .map(|mapping| (mapping.from, mapping.to))
        .collect();
    let pages: HashMap<_, _> = query
        .pages
        .into_iter()
        .map(|page| (page.title.clone(), page))
        .collect();

    batch
        .iter()
        .map(|requested| {
            let normalized_title = normalized
                .get(requested)
                .cloned()
                .unwrap_or_else(|| requested.clone());
            let title = redirects
                .get(&normalized_title)
                .cloned()
                .unwrap_or_else(|| normalized_title.clone());
            let redirected = title != normalized_title;
            let page = pages.get(&title).or_else(|| pages.get(&normalized_title));
            match page {
                Some(page) => NormalizedTitle {
                    requested_title: requested.clone(),
                    title: page.title.clone(),
                    page_id: (!page.missing && !page.invalid).then_some(page.pageid),
                    namespace: (!page.invalid).then_some(page.ns),
                    redirect: redirected || page.redirect,
                    invalid_reason: page.invalid.then(|| {
                        if page.invalidreason.is_empty() {
                            "findsmith-api-page-title-invalid".to_owned()
                        } else {
                            page.invalidreason.clone()
                        }
                    }),
                },
                None => NormalizedTitle {
                    requested_title: requested.clone(),
                    title,
                    page_id: None,
                    namespace: None,
                    redirect: redirected,
                    invalid_reason: Some("MediaWiki did not return this title.".to_owned()),
                },
            }
        })
        .collect()
}

const MAXLAG_SECONDS: u32 = 5;
const READ_RETRY_LIMIT: u32 = 3;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

pub fn client_builder(wiki_url: &str, user_agent: &str) -> mwapi::Builder {
    mwapi::Client::builder(wiki_url)
        .set_user_agent(user_agent)
        .set_maxlag(MAXLAG_SECONDS)
        .set_retry_limit(READ_RETRY_LIMIT)
        .set_http_client(|| {
            reqwest::Client::builder()
                .connect_timeout(CONNECT_TIMEOUT)
                .timeout(REQUEST_TIMEOUT)
        })
}

async fn authenticated_client(
    wiki_url: &str,
    user_agent: &str,
    access_token: &str,
) -> Result<mwapi::Client, mwapi::Error> {
    client_builder(wiki_url, user_agent)
        .set_oauth2_token(access_token)
        .set_assert(mwapi::Assert::User)
        .build()
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title_query(value: serde_json::Value) -> TitleQuery {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn log_entries_use_wiki_log_names_and_hide_suppressed_fields() {
        let response: LogEventsResponse = serde_json::from_value(serde_json::json!({
            "continue": {"lecontinue": "20261101000000|7", "continue": "-||"},
            "query": {"logevents": [
                {"logid": 9, "type": "move", "action": "move", "user": "A", "timestamp": "2026-11-03T00:00:00Z", "comment": "rename", "params": {"target_ns": 0, "target_title": "Kyiv"}},
                {"logid": 8, "type": "protect", "action": "protect", "userhidden": true, "commenthidden": true, "timestamp": "2026-11-02T00:00:00Z"},
                {"logid": 7, "type": "move", "action": "move_redir", "actionhidden": true, "user": "B", "timestamp": "2026-11-01T00:00:00Z", "comment": "", "params": {"target_title": "Secret"}}
            ]}
        }))
        .unwrap();
        assert!(response.continuation.is_some());
        let messages: AllMessagesResponse = serde_json::from_value(serde_json::json!({
            "query": {"allmessages": [
                {"name": "log-name-move", "content": "Журнал перейменувань"},
                {"name": "log-name-protect", "missing": true}
            ]}
        }))
        .unwrap();
        let names = log_names(messages);
        let entries: Vec<LogEntry> = response
            .query
            .unwrap()
            .logevents
            .into_iter()
            .map(|event| log_entry(event, &names))
            .collect();
        assert_eq!(entries[0].log_name, "Журнал перейменувань");
        assert_eq!(entries[0].target_title.as_deref(), Some("Kyiv"));
        assert_eq!(entries[1].log_name, "protect");
        assert_eq!(entries[1].user, None);
        assert_eq!(entries[1].comment, None);
        assert_eq!(entries[2].action.as_deref(), Some("move_redir"));
        assert_eq!(entries[2].target_title, None);
    }

    #[test]
    fn backlinks_read_namespaces_redirects_and_continuation() {
        let response: BacklinksResponse = serde_json::from_value(serde_json::json!({
            "continue": {"blcontinue": "0|12", "continue": "-||"},
            "query": {"backlinks": [
                {"pageid": 1, "ns": 0, "title": "Kyiv"},
                {"pageid": 2, "ns": 0, "title": "Kiev", "redirect": true},
                {"pageid": 3, "ns": 10, "title": "Template:Cities"}
            ]}
        }))
        .unwrap();
        assert!(response.continuation.is_some());
        let pages = response.query.unwrap().backlinks;
        assert_eq!(
            pages[1],
            Backlink {
                title: "Kiev".to_owned(),
                namespace: 0,
                redirect: true
            }
        );
        assert_eq!(pages[2].namespace, 10);
        assert!(!pages[0].redirect);
    }

    #[test]
    fn history_lists_size_changes_and_hides_suppressed_fields() {
        let page: PageHistoryPage = serde_json::from_value(serde_json::json!({"revisions": [
            {"revid": 3, "parentid": 2, "timestamp": "2026-11-03T00:00:00Z", "user": "B", "comment": "fix", "minor": true, "size": 90},
            {"revid": 2, "parentid": 1, "timestamp": "2026-11-02T00:00:00Z", "userhidden": true, "commenthidden": true, "size": 100},
            {"revid": 1, "parentid": 0, "timestamp": "2026-11-01T00:00:00Z", "user": "A", "comment": "new", "size": 40}
        ]}))
        .unwrap();
        let history = history_revisions(page.revisions);
        assert_eq!(
            history
                .iter()
                .map(|revision| revision.size_change)
                .collect::<Vec<_>>(),
            [Some(-10), Some(60), Some(40)]
        );
        assert!(history[0].minor);
        assert_eq!(history[1].user, None);
        assert_eq!(history[1].comment, None);
        assert_eq!(history[2].user.as_deref(), Some("A"));

        let long: Vec<ApiHistoryRevision> = (0..=PAGE_HISTORY_LIMIT as u64)
            .rev()
            .map(|revid| ApiHistoryRevision {
                revid: revid + 1,
                parentid: revid,
                timestamp: String::new(),
                user: None,
                userhidden: false,
                comment: None,
                commenthidden: false,
                minor: false,
                size: revid,
            })
            .collect();
        let history = history_revisions(long);
        assert_eq!(history.len(), PAGE_HISTORY_LIMIT);
        assert_eq!(history.last().unwrap().size_change, Some(1));
    }

    #[test]
    fn titles_resolve_in_the_default_namespace_with_wiki_normalization() {
        // ukwiki: "Template:" is an alias of "Шаблон:", and only the first letter is case-insensitive.
        let query = title_query(serde_json::json!({
            "normalized": [
                {"from": "infobox_FOO", "to": "Infobox FOO"},
                {"from": "Template:infobox_FOO", "to": "Шаблон:Infobox FOO"}
            ],
            "pages": [
                {"title": "Infobox FOO", "ns": 0, "missing": true},
                {"title": "Шаблон:Infobox FOO", "ns": 10}
            ]
        }));
        assert_eq!(
            resolve_namespaced_title(
                &query,
                "infobox_FOO",
                "Template:infobox_FOO",
                TitleNamespace::Template,
                false
            ),
            Ok("Шаблон:Infobox FOO".to_owned())
        );
        let explicit = title_query(serde_json::json!({
            "normalized": [{"from": "Template:Шаблон:Foo", "to": "Шаблон:Шаблон:Foo"}],
            "pages": [
                {"title": "Шаблон:Foo", "ns": 10},
                {"title": "Шаблон:Шаблон:Foo", "ns": 10, "missing": true}
            ]
        }));
        assert_eq!(
            resolve_namespaced_title(
                &explicit,
                "Шаблон:Foo",
                "Template:Шаблон:Foo",
                TitleNamespace::Template,
                false
            ),
            Ok("Шаблон:Foo".to_owned())
        );
    }

    #[test]
    fn other_namespaces_and_leading_colons_are_kept() {
        let query = title_query(serde_json::json!({
            "pages": [
                {"title": "Wikipedia:Sandbox", "ns": 4},
                {"title": "Template:Wikipedia:Sandbox", "ns": 10}
            ]
        }));
        assert_eq!(
            resolve_namespaced_title(
                &query,
                "Wikipedia:Sandbox",
                "Template:Wikipedia:Sandbox",
                TitleNamespace::Template,
                false
            ),
            Ok("Wikipedia:Sandbox".to_owned())
        );
        let main = title_query(serde_json::json!({
            "pages": [
                {"title": "Foo", "ns": 0},
                {"title": "Template:Foo", "ns": 10}
            ]
        }));
        assert_eq!(
            resolve_namespaced_title(&main, "Foo", "Template:Foo", TitleNamespace::Template, true),
            Ok("Foo".to_owned())
        );
        let invalid = title_query(serde_json::json!({
            "pages": [
                {"title": "Foo<", "invalid": true},
                {"title": "Category:Foo<", "invalid": true}
            ]
        }));
        assert_eq!(
            resolve_namespaced_title(
                &invalid,
                "Foo<",
                "Category:Foo<",
                TitleNamespace::Category,
                false
            ),
            Err(TitleError::Invalid)
        );
    }

    #[test]
    fn bot_edit_requires_bot_or_flood_group_and_right() {
        let user: UserInfo = serde_json::from_value(serde_json::json!({
            "groups": ["user", "bot"], "rights": ["edit", "bot"]
        }))
        .unwrap();
        assert!(can_mark_bot_edit(&user));
        for group in ["flood", "flooder"] {
            let flood_user: UserInfo = serde_json::from_value(serde_json::json!({
                "groups": ["user", group], "rights": ["edit", "bot"]
            }))
            .unwrap();
            assert!(can_mark_bot_edit(&flood_user));
        }
        let right_only: UserInfo = serde_json::from_value(serde_json::json!({
            "groups": ["user"], "rights": ["edit", "bot"]
        }))
        .unwrap();
        assert!(!can_mark_bot_edit(&right_only));
        let group_only: UserInfo = serde_json::from_value(serde_json::json!({
            "groups": ["user", "bot"], "rights": ["edit"]
        }))
        .unwrap();
        assert!(!can_mark_bot_edit(&group_only));
        let flood_without_right: UserInfo = serde_json::from_value(serde_json::json!({
            "groups": ["user", "flood"], "rights": ["edit"]
        }))
        .unwrap();
        assert!(!can_mark_bot_edit(&flood_without_right));
    }

    #[test]
    fn additional_source_shapes_read_titles() {
        let watchlist =
            serde_json::json!({"query": {"watchlistraw": [{"title": "A"}, {"title": "B"}]}});
        assert_eq!(
            api_list_titles(&watchlist, "list", "watchlistraw"),
            ["A", "B"]
        );
        let links = serde_json::json!({"query": {"pages": [{"title": "Source", "links": [{"title": "Target"}]}]}});
        assert_eq!(api_list_titles(&links, "prop", "links"), ["Target"]);
    }

    #[test]
    fn redirect_source_keeps_redirect_page_title() {
        let pages = resolve_normalized_batch(
            &["Alias".to_owned()],
            NormalizeQuery {
                normalized: vec![],
                redirects: vec![],
                pages: vec![NormalizePage {
                    pageid: 7,
                    ns: 0,
                    title: "Alias".to_owned(),
                    missing: false,
                    redirect: true,
                    invalid: false,
                    invalidreason: String::new(),
                }],
            },
        );
        assert_eq!(pages[0].title, "Alias");
        assert_eq!(pages[0].page_id, Some(7));
        assert!(pages[0].redirect);
    }

    #[test]
    fn parse_preview_accepts_modern_and_legacy_text_shapes() {
        for (text, expected) in [
            (serde_json::json!("<p>Preview</p>"), "<p>Preview</p>"),
            (serde_json::json!({"*": "<p>Legacy</p>"}), "<p>Legacy</p>"),
        ] {
            let response: ParseResponse = serde_json::from_value(serde_json::json!({
                "parse": { "title": "Example", "text": text, "modulestyles": ["ext.cite.styles"] }
            }))
            .unwrap();
            assert_eq!(response.parse.modulestyles, ["ext.cite.styles"]);
            assert_eq!(
                match response.parse.text {
                    ParseText::Modern(html) | ParseText::Legacy { html } => html,
                },
                expected
            );
        }
    }

    #[test]
    fn normalized_titles_follow_redirects_and_preserve_requested_value() {
        let results = resolve_normalized_batch(
            &["foo_bar".to_owned()],
            NormalizeQuery {
                normalized: vec![TitleMapping {
                    from: "foo_bar".to_owned(),
                    to: "Foo bar".to_owned(),
                }],
                redirects: vec![TitleMapping {
                    from: "Foo bar".to_owned(),
                    to: "Target".to_owned(),
                }],
                pages: vec![NormalizePage {
                    pageid: 42,
                    ns: 0,
                    title: "Target".to_owned(),
                    missing: false,
                    redirect: false,
                    invalid: false,
                    invalidreason: String::new(),
                }],
            },
        );
        assert_eq!(results[0].requested_title, "foo_bar");
        assert_eq!(results[0].title, "Target");
        assert_eq!(results[0].page_id, Some(42));
        assert!(results[0].redirect);
    }

    #[test]
    fn invalid_title_without_api_reason_is_still_invalid() {
        let results = resolve_normalized_batch(
            &["Bad".to_owned()],
            NormalizeQuery {
                normalized: vec![],
                redirects: vec![],
                pages: vec![NormalizePage {
                    pageid: 0,
                    ns: 0,
                    title: "Bad".to_owned(),
                    missing: false,
                    redirect: false,
                    invalid: true,
                    invalidreason: String::new(),
                }],
            },
        );
        assert_eq!(
            results[0].invalid_reason.as_deref(),
            Some("findsmith-api-page-title-invalid")
        );
    }
}
