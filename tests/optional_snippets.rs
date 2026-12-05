#![cfg(feature = "deserialize")]

//! Verify error formatting and rendering when the `snippets` feature is enabled or disabled.

use serde_saphyr::{Error, SnippetMode};

#[test]
fn display_and_render_work_with_or_without_snippets_feature() {
    let err = serde_saphyr::from_str::<u16>("eighty\n").unwrap_err();
    assert!(matches!(err, Error::WithSnippet { .. }));
    assert_eq!(err.location().map(|l| (l.line(), l.column())), Some((1, 1)));

    let plain = err.render_with_options(serde_saphyr::render_options! {
        snippets: SnippetMode::Off,
    });
    assert_eq!(plain, "invalid u16 at line 1, column 1");
    assert_eq!(err.without_snippet().to_string(), plain);

    let rendered = err.to_string();
    #[cfg(feature = "snippets")]
    {
        assert!(rendered.contains("--> <input>:1:1"), "{rendered}");
        assert!(rendered.contains("1 | eighty"), "{rendered}");
    }
    #[cfg(not(feature = "snippets"))]
    {
        assert_eq!(rendered, plain);
        assert_eq!(err.render(), plain);
        assert!(!rendered.contains("--> "), "{rendered}");
    }
}
