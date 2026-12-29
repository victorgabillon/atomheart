# Documentation maintenance

The Sphinx source directory is the repository root, with configuration in
`docs/conf.py` and an explicit `include_patterns` list. This lets maintained
Markdown, the scientific glossary and existing guides keep their original paths
without copied prose. `index.rst` is the published landing page. Add a maintained
page to both the include list and navigation; keep dated reports in history.

The documentation-only tool pins are in `docs/requirements.txt`. In a separately
approved tools environment (reuse existing tools first):

```bash
python -m pip install -r docs/requirements.txt
python -m sphinx -W --keep-going -b html -c docs . docs/_build/html
```

Dependency setup is separate from build execution. The docs install does not
install the application, Torch, Qt, GPU runtimes or optional game backends.
API pages link real source definitions instead of mocking import failures or
importing the complete runtime. Runtime tests and installed-package acceptance
remain separate and required for runtime claims.

The dedicated docs workflow uses the same requirements and strict HTML command
as Read the Docs. No notebook execution, scientific launch or linkcheck crawl is
part of this small gate. Inspect local links and examples before review; use
existing consumer tests for behavior. Keep the final build commit and tool
versions with the HTML artifact. A local build with compatible older tools is
not exact pinned-tool hosted acceptance.

Read the Docs administration is separate from Git content: latest follows the
default branch, stable follows the highest eligible release tag, and PR previews
require configured project integration. Do not repair stale stable docs by
retagging a release. Apply configuration and trigger/review builds only with the
owner's authorization.

## Python development


Use a compatible existing Python 3.14 development environment where possible.
The [Tox configuration](https://github.com/victorgabillon/atomheart/blob/main/pyproject.toml) defines the same four environments used
by [CI](https://github.com/victorgabillon/atomheart/blob/main/.github/workflows/ci.yaml):

```bash
tox -e py314     # tests, including both optional chess backends
tox -e lint      # Ruff and Pylint
tox -e typecheck # mypy and Pyright
tox -e build    # wheel and source distribution
```

Tox may install dependencies and build the package. Inspect the declared extras
and local wheel availability before creating environments or invoking the chess
suite; the native Rust backend is required for that suite.

Core annotations use Python 3.14 deferred evaluation with runtime imports needed
by `typing.get_type_hints`. The lazy chess/Rust factories retain string
annotations so optional native types need not be imported. For these factories,
`annotationlib.get_annotations(..., format=annotationlib.Format.STRING)` can
inspect annotations without loading the optional backend.

The acting-role state classes retain their type-checking-only protocol bases to
preserve slotted dataclass layout. Morpion rules, canonical move identities,
checkpoint payloads and stable hashing are unchanged.

Tests, lint and type checking use the published Valanga version specified in
[pyproject.toml](https://github.com/victorgabillon/atomheart/blob/main/pyproject.toml). The complete chess suite exercises the
compiled binding. Check wheel availability for the selected Python version,
platform and binding release before planning a source build.
