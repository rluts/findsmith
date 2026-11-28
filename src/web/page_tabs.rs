//! Read-only tabs beside the current page of a review: History, What links here, and Logs.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Response,
};
use serde::Serialize;

use crate::{
    auth::CurrentUser,
    jobs::{JobRepository, JobState},
    localization,
    mediawiki::{Backlink, HistoryRevision, LogEntry, page_backlinks, page_history, page_logs},
    projects::ProjectRepository,
};

use super::AppState;
use super::responses::{
    error_page, internal_error, job_error_response, job_not_found, project_error_response, render,
};

#[derive(Serialize)]
struct HistoryResponse {
    title: String,
    /// The wiki's `index.php`, for links to diffs, contributions, and the full history.
    index_url: String,
    revisions: Vec<HistoryRevision>,
}

#[derive(Serialize)]
struct BacklinksResponse {
    title: String,
    /// The wiki's `index.php`, for links to the pages and to Special:WhatLinksHere.
    index_url: String,
    pages: Vec<Backlink>,
    more: bool,
}

#[derive(Serialize)]
struct LogsResponse {
    title: String,
    /// The wiki's `index.php`, for links to users, pages, and Special:Log.
    index_url: String,
    entries: Vec<LogEntry>,
    more: bool,
}

/// The wiki and title of the review's current page.
struct CurrentPage {
    wiki_url: String,
    title: String,
}

/// Recent revisions of the review's current page, for the History tab.
pub async fn job_page_history(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, job_id)): Path<(String, String)>,
) -> Response {
    let page = match current_page(&state, &user, &id, &job_id).await {
        Ok(page) => page,
        Err(response) => return *response,
    };
    match page_history(
        &page.wiki_url,
        &state.user_agent,
        &user.access_token,
        &page.title,
    )
    .await
    {
        Ok(revisions) => render(HistoryResponse {
            index_url: index_url(&page.wiki_url),
            title: page.title,
            revisions,
        }),
        Err(error) => wiki_error("Could not load history", &error, &id),
    }
}

/// Pages that link to the review's current page, for the What links here tab.
pub async fn job_page_backlinks(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, job_id)): Path<(String, String)>,
) -> Response {
    let page = match current_page(&state, &user, &id, &job_id).await {
        Ok(page) => page,
        Err(response) => return *response,
    };
    match page_backlinks(
        &page.wiki_url,
        &state.user_agent,
        &user.access_token,
        &page.title,
    )
    .await
    {
        Ok(backlinks) => render(BacklinksResponse {
            index_url: index_url(&page.wiki_url),
            title: page.title,
            pages: backlinks.pages,
            more: backlinks.more,
        }),
        Err(error) => wiki_error("Could not load links", &error, &id),
    }
}

/// Log entries about the review's current page, for the Logs tab.
pub async fn job_page_logs(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, job_id)): Path<(String, String)>,
) -> Response {
    let page = match current_page(&state, &user, &id, &job_id).await {
        Ok(page) => page,
        Err(response) => return *response,
    };
    match page_logs(
        &page.wiki_url,
        &state.user_agent,
        &user.access_token,
        &page.title,
        &localization::current_language(),
    )
    .await
    {
        Ok(logs) => render(LogsResponse {
            index_url: index_url(&page.wiki_url),
            title: page.title,
            entries: logs.entries,
            more: logs.more,
        }),
        Err(error) => wiki_error("Could not load logs", &error, &id),
    }
}

/// Looks up the current page of a review the signed-in user owns.
async fn current_page(
    state: &AppState,
    user: &CurrentUser,
    id: &str,
    job_id: &str,
) -> Result<CurrentPage, Box<Response>> {
    match ProjectRepository::new(&state.database)
        .get(&user.central_id, id)
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => return Err(Box::new(job_not_found(id))),
        Err(error) => return Err(Box::new(project_error_response(error, "/workspace"))),
    }
    let job = match JobRepository::new(&state.database)
        .get(&user.central_id, id, job_id)
        .await
    {
        Ok(Some(job)) => job,
        Ok(None) => return Err(Box::new(job_not_found(id))),
        Err(error) => {
            return Err(Box::new(job_error_response(
                error,
                &format!("/projects/{id}"),
            )));
        }
    };
    let job_state: JobState =
        serde_json::from_value(job.state_json).map_err(|error| Box::new(internal_error(error)))?;
    let title = job_state
        .current()
        .map(|entry| entry.title.clone())
        .ok_or_else(|| Box::new(job_not_found(id)))?;
    Ok(CurrentPage {
        wiki_url: job.wiki_url,
        title,
    })
}

fn wiki_error(title: &str, error: &mwapi::Error, id: &str) -> Response {
    error_page(
        StatusCode::BAD_GATEWAY,
        title,
        &localization::required_with_args(
            "findsmith-api-wiki-connect-error",
            &[&error.to_string()],
        ),
        &format!("/projects/{id}"),
    )
}

fn index_url(wiki_url: &str) -> String {
    wiki_url
        .strip_suffix("api.php")
        .map_or_else(|| wiki_url.to_owned(), |base| format!("{base}index.php"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_url_replaces_the_api_endpoint() {
        assert_eq!(
            index_url("https://uk.wikipedia.org/w/api.php"),
            "https://uk.wikipedia.org/w/index.php"
        );
    }
}
