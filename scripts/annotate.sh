#!/usr/bin/env bash
# Prints a GitHub Actions workflow command (error or warning annotation) for
# each finding in a sorometer Markdown log. Used by action.yml and tested in
# .github/workflows/ci.yml.
#
# Usage: annotate.sh <log file>
set -euo pipefail

log=${1:?usage: annotate.sh <log file>}

while IFS= read -r line; do
  case "$line" in
    "- FAIL: "*)
      level=error
      msg=${line#"- FAIL: "}
      ;;
    "- warning: "*)
      level=warning
      msg=${line#"- warning: "}
      ;;
    *)
      continue
      ;;
  esac
  msg=${msg//%/%25}
  msg=${msg//$'\r'/%0D}
  msg=${msg//$'\n'/%0A}
  printf '::%s title=sorometer::%s\n' "$level" "$msg"
done < "$log"
