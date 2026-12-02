//! GitHub-flavoured Markdown rendering for Laravel for Rust (pulldown-cmark): raw HTML escaped,
//! stripped or allowed, unsafe link schemes blanked, optional heading permalinks, and
//! `language-*` classes on fenced code for client-side highlighting.

use std::collections::HashMap;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, html};

/// What to do with raw HTML in the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HtmlInput {
    /// Show it as text (default).
    Escape,
    /// Drop it.
    Strip,
    /// Pass it through (trusted input only).
    Allow,
}

impl std::str::FromStr for HtmlInput {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "escape" => Ok(Self::Escape),
            "strip" => Ok(Self::Strip),
            "allow" => Ok(Self::Allow),
            other => Err(format!("unknown html_input `{other}`")),
        }
    }
}

/// Heading anchor markup: `<a id=".." href="#.." class=".." aria-hidden="true" title="Permalink">#</a>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permalink {
    pub symbol: String,
    pub html_class: String,
    /// Prepended as `prefix-slug` when not empty.
    pub id_prefix: String,
}

impl Default for Permalink {
    fn default() -> Self {
        Self {
            symbol: "#".into(),
            html_class: "md-anchor".into(),
            id_prefix: String::new(),
        }
    }
}

/// Renderer config, read from `MARKDOWN_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Markdown {
    /// `MARKDOWN_HTML_INPUT` (`escape` | `strip` | `allow`), default `escape`.
    pub html_input: HtmlInput,
    /// Keep `javascript:`/`vbscript:`/`file:`/non-image `data:` links. Default false.
    pub allow_unsafe_links: bool,
    pub permalink: Permalink,
}

impl Default for Markdown {
    fn default() -> Self {
        Self {
            html_input: HtmlInput::Escape,
            allow_unsafe_links: false,
            permalink: Permalink::default(),
        }
    }
}

impl Markdown {
    /// Markdown → HTML, with heading permalinks when asked.
    #[must_use]
    pub fn render(&self, markdown: &str, heading_permalinks: bool) -> String {
        let options = Options::ENABLE_TABLES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_FOOTNOTES
            | Options::ENABLE_GFM;
        let events = Parser::new_ext(markdown, options).filter_map(|event| self.filter(event));
        let events: Vec<Event<'_>> = if heading_permalinks {
            self.with_permalinks(events)
        } else {
            events.collect()
        };
        let mut out = String::new();
        html::push_html(&mut out, events.into_iter());
        out
    }

    fn filter<'a>(&self, event: Event<'a>) -> Option<Event<'a>> {
        match event {
            Event::Html(raw) | Event::InlineHtml(raw) => match self.html_input {
                HtmlInput::Escape => Some(Event::Text(raw)),
                HtmlInput::Strip => None,
                HtmlInput::Allow => Some(Event::Html(raw)),
            },
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => Some(Event::Start(Tag::Link {
                link_type,
                dest_url: self.safe(dest_url),
                title,
                id,
            })),
            Event::Start(Tag::Image {
                link_type,
                dest_url,
                title,
                id,
            }) => Some(Event::Start(Tag::Image {
                link_type,
                dest_url: self.safe(dest_url),
                title,
                id,
            })),
            other => Some(other),
        }
    }

    fn safe<'a>(&self, url: CowStr<'a>) -> CowStr<'a> {
        if self.allow_unsafe_links || !is_unsafe(&url) {
            url
        } else {
            CowStr::Borrowed("")
        }
    }

    /// Render each heading's content and prepend an anchor with a unique slug id.
    fn with_permalinks<'a>(&self, events: impl Iterator<Item = Event<'a>>) -> Vec<Event<'a>> {
        let mut out = Vec::new();
        let mut seen: HashMap<String, usize> = HashMap::new();
        let mut heading: Option<(u8, Vec<Event<'a>>, String)> = None;
        for event in events {
            match (&mut heading, event) {
                (None, Event::Start(Tag::Heading { level, .. })) => {
                    heading = Some((level as u8, Vec::new(), String::new()));
                }
                (Some(_), Event::End(TagEnd::Heading(_))) => {
                    let (level, inner, text) = heading.take().unwrap_or_default();
                    let id = self.unique_id(&slug(&text), &mut seen);
                    let mut content = String::new();
                    html::push_html(&mut content, inner.into_iter());
                    let p = &self.permalink;
                    out.push(Event::Html(CowStr::from(format!(
                        "<h{level}><a id=\"{id}\" href=\"#{id}\" class=\"{}\" aria-hidden=\"true\" title=\"Permalink\">{}</a>{content}</h{level}>\n",
                        escape(&p.html_class),
                        escape(&p.symbol)
                    ))));
                }
                (Some((_, inner, text)), event) => {
                    if let Event::Text(t) | Event::Code(t) = &event {
                        text.push_str(t);
                    }
                    inner.push(event);
                }
                (None, event) => out.push(event),
            }
        }
        out
    }

    fn unique_id(&self, slug: &str, seen: &mut HashMap<String, usize>) -> String {
        let base = if self.permalink.id_prefix.is_empty() {
            slug.to_owned()
        } else {
            format!("{}-{slug}", self.permalink.id_prefix)
        };
        let count = seen.entry(base.clone()).or_insert(0);
        *count += 1;
        if *count == 1 {
            base
        } else {
            format!("{base}-{}", *count - 1)
        }
    }
}

/// `javascript:`, `vbscript:`, `file:` and `data:` other than png/gif/jpeg/webp images.
fn is_unsafe(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    if lower.starts_with("data:") {
        return ![
            "data:image/png",
            "data:image/gif",
            "data:image/jpeg",
            "data:image/webp",
        ]
        .iter()
        .any(|ok| lower.starts_with(ok));
    }
    ["javascript:", "vbscript:", "file:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
}

/// Heading slug: lowercase, letters/digits/hyphens kept, whitespace → `-`.
#[must_use]
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().to_lowercase().chars() {
        if c.is_alphanumeric() || c == '-' {
            out.push(c);
        } else if c.is_whitespace() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Reads `MARKDOWN_*` env vars and registers a shared [`Markdown`].
pub struct MarkdownServiceProvider;

impl ServiceProvider for MarkdownServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = Markdown::default();
        config.set(Markdown {
            html_input: env
                .get("MARKDOWN_HTML_INPUT")
                .unwrap_or(defaults.html_input),
            allow_unsafe_links: env
                .get("MARKDOWN_ALLOW_UNSAFE_LINKS")
                .unwrap_or(defaults.allow_unsafe_links),
            ..defaults
        });
    }

    fn register(&self, app: &mut Registrar) {
        let markdown = app.config().section::<Markdown>().clone();
        app.instance(markdown);
    }
}
