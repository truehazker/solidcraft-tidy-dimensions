# Contributing

## The checks

A pull request passes all of them:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
./build.sh
```

## Commits and pull requests

- Commits follow Conventional Commits with a gitmoji after the type, in the form
  `fix(layout): :bug: keep the overall size outermost`.
- Work happens on a short-lived `<type>/<description>` branch off `main`.
- A pull request targets `main` and is squashed when its checks pass.

## Releases

- A release bumps the version in `Cargo.toml`, `tidy-dimensions/plugin.json` and
  `solidcraft-workshop.json` in one pull request.
- A release is an annotated `vX.Y.Z` tag on `main`, or `vX.Y.Z-rc.N` for a pre-release. A tag is
  never moved. The release workflow refuses a tag that differs from those versions.
- Pushing the tag runs the checks on it, packs `tidy-dimensions.zip` once and attaches that file to
  the GitHub release.

## License

Contributions are accepted under the [MIT](LICENSE) license of the repository.
