# Cost history

Each CI run's report is an artifact that expires, so on its own it can't show how a contract's costs moved over time. The cost history keeps one entry per commit to `main` and charts it.

## In this repository

`.github/workflows/cost-history.yml` runs on every push to `main`:

1. It builds the example contracts and runs sorometer on `examples/sorometer.toml`, through the action in this repository. A failing budget check doesn't stop it, because the history is where a regression should show up.
2. `.github/scripts/cost-history.py` appends the report to `cost-history/history.json` on the `gh-pages` branch: the commit, its date and subject, and each call's CPU instructions and total fee. A failed call is recorded without values and leaves a gap in its line. A re-run for the same commit replaces its entry, and only the newest 500 commits are kept.
3. It copies `.github/pages/cost-history/index.html` next to the file. The page draws one line per call for instructions and for the fee, and hovering shows every call's value at a commit.

The workflow only writes under `cost-history/`, so it can share `gh-pages` with other content. To serve the page, set **Settings → Pages → Source** to *Deploy from a branch*, branch `gh-pages`, folder `/`. It is then at `https://<owner>.github.io/<repo>/cost-history/`.

## In your project

The script and page don't depend on anything in this repository, so you can copy them:

1. Copy `.github/scripts/cost-history.py` and `.github/pages/cost-history/index.html` into your repository.
2. Copy `.github/workflows/cost-history.yml` and change the measure job to build your contracts and run your scenario. With the published action that step is:

   ```yaml
   - uses: sorocon-labs/sorometer@main
     continue-on-error: true
     with:
       config: sorometer.toml
       output: cost-report.json
   ```

3. Enable GitHub Pages from `gh-pages` as above. The workflow needs `contents: write` to push to that branch, and it is set on the publish job only.

The script needs only Python 3 and the standard library:

```bash
python3 .github/scripts/cost-history.py cost-report.json history.json \
  --sha "$(git rev-parse HEAD)" --date "$(git show -s --format=%cI)" --subject "$(git show -s --format=%s)"
```

Use `--keep N` to keep more or fewer commits. To look at the page locally, put `history.json` next to `index.html` and serve the folder, for example with `python3 -m http.server`; the page can't read the file from a `file://` URL.
