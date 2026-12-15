# fetlife-action-text

Parses [Lexxy](https://github.com/basecamp/lexxy) / Action Text HTML into plain text, clipped HTML previews and a
content analysis (links, alt texts, attachments, images). Attachments are never resolved: callers that need
mention or picture text look the attachments up themselves and pass their texts back in document order.

```toml
[dependencies]
fetlife-action-text = { git = "https://github.com/fetlife/action-text", tag = "v0.1.1" }
```

```rust
use fetlife_action_text::RichText;

let document = RichText::parse("<p>Bring <em>rope</em></p><ul><li>and tea</li></ul>");
assert_eq!(document.plain_text(), "Bring rope\n\n• and tea");
```

The link visitor and `autolink_ranges` require a revision newer than `v0.1.1`. The visitor reuses the parsed document and borrows
each anchor destination, attachment alt value and eligible text node in document order.
It preserves inline formatting boundaries and leaves URL validation to the caller.

```rust
use fetlife_action_text::{LinkSource, RichText, autolink_ranges};

let document = RichText::parse("<a href='/help'>Help</a> or <em>https://example.org</em>");
document.visit_link_sources(|source| match source {
    LinkSource::Href(href) => println!("Destination {href}"),
    LinkSource::Text(text) | LinkSource::AttachmentAlt(text) => {
        for range in autolink_ranges(text) {
            println!("Typed URL {}", &text[range]);
        }
    }
});
```

`autolink_ranges` scans one decoded text node for HTTP(S) candidates. It returns byte
ranges so a renderer can preserve surrounding text. It excludes trailing punctuation,
keeps balanced brackets and leaves bare domains alone. Callers decide which candidates
are valid and whether to scan attachment alt text.

## Releasing

Tag the commit (`v0.2.0`, …) and bump the `tag` in each consumer's `Cargo.toml`.
