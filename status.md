# GPUI docs: remaining work

## Before launch

- [ ] Move [docs/AGENTS.md](docs/AGENTS.md) to a dedicated writing guide and
  update contributor links to the new file.
- [ ] Finish the chapter review with Lukas and Danilo. Decide whether to keep
  **Versioning and Releases** as a chapter or fold its upgrade advice into
  Installation.
- [ ] Rebase the docs onto the standalone GPUI workspace. Use the extracted
  example sources, check the rendered excerpts against them, and confirm the
  PR workflow builds the examples and runs their tests without skipping.
- [ ] Confirm the published crate versions (`gpui`: TBD, `gpui_platform`: TBD),
  feature names, supported OS minimums, release cadence (TBD), and release
  notes URL. Update Installation and Quick Start together.
- [ ] Assign clean-machine testers (macOS: TBD, Windows: TBD, Linux: TBD).
  On each OS, start with `cargo new`, install the published crates, run both
  Quick Start programs, and check that text renders and the counter responds.
  Record OS, Rust and crate versions, commands, and results.
  On macOS, verify Metal shaders build from the registry package without a
  sibling `../gpui` checkout. On Linux, verify the documented package commands
  and exercise both Wayland and X11.
- [ ] Run the browser gallery from the Web chapter. Confirm the public gallery
  URL, contribution guide, direct `#gpui` channel link, and whether to link
  GitHub Discussions. Check the README links from the crate's rustdoc front page.
- [ ] Confirm whether the launch site or blog uses the Quick Start counter;
  update the walkthrough and screenshot if the demo changes.
- [ ] Create a dedicated Cloudflare Pages project with `main` as its production
  branch. For the [deploy workflow](.github/workflows/deploy_docs.yml), set the
  repository variable `CLOUDFLARE_PAGES_PROJECT` to the project name and the
  Actions secrets `CLOUDFLARE_ACCOUNT_ID` and `CLOUDFLARE_API_TOKEN`. Limit
  the token to Pages deployment access.
- [ ] After the crates are published, verify the deployed book at `/docs/`,
  including its navigation, images, and links to the API reference.

## After launch

- [ ] Once chapter URLs are stable, replace the text in
  `_ownership_and_data_flow.rs` and `_accessibility.rs` with links to
  **Entities and Data Flow** and **Accessibility**. Preserve both rustdoc URLs.
- [ ] Deferred writing backlog: first-app tutorial; layout and styling, text
  and fonts, images and SVG, animation, and custom elements; windows and menus;
  hot reloading; experimental iOS setup; migration from GPUI forks.
- [ ] Separate tooling follow-up: create a GPUI agent skill and port `gpui-test`
  and `gpui-bench`.
