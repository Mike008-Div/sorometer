#!/usr/bin/env python3
"""Appends one sorometer report to a cost history file.

    cost-history.py REPORT HISTORY --sha SHA --date DATE [--subject TEXT] [--keep N]

HISTORY is a JSON file holding {"commits": [...]}, oldest first. Each entry
keeps the commit and, for every call in the report, its CPU instructions and
total fee. The file is created if it does not exist. Running it again for the
same commit replaces that commit's entry, and only the newest N commits are
kept (500 by default) so the page stays quick to load.

Uses only the Python standard library.
"""

import argparse
import json
import pathlib
import sys

# The report format this script understands (sorometer_report::Report::VERSION).
REPORT_VERSION = 1


def entry(report, sha, date, subject):
    calls = {}
    for m in report["measurements"]:
        # A failed call's numbers describe whatever ran before it failed, so
        # it is recorded without values and leaves a gap in its line.
        if m["outcome"]["status"] != "ok":
            calls[m["name"]] = None
            continue
        calls[m["name"]] = {
            "instructions": m["resources"]["instructions"],
            "fee": m["fee"]["total"],
        }
    return {"sha": sha, "date": date, "subject": subject, "calls": calls}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("report", type=pathlib.Path)
    parser.add_argument("history", type=pathlib.Path)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--date", required=True, help="ISO 8601 commit date")
    parser.add_argument("--subject", default="", help="first line of the commit message")
    parser.add_argument("--keep", type=int, default=500, help="commits to keep")
    args = parser.parse_args()

    report = json.loads(args.report.read_text())
    if report.get("version") != REPORT_VERSION:
        sys.exit(
            f"{args.report}: report format {report.get('version')} is not "
            f"{REPORT_VERSION}; update {pathlib.Path(__file__).name}"
        )
    history = {"commits": []}
    if args.history.exists():
        history = json.loads(args.history.read_text())

    if args.keep < 1:
        parser.error("--keep must be at least 1")

    # A re-run of the workflow for the same commit replaces its entry.
    commits = [c for c in history["commits"] if c["sha"] != args.sha]
    commits.append(entry(report, args.sha, args.date, args.subject))
    history["commits"] = commits[-args.keep :]

    args.history.parent.mkdir(parents=True, exist_ok=True)
    args.history.write_text(json.dumps(history, indent=1) + "\n")
    print(f"{args.history}: {len(history['commits'])} commits")


if __name__ == "__main__":
    main()
