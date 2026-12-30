#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
count=${1:-5}
[[ $count =~ ^([1-9]|1[0-9]|20)$ ]] || exit 2
directory=$(jq -nr --arg dir "$PWD" '$dir|@uri')
sessions=$(opencode api get "/api/session?directory=$directory&parentID=null&limit=$((count+1))" |
    jq -ce --arg self "${OPENCODE_SESSION_ID:-}" --argjson n "$count" '
      [.data[] | select(.id != $self) | {id, model:.model.id, tokens}][: $n]')
printf 'model\tinput\toutput\tcache_read\tcalls\trepeated\ttool_seconds\tmost_used\n'
while IFS= read -r session; do
    [[ -n $session ]] || continue
    id=$(jq -er '.id | select(test("^ses_[a-zA-Z0-9]+$"))' <<<"$session")
    opencode api get "/api/session/$id/message?order=desc&limit=100&type=assistant" |
        jq -r --argjson session "$session" '
          [.data[].content[]? | select(.type=="tool")] as $calls |
          ($calls | group_by(.name) | max_by(length)) as $top |
          [$session.model, $session.tokens.input, $session.tokens.output,
           $session.tokens.cache.read, ($calls|length),
           (($calls|length) - ($calls|unique_by([.name,.state.input])|length)),
           ([$calls[].time | select(.completed and .ran) | .completed - .ran] | (add // 0)/1000),
           ($top[0].name // "-")] | @tsv'
done < <(jq -c '.[]' <<<"$sessions")
