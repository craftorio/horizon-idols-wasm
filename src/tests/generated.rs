//! The generated files are committed as `tools/idols.py` writes them, and the language files are complete.

use super::{BLOCKS, ROOT, json};
use std::process::Command;

#[test]
fn the_generated_files_are_committed() {
    let run = Command::new("python3")
        .args(["-I", "tools/idols.py", "--check", "."])
        .current_dir(ROOT)
        .output()
        .expect("python3 runs");
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stdout));
}

#[test]
fn the_generator_writes_the_same_files_twice() {
    let tmp = std::env::temp_dir().join(format!("craftorio-idols-declare-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    for _ in 0..2 {
        let run = Command::new("python3")
            .args(["-I", "tools/idols.py"])
            .arg(&tmp)
            .current_dir(ROOT)
            .output()
            .expect("python3 runs");
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    }
    let check = Command::new("python3")
        .args(["-I", "tools/idols.py", "--check"])
        .arg(&tmp)
        .current_dir(ROOT)
        .output()
        .expect("python3 runs");
    assert!(check.status.success(), "{}", String::from_utf8_lossy(&check.stdout));
    let _ = std::fs::remove_dir_all(&tmp);
}

fn names(lang: &str) -> serde_json::Map<String, serde_json::Value> {
    json(&format!("assets/craftorio_idols/lang/{lang}.json"))
        .as_object()
        .expect("an object")
        .clone()
}

#[test]
fn every_name_is_in_all_three_languages() {
    let en = names("en_us");
    for lang in ["ru_ru", "uk_ua"] {
        let other = names(lang);
        assert_eq!(
            other.keys().collect::<Vec<_>>(),
            en.keys().collect::<Vec<_>>(),
            "{lang}"
        );
    }
    for idol in BLOCKS {
        assert!(en.contains_key(&format!("block.craftorio_idols.{idol}")), "{idol}");
    }
    assert!(en.contains_key("itemGroup.craftorio_idols"));
}

#[test]
fn the_notice_names_waystones() {
    let notice = std::fs::read_to_string(std::path::Path::new(ROOT).join("NOTICE.md")).expect("NOTICE.md");
    assert!(notice.contains("Waystones by BlayTheNinth (All Rights Reserved)"));
}
