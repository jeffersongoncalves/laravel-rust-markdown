![Laravel Rust Markdown](banners/laravel-rust-markdown.png)

# Laravel Rust Markdown

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-markdown?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-markdown/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-markdown/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-markdown/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-markdown?style=flat-square)](LICENSE.md)

GitHub-flavoured Markdown rendering for [Laravel for Rust](https://laravel.com/rust), built on pulldown-cmark. It supports tables, strikethrough, task lists and footnotes. On top of that:

- raw HTML is escaped by default (or stripped, or allowed);
- unsafe link schemes are blanked;
- headings can get permalinks;
- fenced code gets `language-*` classes for client-side highlighting.

Rust port of [jeffersongoncalves/laravel-markdown](https://github.com/jeffersongoncalves/laravel-markdown). The PHP version highlights code on the server; here you highlight in the browser (highlight.js, Prism, Shiki) using the `language-*` classes.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-markdown = { git = "https://github.com/jeffersongoncalves/laravel-rust-markdown" }
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_markdown::MarkdownServiceProvider);
    })
```

## Configuration

| Env | Default | Meaning |
|---|---|---|
| `MARKDOWN_HTML_INPUT` | `escape` | `escape` shows raw HTML as text, `strip` drops it, `allow` passes it through (trusted input only) |
| `MARKDOWN_ALLOW_UNSAFE_LINKS` | `false` | Keep `javascript:`, `vbscript:`, `file:` and non-image `data:` URLs |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_markdown::{Markdown, Permalink};

async fn post(markdown: Inject<Markdown>, body: String) -> String {
    markdown.render(&body, true) // true = heading permalinks
}

let docs = Markdown {
    permalink: Permalink { id_prefix: "content".into(), ..Permalink::default() },
    ..Markdown::default()
};
```

Permalinks match the PHP package's markup:

```html
<h2><a id="getting-started" href="#getting-started" class="md-anchor" aria-hidden="true" title="Permalink">#</a>Getting Started</h2>
```

Duplicate headings get `-1`, `-2`, … suffixes. `slug` is public.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
