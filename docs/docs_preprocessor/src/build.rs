//! Build, check, and serve both language editions of the GPUI book.
//!
//! Each language is an independent mdBook:
//! - English: `docs/book.toml`, sources in `docs/src`
//! - Chinese: `docs/zh/book.toml`, sources in `docs/src/zh`
//!
//! `gpui-docs build` renders both into `target/gpui-docs/{en,zh}` and writes a
//! `target/gpui-docs/index.html` launcher. It then adds a language switcher to
//! every rendered page so readers can move between editions without losing
//! the current chapter or section.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use regex::Regex;

const OUTPUT_ROOT: &str = "target/gpui-docs";
const LANGUAGES: [&str; 2] = ["en", "zh"];

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut base_path = "/docs/".to_owned();
    let mut positional = Vec::new();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--base-path" => {
                index += 1;
                base_path = args
                    .get(index)
                    .with_context(|| "--base-path needs a value")?
                    .clone();
            }
            other => positional.push(other.to_owned()),
        }
        index += 1;
    }
    let base_path = normalize_base_path(&base_path)?;
    let positional: Vec<&str> = positional.iter().map(String::as_str).collect();
    match positional.as_slice() {
        [] | ["build"] => build(false, &base_path),
        ["build", "--open"] => build(true, &base_path),
        ["check"] => {
            let root = find_repo_root()?;
            check(&root)?;
            println!("all chapters are present and all local links resolve");
            Ok(())
        }
        ["serve"] => serve(&base_path),
        _ => bail!("usage: gpui-docs [build [--open] [--base-path PATH] | check | serve]"),
    }
}

fn normalize_base_path(base_path: &str) -> Result<String> {
    let trimmed = base_path.trim();
    anyhow::ensure!(!trimmed.is_empty(), "--base-path must not be empty");
    anyhow::ensure!(
        trimmed.starts_with('/'),
        "--base-path must start with `/`"
    );
    let mut base_path = trimmed.trim_end_matches('/').to_owned();
    base_path.push('/');
    Ok(base_path)
}

fn build(open: bool, base_path: &str) -> Result<()> {
    let root = find_repo_root()?;
    check(&root)?;
    let site = root.join(OUTPUT_ROOT);
    fs::create_dir_all(&site).with_context(|| format!("creating {}", site.display()))?;

    for language in LANGUAGES {
        build_language(&root, &site, language, base_path)?;
    }

    inject_language_switchers(&site, base_path)?;
    rewrite_asset_urls(&site, base_path)?;
    // GitHub Pages runs Jekyll by default; opt out so underscore files and
    // directories are served as-is.
    fs::write(site.join(".nojekyll"), b"")
        .with_context(|| "writing .nojekyll")?;
    write_launcher(&site)?;
    println!("==> site: {}", site.join("index.html").display());
    println!("    base path: {base_path}");
    if open {
        open_in_browser(&site.join("index.html"))?;
    }
    Ok(())
}


fn preprocessor_command(root: &Path) -> Result<String> {
    let preprocessor = root
        .join("docs/docs_preprocessor/target/debug")
        .join(if cfg!(windows) {
            "mdbook-gpui-html.exe"
        } else {
            "mdbook-gpui-html"
        });
    if !preprocessor.is_file() {
        bail!(
            "missing preprocessor {}; run `cargo build --manifest-path docs/docs_preprocessor/Cargo.toml --bin mdbook-gpui-html` first",
            preprocessor.display()
        );
    }
    // Running the compiled binary avoids Cargo's global build lock, which a
    // large GPUI example build can hold for a long time.
    let path = preprocessor.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
    Ok(format!("{path} preprocess"))
}

