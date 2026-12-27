extern crate bins;

use bins::git::branch_memo::add_branch_memo;
use structopt::StructOpt;

#[derive(StructOpt)]
struct Opt {
    #[structopt(name = "base", help = "branch derived from")]
    base: String,
    #[structopt(name = "current", help = "branch derived")]
    current: String,
}

// records the base branch of a branch created without git-checkout ( e.g. gwta ) so that the other commands can infer it
fn main() -> anyhow::Result<()> {
    let opt = Opt::from_args();

    add_branch_memo(opt.base, opt.current)
}
