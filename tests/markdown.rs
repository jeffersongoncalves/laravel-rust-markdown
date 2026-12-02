use laravel_rust_markdown::{HtmlInput, Markdown, Permalink, slug};

#[test]
fn gfm_and_html_input_modes() {
    let md = "# Title\n\n<b>raw</b> ~~old~~\n\n| a |\n|---|\n| 1 |\n";
    let escaped = Markdown::default().render(md, false);
    assert!(escaped.contains("<h1>Title</h1>"));
    assert!(escaped.contains("&lt;b&gt;raw&lt;/b&gt;"));
    assert!(escaped.contains("<del>old</del>") && escaped.contains("<table>"));

    let strip = Markdown {
        html_input: HtmlInput::Strip,
        ..Markdown::default()
    };
    assert!(!strip.render(md, false).contains("raw</b>"));
    let allow = Markdown {
        html_input: HtmlInput::Allow,
        ..Markdown::default()
    };
    assert!(allow.render(md, false).contains("<b>raw</b>"));
}

#[test]
fn unsafe_links_are_blanked() {
    let html = Markdown::default().render(
        "[a](javascript:alert(1)) [b](https://x.y) ![c](data:image/png;base64,AA) ![d](data:text/html,x)",
        false,
    );
    assert!(!html.contains("javascript:") && !html.contains("data:text/html"));
    assert!(html.contains(r#"href="https://x.y""#));
    assert!(html.contains("data:image/png;base64,AA"));
    let allowed = Markdown {
        allow_unsafe_links: true,
        ..Markdown::default()
    };
    assert!(
        allowed
            .render("[a](javascript:x)", false)
            .contains("javascript:x")
    );
}

#[test]
fn heading_permalinks_are_unique() {
    let html = Markdown::default().render(
        "## Getting Started\n\n## Getting Started\n\n### `code` here",
        true,
    );
    assert!(html.contains(
        r##"<h2><a id="getting-started" href="#getting-started" class="md-anchor" aria-hidden="true" title="Permalink">#</a>Getting Started</h2>"##
    ));
    assert!(html.contains(r#"id="getting-started-1""#));
    assert!(html.contains(r#"id="code-here""#) && html.contains("<code>code</code> here"));

    let prefixed = Markdown {
        permalink: Permalink {
            id_prefix: "content".into(),
            ..Permalink::default()
        },
        ..Markdown::default()
    };
    assert!(prefixed.render("# Hi", true).contains(r#"id="content-hi""#));
    assert_eq!(slug("Olá, Mundo!"), "olá-mundo");
}

#[test]
fn fenced_code_keeps_the_language_class() {
    let html = Markdown::default().render("```rust\nfn main() {}\n```", false);
    assert!(html.contains(r#"<code class="language-rust">"#));
}
