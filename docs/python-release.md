# Python release (pyrmathsections)

The wheels are built and published by `.github/workflows/wheels.yml` on a `py-v*` tag. The upload
uses PyPI trusted publishing: there is no token and no secret.

## Version

The Python version follows the crate version: `version` in `python/pyproject.toml` equals `version`
in the root `Cargo.toml`, and `tools/gate.sh` fails when they differ. The first PyPI release is
0.1.1 and its tag is `py-v0.1.1`.

## Trusted publisher (set up once, before the first tag)

On PyPI, add a trusted publisher to the project `pyrmathsections` with these fields:

- PyPI project: `pyrmathsections`
- Owner: `ricemath`
- Repository: `ricemath-sections`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` together with the version of the crate.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1` for `version = "0.1.1"`.
4. The `wheels` jobs build the wheels for each platform. The `publish` job runs only when the tag
   starts with `py-v`, checks that `version` equals the tag, checks that every file in `dist` is a
   `pyrmathsections-` distribution, and then uploads them to PyPI.

A tag `v*` (the Rust release) does not start this workflow.