fn build_language(root: &Path, site: &Path, language: &str, base_path: &str) -> Result<()> {
    let (docs, destination) = match language {
        "zh" => (root.join("docs/zh"), site.join("zh")),
        _ => (root.join("docs"), site.join("en")),
    };
    println!("==> building {language} book");
    let renderer = root
        .join("docs/docs_preprocessor/target/debug")
        .join(if cfg!(windows) {
            "mdbook-gpui-html.exe"
        } else {
            "mdbook-gpui-html"
        });
    if !renderer.is_file() {
        bail!(
            "missing renderer {}; run `cargo build --manifest-path docs/docs_preprocessor/Cargo.toml --bin mdbook-gpui-html` first",
            renderer.display()
        );
    }
    // Forward slashes keep the path intact when mdBook parses this as TOML.
    let renderer = renderer.to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
    let renderer = format!("{renderer} postprocess");
    let status = Command::new("mdbook")
        .arg("build")
        .arg(&docs)
        .arg("-d")
        .arg(&destination)
        .env("MDBOOK_PREPROCESSOR__GPUI_METADATA__COMMAND", preprocessor_command(root)?)
        .env("MDBOOK_OUTPUT__GPUI_HTML__COMMAND", renderer)
        .env("MDBOOK_OUTPUT__GPUI_HTML__SITE_URL", format!("{base_path}{language}/"))
        .status()
        .with_context(|| "running mdbook; install mdbook 0.4.37 first")?;
    if !status.success() {
        bail!("mdbook build failed for the {language} book");
    }
    let source = if language == "zh" {
        root.join("docs/src/zh")
    } else {
        root.join("docs/src")
    };
    copy_assets(&source, &destination, language)?;
    println!("    {language} output: {}", destination.display());
    Ok(())
}

fn copy_assets(source: &Path, destination: &Path, language: &str) -> Result<()> {
    let mut pages = Vec::new();
    collect_markdown(&source, &mut pages)?;
    for page in pages {
        let content = fs::read_to_string(&page)
            .with_context(|| format!("reading {}", page.display()))?;
        for line in content.lines() {
            for link in local_links(line) {
                let (target, _) = link.split_once('#').unwrap_or((link, ""));
                if target.is_empty()
                    || target.starts_with("http")
                    || target.starts_with("mailto:")
                {
                    continue;
                }
                // Absolute `/assets/...` links are relative to the book source
                // root; other links are relative to the chapter directory.
                let book_root = if source.ends_with("zh") {
                    source.parent().unwrap_or(&source)
                } else {
                    &source
                };
                let source_file = if let Some(root_relative) = target.strip_prefix('/') {
                    book_root.join(root_relative)
                } else {
                    page.parent().unwrap_or(&source).join(target)
                };
                if !source_file.is_file() {
                    continue;
                }
                // Keep assets at the same path under the book root.
                let normalized = if let Some(root_relative) = target.strip_prefix('/') {
                    PathBuf::from(root_relative)
                } else {
                    normalize_relative(Path::new(target))
                };
                let target = destination.join(normalized);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)
                        .with_context(|| format!("creating {}", parent.display()))?;
                }
                fs::copy(&source_file, &target)
                    .with_context(|| format!("copying {}", source_file.display()))?;
            }
        }
    }
    // Rendered pages must not include the other language's sources.
    let nested = destination.join("zh");
    if language == "en" && nested.exists() {
        fs::remove_dir_all(&nested)
            .with_context(|| format!("removing {}", nested.display()))?;
    }
    Ok(())
}

fn normalize_relative(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        if component == std::path::Component::ParentDir {
            normalized.pop();
        } else if component != std::path::Component::CurDir {
            normalized.push(component);
        }
    }
    normalized
}


fn rewrite_asset_urls(site: &Path, base_path: &str) -> Result<()> {
    let marker = "src=\"/assets/";
    let replacement = format!("src=\"{base_path}assets/");
    let mut pages = Vec::new();
    collect_html(site, &mut pages)?;
    for page in pages {
        let html = fs::read_to_string(&page)
            .with_context(|| format!("reading {}", page.display()))?;
        if html.contains(marker) {
            let html = html.replace(marker, &replacement);
            fs::write(&page, html)
                .with_context(|| format!("writing {}", page.display()))?;
        }
    }
    Ok(())
}

fn inject_language_switchers(site: &Path, base_path: &str) -> Result<()> {
    let english = site.join("en");
    let chinese = site.join("zh");
    let mut pages = Vec::new();
    collect_html(&english, &mut pages)?;
    for page in &pages {
        let relative = page.strip_prefix(&english)?;
        inject_switcher(page, relative, "en", &chinese.join(relative), base_path)?;
    }
    let mut pages = Vec::new();
    collect_html(&chinese, &mut pages)?;
    for page in &pages {
        let relative = page.strip_prefix(&chinese)?;
        inject_switcher(page, relative, "zh", &english.join(relative), base_path)?;
    }
    Ok(())
}

