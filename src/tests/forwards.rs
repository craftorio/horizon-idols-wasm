//! The hooks of the CUI core that `lib.rs` must call: without a forward a widget draws but does not click, with no
//! message (`#[horizon_mod]` subscribes only the hooks that the mod writes).

#[test]
fn every_cui_hook_is_forwarded() {
    let ids = crate::cui_ids();
    let missing = craftorio_ui::hooks::missing(include_str!("../lib.rs"), &ids);
    assert!(
        missing.is_empty(),
        "src/lib.rs does not forward the CUI hooks {missing:?}"
    );
    assert_eq!(craftorio_ui::hooks::forwards(&ids).len(), 14);
}

/// CUI's own texts are in this mod's lang files (`tools/lang.py`), the same as in the core.
#[test]
fn cui_texts_are_in_the_lang_files() {
    for (code, lines) in craftorio_ui::lang::core() {
        let texts = super::json(&format!("assets/craftorio_idols/lang/{code}.json"));
        for (key, text) in lines {
            assert_eq!(texts[key].as_str(), Some(text), "{key} in {code}.json");
        }
    }
}
