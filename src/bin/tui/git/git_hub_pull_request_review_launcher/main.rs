use bins::fuzzy::FuzzyBuilder;
use bins::git::worktree::get_main_worktree_root;
use bins::io::command::run_command;
use bins::io::stdin::stdout;

use crate::item::fetch_pull_requests;

mod item;

fn main() -> anyhow::Result<()> {
    let items = fetch_pull_requests();

    let (items, guide) = FuzzyBuilder::tab(items, vec!["All", "Own", "Not-Reviewed", "Reviewed"])
        .guide(vec!["switch", "github"], vec![0])
        .build()
        .run()?;

    for item in items {
        if guide.contains(&'S') {
            prepare_worktree(item.get_number())?;
        }
        if guide.contains(&'G') {
            open(item.get_url())?;
        }
    }

    Ok(())
}

// the worktree path is fixed so that the IDE reuses one project, which keeps .idea, its index and .gradle alive over reviews
fn prepare_worktree(number: u64) -> anyhow::Result<()> {
    let branch = format!("review-{number}");
    let dir = format!("{}-wt-review", get_main_worktree_root()?);

    run_command("git fetch --prune")?;
    run_command(format!("git fetch origin pull/{number}/head:refs/review/head --force"))?;

    let _ = run_command("git worktree prune");
    let _ = run_command(format!("git worktree add --detach '{dir}' refs/review/head"));

    run_command(format!("git -C '{dir}' checkout -f -B {branch} refs/review/head"))?;

    stdout(&dir)
}

fn open(url: String) -> anyhow::Result<()> {
    run_command(format!("open {url}"))
}
