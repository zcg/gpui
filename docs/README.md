# GPUI docs

The book is published in English and Simplified Chinese. English sources live
in `src/`; Chinese sources live in `src/zh/`. Each edition has its own
`book.toml`, and `gpui-docs` builds both into one site.

## Build the bilingual site

From the repository root, install [mdBook](https://rust-lang.github.io/mdBook/)
and build the renderer once:

```sh
cargo install mdbook --version 0.4.37 --locked
cargo build --manifest-path docs/docs_preprocessor/Cargo.toml --bin mdbook-gpui-html
cargo run --manifest-path docs/docs_preprocessor/Cargo.toml --bin gpui-docs -- build
```

The site is written to `target/gpui-docs/`:

- `target/gpui-docs/index.html` opens the language picker.
- `target/gpui-docs/en/` is the English book.
- `target/gpui-docs/zh/` is the Chinese book.

Use `--open` to open the picker in a browser, or start a local preview server:

```sh
cargo run --manifest-path docs/docs_preprocessor/Cargo.toml --bin gpui-docs -- serve
```

The server listens on http://127.0.0.1:3000/ and rebuilds both editions when it
starts. Restart it after editing a chapter.

## Preview one edition

To work on a single language, use mdBook directly:

```sh
mdbook serve docs --open
mdbook serve docs/zh --open
```

Each edition keeps its own output directory, so the two previews don't overwrite
each other.

## Check translations

`gpui-docs check` verifies that every English chapter has a Chinese counterpart,
that all `{{#include}}` paths resolve, and that local Markdown links exist:

```sh
cargo run --manifest-path docs/docs_preprocessor/Cargo.toml --bin gpui-docs -- check
```

## Check a chapter

From the repository root, build the site into `docs/book/` and check Markdown
formatting with Prettier (requires Node.js):

```sh
mdbook build docs
cd docs
npx --yes prettier@3.5.0 --check src/
```

Check the build log for include errors. mdBook 0.4.37 can report one even when
it exits successfully.

Chinese chapters use the same formatting rules in `src/zh/`:

```sh
npx --yes prettier@3.5.0 --check src/zh/
```

## Page metadata

Start each chapter with YAML frontmatter as shown in the [writing guide](AGENTS.md).
Both `title` and `description` are required and must be nonempty strings. `title`
sets the browser tab title, while the H1 in Markdown sets the visible heading.
`description` sets the page's HTML meta description.

The `gpui-metadata` preprocessor checks the frontmatter and passes it to the
`gpui-html` renderer. The renderer removes the metadata from the chapter body,
runs mdBook's stock HTML renderer and theme, and fills in the title and
description in each chapter's HTML head. This also applies to the book landing
page; generated pages such as the print view keep the book-wide defaults.

To test metadata handling from the repository root:

```sh
cargo test --manifest-path docs/docs_preprocessor/Cargo.toml --locked
```

## Check a Rust example

From the repository root, build the examples and run the testing guide's tests:

```sh
cargo build --manifest-path crates/gpui/Cargo.toml --examples
cargo test --manifest-path crates/gpui/Cargo.toml --example testing --features test-support
```

The examples use the in-repo GPUI crates and need the native build dependencies
for your platform. The examples job in [the PR workflow](../.github/workflows/check_docs.yml)
lists the packages it installs on Ubuntu.

## Add a chapter

See the [writing guide](AGENTS.md) before adding a chapter. Add pages to
[`src/SUMMARY.md`](src/SUMMARY.md) and the translation to
[`src/zh/SUMMARY.md`](src/zh/SUMMARY.md) with paths relative to each file. A
missing chapter file is a build error; mdBook doesn't generate it for you.

Before publishing the first standalone release, complete the
[launch checks](../status.md#before-launch), including installation on clean machines.
