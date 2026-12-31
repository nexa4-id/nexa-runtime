# Public alpha launch

The site uses the repository Pages address. It includes the interactive
introductory subset, a read-only registry and download links generated from
published assets. The Marketplace publisher ID is nexa4-id. Confirm publisher
ownership before release. Never commit credentials.

## Local preview

From the repository root with stable Rust, Python and Node installed, run

```sh
cargo build --release --locked
python tools/test_launch.py target/release/nexa
python tools/build_site.py target/preview
python -m http.server 8080 --bind 127.0.0.1 --directory target/preview
```

On Windows append .exe to the test binary path. Choose a fresh preview folder.
Open http://127.0.0.1:8080/ and try the samples. Download cards show pending
until a published asset and matching checksum are both present.

## Publish the first alpha

1. Push feature/nexa-0.24 and review the pull request into main. Check the
   platform jobs and database integration results. Merge the reviewed changes
   so the workflows, issue templates and license are on the default branch.
2. Enable Issues and set Pages to GitHub Actions in repository settings.
   Configure the github-pages environment to permit deployment from main.
3. From a clean checkout of the reviewed main commit, run
   `git tag -a v0.24.0-alpha.1 -m "Nexa public alpha"` and
   `git push origin refs/tags/v0.24.0-alpha.1`. Never move an existing tag.
4. Wait for Nexa release candidate to pass. Inspect the generated draft in
   GitHub Releases. Check that four platform ZIPs, the VSIX and get_nexa.py
   each have a matching SHA-256 file. Include the limitations in
   [the alpha notes](independence-0.24.md) and publish as a pre-release.
5. Run `gh workflow run catalog.yml --ref main`. After deployment check
   https://nexa4-id.github.io/nexa-runtime/ and its index.json. In a new
   project follow the package example on the website. Redeploy this workflow
   after changes to public releases or registry snapshots.
6. Follow the [VS Code publisher guide](https://code.visualstudio.com/api/working-with-extensions/publishing-extension).
   Set VSCE_PAT as an environment secret named VSCE_PAT under marketplace
   with publishing rights for nexa4-id. Restrict this environment to reviewed
   release tags. Run `gh workflow run marketplace.yml --ref v0.24.0-alpha.1`.
   Verify the pre-release from VS Code before announcing availability.

A failed release job leaves publication incomplete. Diagnose failed checks,
keep affected drafts unpublished and use a new version for changed builds.
For a bad public build, withdraw the affected assets, rerun Pages and post an
issue describing affected versions and recovery steps.
