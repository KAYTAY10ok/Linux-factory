#!/bin/sh
# Linux Factory — contributions a day, for the activity widget.
#   activity.sh git <folder> <author> <days>   commits in the git repositories
#                                              under <folder> (4 levels deep)
#   activity.sh github <user> - <days>         a public GitHub profile
# One line a day: <level 0-4, or -1> <count, or -1> <yyyy-mm-dd>.
case $1 in
github)
    [ -n "$2" ] || exit 0
    curl -sfL --max-time 20 "https://github.com/users/$2/contributions" |
        awk 'BEGIN { RS = "<" }
            function attr(n) {
                if (match($0, "[ \t\n]" n "=\"[^\"]*\"")) return substr($0, RSTART + length(n) + 3, RLENGTH - length(n) - 4)
                return ""
            }
            /^td[ \t\n]/ && /data-date=/ { d = attr("data-date"); day[attr("id")] = d; level[d] = attr("data-level") + 0 }
            /^tool-tip[ \t\n]/ { t = $0; sub(/^[^>]*>/, "", t); count[attr("for")] = (t ~ /^No /) ? 0 : t + 0 }
            END { for (id in day) print level[day[id]], ((id in count) ? count[id] : -1), day[id] }'
    ;;
*)
    dir=${2:-$HOME}
    # A leading ~ is written as is in the widget's setting.
    case $dir in
    \~) dir=$HOME ;;
    \~/*) dir=$HOME/${dir#\~/} ;;
    esac
    author=${3:-$(git config --global user.email)}
    since=$(date -d "-${4:-126} days" +%F)
    find "$dir" -mindepth 1 -maxdepth 4 \( -type d -name .git -print -prune \) -o \( -name '.*' -o -name node_modules \) -prune 2>/dev/null |
        while IFS= read -r repo; do
            git -C "${repo%/.git}" log --all --since="$since" --author="${author:-.}" --format=%ad --date=short 2>/dev/null
        done | sort | uniq -c | awk '{ print -1, $1, $2 }'
    ;;
esac