fn inject_switcher(
    path: &Path,
    relative: &Path,
    language: &str,
    _counterpart: &Path,
    base_path: &str,
) -> Result<()> {
    let mut html = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    if html.contains("data-language-switch") {
        return Ok(());
    }
    let target_language = if language == "en" { "zh" } else { "en" };
    let label = if language == "en" { "中文" } else { "English" };
    let title = if language == "en" { "切换到中文" } else { "Switch to English" };
    let href = format!("{base_path}{target_language}/{}", html_path(relative));
    let link = format!(
        r#"<a class="language-switch" href="{href}" hreflang="{target_language}" title="{title}" data-language-switch>{label}</a>"#
    );

    let script = format!(
        r#"<script>
(function () {{
  var link = document.querySelector('[data-language-switch]');
  if (!link || !location.hash) return;
  link.setAttribute('href', link.getAttribute('href') + location.hash);
}})();
</script>
"#
    );
    let style = r#"<style>
.language-switch {
    display: inline-block;
    margin: 1rem 5px 0;
    padding: 0.15rem 0.6rem;
    border: 1px solid currentColor;
    border-radius: 4px;
    font-size: 1.4rem;
    line-height: 1.6;
    text-decoration: none;
}
.language-switch:hover { text-decoration: none; opacity: 0.75; }
</style>
"#;

    let header = Regex::new(r#"(<div id="page-wrapper"[^>]*>\s*<div class="page">)"#)?;
    if !header.is_match(&html) {
        bail!("{}: could not find the mdBook page header", path.display());
    }
    // Insert the switcher as the first child of the page container. Keeping it
    // inside `.page` leaves mdBook's own layout wrappers untouched.
    html = header
        .replace(&html, format!("$1{style}{link}"))
        .to_string();
    let body_end = html
        .rfind("</body>")
        .with_context(|| format!("{}: missing </body>", path.display()))?;
    html.insert_str(body_end, &script);
    fs::write(path, html).with_context(|| format!("writing {}", path.display()))
}

fn html_path(relative: &Path) -> String {
    let mut value = relative.to_string_lossy().replace('\\', "/");
    if value == "index.html" {
        // Keep `/docs/en/` and `/docs/zh/` equivalent to their index pages.
        value.clear();
    }
    value
}

fn collect_html(directory: &Path, pages: &mut Vec<PathBuf>) -> Result<()> {
    for entry in
        fs::read_dir(directory).with_context(|| format!("reading {}", directory.display()))?
    {
        let path = entry?.path();
        if path.is_dir() {
            collect_html(&path, pages)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "html")
        {
            pages.push(path);
        }
    }
    Ok(())
}

fn serve(base_path: &str) -> Result<()> {
    let root = find_repo_root()?;
    build(false, base_path)?;
    let site = root.join(OUTPUT_ROOT);
    let listener = TcpListener::bind("127.0.0.1:3000").context("binding 127.0.0.1:3000")?;
    println!("==> serving http://127.0.0.1:3000/");
    println!("    press Ctrl+C to stop");
    for stream in listener.incoming() {
        let stream = stream?;
        let site = site.clone();
        thread::spawn(move || {
            let _ = respond(stream, &site);
        });
    }
    Ok(())
}

fn respond(mut stream: TcpStream, site: &Path) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut request = [0u8; 4096];
    let read = stream.read(&mut request)?;
    let request = String::from_utf8_lossy(&request[..read]);
    let path = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let path = path.split(['?', '#']).next().unwrap_or("/");
    let requested = path.trim_start_matches('/');
    let requested = if requested.is_empty() {
        "index.html"
    } else {
        requested
    };
    let file = site.join(requested);
    let (status, body, content_type) = if file.is_file() {
        (
            "200 OK",
            fs::read(&file)?,
            content_type(&file),
        )
    } else if file.is_dir() && file.join("index.html").is_file() {
        ("200 OK", fs::read(file.join("index.html"))?, "text/html; charset=utf-8")
    } else {
        (
            "404 Not Found",
            b"404 Not Found".to_vec(),
            "text/plain; charset=utf-8",
        )
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)?;
    Ok(())
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ttf") => "font/ttf",
        Some("eot") => "application/vnd.ms-fontobject",
        _ => "application/octet-stream",
    }
}

