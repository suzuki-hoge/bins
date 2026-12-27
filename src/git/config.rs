use std::fs::read_to_string;
use std::path::{Path, PathBuf};

use itertools::Itertools;

use crate::io::command::get_command_out_line;

#[derive(Eq, PartialEq, Clone, Debug)]
pub struct GitConfig {
    pub owner: String,
    pub repo: String,
}

// .git is a file in linked worktrees, so the config is read from the common git dir
pub fn get_current_git_config() -> Option<GitConfig> {
    let git_dir = get_command_out_line("git rev-parse --path-format=absolute --git-common-dir").ok()?;

    parse_git_config(Path::new(&git_dir).join("config"))
}

pub fn get_git_config<P: AsRef<Path>>(p: P) -> Option<GitConfig> {
    parse_git_config(p.as_ref().join(".git").join("config"))
}

fn parse_git_config(config_path: PathBuf) -> Option<GitConfig> {
    match read_to_string(config_path).map(|lines| {
        lines
            .split('\n')
            .filter(|line| line.contains("url = "))
            .map(|line| line.split('=').collect_vec()[1].trim().to_string())
            .join("")
    }) {
        Ok(line) if line.is_empty() => None,
        Ok(line) => {
            let sp = line.split('/').rev().collect_vec();

            let owner = sp[1].split(':').rev().collect_vec()[0].to_string();
            let repo = sp[0].replace(".git", "");

            Some(GitConfig { owner, repo })
        }
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::git::config::{get_git_config, GitConfig};
    use crate::io::command::get_command_out_line;

    #[test]
    fn found() {
        let bins = get_command_out_line("git rev-parse --show-toplevel").unwrap();
        let act = get_git_config(bins);

        assert_eq!(act, Some(GitConfig { owner: String::from("suzuki-hoge"), repo: String::from("bins") }))
    }

    #[test]
    fn notfound() {
        let act = get_git_config("/path/to/foo");

        assert_eq!(act, None)
    }
}
