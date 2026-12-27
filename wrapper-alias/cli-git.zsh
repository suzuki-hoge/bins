build_dir=$(cd "$(dirname "${0}")" && git rev-parse --show-toplevel)/target/release

alias gad='git add .'
alias gadf='gstf git add'

alias gbh='git branch'
alias gbhs='printf "%s" "$(git branch --show-current)"'
alias gbdf='git branch | bf | xargs git branch -D'

alias gcl='git reset . && git checkout . && git clean -d -f'

function gcm {
  git commit --message "$1"
}
alias gcma='git commit --amend --no-edit'

alias gco='$build_dir/git-checkout'
alias gcof='git branch | bf | cut -c3- | xargs git checkout'

function gdf {
  if [ "$1" = "-s" ]; then
    shift
    git diff --staged "$@"
  else
    git diff "$@"
  fi
}

alias glg='$build_dir/git-log'

alias gpl='$build_dir/git-pull'

alias gpr='$build_dir/git-pull-request'

alias gprc='$build_dir/git-pull-request-commit'

alias gps='$build_dir/git-push'

alias grb='$build_dir/git-rebase'
alias grba='git rebase --abort'
alias grbc='git rebase --continue'

alias gsh='$build_dir/git-stash'

alias gst='git status --short --branch'
alias gstf='git status --short | bf | cut -c4- | xargs'

# create a worktree at {main worktree}-wt-{branch} and cd into it
#   $1: branch to check out, created if it does not exist ( '/' is replaced with '-' in the directory name )
#   $2: branch to derive from, defaults to the HEAD of the main worktree ( ignored if $1 already exists )
#       it is recorded as the base branch of $1 for gpr, grb and gwb
function gwta {
  local main_root=$(git worktree list | head -1 | cut -d' ' -f1)
  local base=${2:-$(git -C "$main_root" rev-parse --abbrev-ref HEAD)}
  local dir="$main_root-wt-${1//\//-}"

  if git show-ref --verify --quiet "refs/heads/$1"; then
    git worktree add "$dir" "$1" || return 1
  else
    git worktree add -b "$1" "$dir" "$base" || return 1
    $build_dir/git-branch-memo "$base" "$1"
  fi

  cd "$dir"
}

alias gwt='git worktree list'

# filter worktrees and cd into the selected one
function gwtf {
  local dir=$(git worktree list | $build_dir/filter | cut -d' ' -f1)

  if [ -n "$dir" ]; then
    cd "$dir"
  fi
}

# filter worktrees ( multi-selectable, the main worktree is excluded ), remove them with their branches and cd to the main worktree
#   -f: remove even if the worktree has modified or untracked files
function gwtdf {
  local force=()
  if [ "$1" = "-f" ]; then
    force=(--force)
  fi

  local dirs=$(git worktree list | tail -n +2 | $build_dir/filter | cut -d' ' -f1)
  if [ -z "$dirs" ]; then
    return 0
  fi

  cd "$(git worktree list | head -1 | cut -d' ' -f1)"

  echo "$dirs" | while read -r dir; do
    local branch=$(git -C "$dir" rev-parse --abbrev-ref HEAD)
    git worktree remove "${force[@]}" "$dir" && [ "$branch" != 'HEAD' ] && git branch -D "$branch"
  done
}

