---
title: Versioning and Releases
description: Choose compatible GPUI crates and check for breaking changes.
---

# Versioning and Releases

Use the `gpui-pre` package for current GPUI. The older `gpui` crate on crates.io
stops at 0.2.2; the snapshot packages continue to 0.3.x. Before you upgrade,
check the release notes for changes to APIs your app uses. GPUI is pre-1.0, so
releases can introduce breaking changes. When you look up an API on
[docs.rs](https://docs.rs/gpui-pre), select the version in your `Cargo.lock`.
The link opens the latest release by default.

## Read a version number {#version-numbers}

Cargo versions have three parts: major, minor, and patch. Before 1.0, Cargo
treats different nonzero minor versions as incompatible. For example, `0.2`
in `Cargo.toml` allows `0.2.x` patches but not `0.3.0`.

## Upgrade a desktop app {#upgrade}

`gpui-pre` defines types such as `App` and `Window`; `gpui-pre-platform` returns
an application built for your OS. Both packages use the library names `gpui`
and `gpui_platform`, so existing imports keep working. Upgrade these
dependencies together using the pair specified for the release. Mixing
incompatible copies of `gpui` can give you two distinct Rust types named `App`
in the same build. Use `cargo tree -d` to check for duplicate versions.

## Find a release {#releases}

Check the
[GPUI repository's releases](https://github.com/zed-industries/gpui/releases)
for release notes and [crates.io](https://crates.io/crates/gpui-pre/versions)
for published versions.
After updating your lockfile, build and run your app on each platform you ship.