fn check(root: &Path) -> Result<()> {
    let english = root.join("docs/src");
    let chinese = english.join("zh");

    let mut missing = Vec::new();
    for path in markdown_files(&english)? {
        let relative = path.strip_prefix(&english)?;
        if relative.starts_with("zh") || relative == Path::new("SUMMARY.md") {
            continue;
        }
        if !chinese.join(relative).is_file() {
            missing.push(relative.to_path_buf());
        }
    }
    if !missing.is_empty() {
        let mut message = String::from("missing Chinese chapters:\n");
        for path in missing {
            writeln!(message, "  {}", path.display())?;
        }
        bail!(message);
    }

    let mut errors = Vec::new();
    for (root, language) in [(&english, "en"), (&chinese, "zh")] {
        for path in markdown_files(root)? {
            let content = fs::read_to_string(&path)
                .with_context(|| format!("reading {}", path.display()))?;
            let base = path.parent().unwrap_or(root);
            for (line_number, line) in content.lines().enumerate() {
                let Some(rest) = line.trim().strip_prefix("{{#include ") else {
                    continue;
                };
                let Some(include) = rest.strip_suffix("}}") else {
                    errors.push(format!(
                        "{}:{}: unclosed include",
                        path.display(),
                        line_number + 1
                    ));
                    continue;
                };
                let file = include.split(':').next().unwrap_or(include).trim();
                if !base.join(file).is_file() {
                    errors.push(format!(
                        "{}:{}: missing include {file}",
                        path.display(),
                        line_number + 1
                    ));
                }
            }

            for (line_number, line) in content.lines().enumerate() {
                for link in local_links(line) {
                    let (target, _) = link.split_once('#').unwrap_or((link, ""));
                    if target.is_empty()
                        || target.starts_with("http")
                        || target.starts_with("mailto:")
                    {
                        continue;
                    }
                    let target = if let Some(root_relative) = target.strip_prefix('/') {
                        // Absolute links resolve against the book source root;
                        // for the Chinese book that is the English source root.
                        let book_root = if root.ends_with("zh") {
                            root.parent().unwrap_or(root)
                        } else {
                            root
                        };
                        book_root.join(root_relative)
                    } else {
                        base.join(target)
                    };
                    if !target.is_file() {
                        errors.push(format!(
                            "{}:{}: link target {link} does not exist",
                            path.display(),
                            line_number + 1
                        ));
                    }
                }
            }
        }
        println!("checked {language} sources");
    }
    if errors.is_empty() {
        Ok(())
    } else {
        bail!("problems found:\n{}", errors.join("\n"))
    }
}

fn local_links(line: &str) -> Vec<&str> {
    let mut links = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("](") {
        rest = &rest[start + 2..];
        let Some(end) = rest.find(')') else {
            break;
        };
        let link = rest[..end].trim();
        if !link.starts_with('#') && !link.is_empty() {
            links.push(link);
        }
        rest = &rest[end + 1..];
    }
    links
}

fn markdown_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_markdown(root, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_markdown(directory: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    for entry in
        fs::read_dir(directory).with_context(|| format!("reading {}", directory.display()))?
    {
        let path = entry?.path();
        if path.is_dir() {
            collect_markdown(&path, files)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "md")
        {
            files.push(path);
        }
    }
    Ok(())
}

fn write_launcher(site: &Path) -> Result<()> {
    let index = site.join("index.html");
    fs::write(
        &index,
        r#"<!DOCTYPE html>
<html lang="zh">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>GPUI 文档</title>
<style>
body { font-family: system-ui, sans-serif; max-width: 36rem; margin: 4rem auto; padding: 0 1.5rem; line-height: 1.7; }
h1 { margin-bottom: 0.5rem; }
a { display: block; margin: 0.75rem 0; }
</style>
</head>
<body>
<h1>GPUI 文档</h1>
<p>选择语言 / Choose a language</p>
<a href="en/">English</a>
<a href="zh/">中文</a>
</body>
</html>
"#,
    )
    .with_context(|| format!("writing {}", index.display()))
}

fn open_in_browser(path: &Path) -> Result<()> {
    let mut command = if cfg!(target_os = "windows") {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", ""]);
        command
    } else if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    let status = command
        .arg(path)
        .status()
        .with_context(|| format!("opening {}", path.display()))?;
    if !status.success() {
        bail!("could not open {}", path.display());
    }
    Ok(())
}

fn find_repo_root() -> Result<PathBuf> {
    let mut directory = env::current_dir()?;
    loop {
        if directory.join("docs/book.toml").is_file() {
            return Ok(directory);
        }
        if !directory.pop() {
            bail!("could not find the repository root (docs/book.toml)");
        }
    }
}
