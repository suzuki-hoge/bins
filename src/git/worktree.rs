use anyhow::anyhow;

use crate::io::command::get_command_out_line;

pub fn get_main_worktree_root() -> anyhow::Result<String> {
    match get_command_out_line("git worktree list")?.split_whitespace().next() {
        Some(root) => Ok(root.to_string()),
        None => Err(anyhow!("not git directory")),
    }
}
