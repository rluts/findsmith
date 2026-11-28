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
    mediawiki::{HistoryRevision, page_history},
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

/// Recent revisions of the review's current page, for the History tab.
pub async fn job_page_history(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, job_id)): Path<(String, String)>,
) -> Response {
    let back_href = format!("/projects/{id}");
    match ProjectRepository::new(&state.database)
        .get(&user.central_id, &id)
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => return job_not_found(&id),
        Err(error) => return project_error_response(error, "/workspace"),
    }
    let job = match JobRepository::new(&state.database)
        .get(&user.central_id, &id, &job_id)
        .await
    {
        Ok(Some(job)) => job,
        Ok(None) => return job_not_found(&id),
        Err(error) => return job_error_response(error, &back_href),
    };
    let job_state: JobState = match serde_json::from_value(job.state_json) {
        Ok(job_state) => job_state,
        Err(error) => return internal_error(error),
    };
    let Some(title) = job_state.current().map(|entry| entry.title.clone()) else {
        return job_not_found(&id);
    };
    match page_history(&job.wiki_url, &state.user_agent, &user.access_token, &title).await {
        Ok(revisions) => render(HistoryResponse {
            title,
            index_url: index_url(&job.wiki_url),
            revisions,
        }),
        Err(error) => error_page(
            StatusCode::BAD_GATEWAY,
            "Could not load history",
            &localization::required_with_args(
                "findsmith-api-wiki-connect-error",
                &[&error.to_string()],
            ),
            &back_href,
        ),
    }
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
