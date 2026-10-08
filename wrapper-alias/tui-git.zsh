build_dir=$(cd "$(dirname "${0}")" && git rev-parse --show-toplevel)/target/release

alias gwb='$build_dir/git-hub-launcher'

# create review worktrees of the selected pull requests and cd into the last created one
function gprf {
  local dir=$($build_dir/git-hub-pull-request-review-launcher | tail -1)

  if [ -n "$dir" ]; then
    cd "$dir"
  fi
}
