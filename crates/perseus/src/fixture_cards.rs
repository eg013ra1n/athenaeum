//! The header cards of Perseus's test fixtures: a minimal single-frame light FITS the agent can parse.
//!
//! Test-only. The unit tests include this file as `crate::fixture_cards` and `tests/e2e_loopback.rs` includes it by
//! `#[path]`, so it names no `crate::` item. The cards are the ones the app's `HeaderBuilder::new(FrameKind::Light)`
//! writes for an object, an exposure time, a filter and a camera (same keywords, values, comments and order);
//! Perseus does not depend on `athenaeum-core`, so it spells them out here and writes them with `starloom`'s writer.

use starloom::fits_writer::{Card, CardValue};

/// The cards of a light frame of `object` exposed for `exptime` seconds through filter `Ha` on camera `TestCam`:
/// `IMAGETYP`, `OBJECT`, `EXPTIME`, `FILTER`, `INSTRUME`, in that order.
pub fn light_fixture_cards(object: &str, exptime: f64) -> Vec<Card> {
    let card = |keyword: &str, value: CardValue, comment: &str| {
        Card::new(keyword, value)
            .expect("fixture keyword is valid")
            .with_comment(comment)
    };
    vec![
        card("IMAGETYP", CardValue::Str("Light Frame".to_string()), "type of image"),
        card("OBJECT", CardValue::Str(object.to_string()), "target name"),
        card("EXPTIME", CardValue::Real(exptime), "[s] exposure duration"),
        card("FILTER", CardValue::Str("Ha".to_string()), "filter name"),
        card("INSTRUME", CardValue::Str("TestCam".to_string()), "camera"),
    ]
}
