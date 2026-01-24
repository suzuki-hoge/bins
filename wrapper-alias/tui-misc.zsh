bins_root=$(cd "$(dirname "${0}")" && git rev-parse --show-toplevel)
build_dir=$bins_root/target/release

alias bf='$build_dir/filter'
alias bb='source $bins_root/wrapper-bin/project-task'
alias bd='source $bins_root/wrapper-bin/project-directory'
