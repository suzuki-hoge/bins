extern crate bins;

use bins::git::branch::get_git_branch;
use bins::io::command::print_command_out;
use structopt::StructOpt;

#[derive(StructOpt)]
struct Opt {
    #[structopt(
        short = "f",
        long = "--force",
        help = "force update unless the remote has commits not integrated locally"
    )]
    force: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let opt = Opt::from_args();

    let branch = get_git_branch()?;

    let command = create_command(opt.force, &branch.current);
    print_command_out(command).await
}

fn create_command(force: bool, branch: &str) -> String {
    match force {
        true => format!("git push --force-with-lease --force-if-includes origin {branch}"),
        false => format!("git push origin {branch}"),
    }
}

#[cfg(test)]
mod tests {
    use crate::create_command;

    #[test]
    fn test_create_command() {
        assert_eq!(
            create_command(true, "feature/issue-42"),
            "git push --force-with-lease --force-if-includes origin feature/issue-42".to_string()
        );
        assert_eq!(create_command(false, "feature/issue-42"), "git push origin feature/issue-42".to_string());
    }
}
