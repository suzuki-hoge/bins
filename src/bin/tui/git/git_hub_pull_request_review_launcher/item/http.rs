extern crate bins;

use std::cmp::max;

use anyhow::anyhow;
use itertools::Itertools;
use serde::Deserialize;

use bins::git::config::get_current_git_config;
use bins::io::command::get_command_out_lines;

use crate::item::pull_request_item::PullRequestItem;

pub fn fetch_pull_requests() -> anyhow::Result<Vec<PullRequestItem>> {
    let git_config = match get_current_git_config() {
        Some(git_config) => Ok(git_config),
        None => Err(anyhow!("not git directory")),
    }?;

    let command = "gh pr list --state open --limit 50 --json number,author,headRefName,title,reviewRequests,reviews";
    let json = get_command_out_lines(command)?.join("\n");
    let pull_requests: Vec<PullRequest> = serde_json::from_str(&json)?;

    let mut max_number = 0;
    let mut max_author_length = 0;
    let mut max_branch_length = 0;

    for pull_request in pull_requests.iter() {
        max_number = max(max_number, pull_request.number);
        max_author_length = max(max_author_length, pull_request.author.login.len());
        max_branch_length = max(max_branch_length, pull_request.head_ref_name.len());
    }

    Ok(pull_requests
        .iter()
        .map(|pull_request| {
            PullRequestItem::new(
                &git_config,
                (pull_request.number, max_number),
                (pull_request.author.login.to_string(), max_author_length),
                (pull_request.head_ref_name.to_string(), max_branch_length),
                pull_request.title.to_string(),
                pull_request
                    .review_requests
                    .iter()
                    .filter_map(|review_request| review_request.login.clone())
                    .unique()
                    .collect(),
                pull_request.reviews.iter().map(|review| review.author.login.to_string()).unique().collect(),
            )
        })
        .collect())
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct PullRequest {
    number: u64,
    title: String,
    head_ref_name: String,
    author: Author,
    review_requests: Vec<ReviewRequest>,
    reviews: Vec<Review>,
}

#[derive(Deserialize, Debug)]
struct ReviewRequest {
    login: Option<String>, // a team has no login
}

#[derive(Deserialize, Debug)]
struct Review {
    author: Author,
}

#[derive(Deserialize, Debug)]
struct Author {
    login: String,
}
