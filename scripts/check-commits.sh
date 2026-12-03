#!/usr/bin/env bash
# Verifica se as mensagens de commit seguem o Conventional Commits.
# Uso: scripts/check-commits.sh <base> <head>
set -euo pipefail

base="${1:?base}"
head="${2:-HEAD}"
pattern='^(feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)(\([a-z0-9._-]+\))?!?: .+'

status=0
while IFS=$'\t' read -r sha subject; do
  case "$subject" in
    Merge\ *) continue ;;
  esac
  if ! [[ "$subject" =~ $pattern ]]; then
    echo "✗ ${sha:0:7} fora do padrão: $subject"
    status=1
  fi
done < <(git log --no-merges --format='%H%x09%s' "$base..$head")

if [ "$status" -ne 0 ]; then
  echo
  echo "Use o formato: tipo(escopo): descrição — veja o CONTRIBUTING.md."
fi
exit "$status"
