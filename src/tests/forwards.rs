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
