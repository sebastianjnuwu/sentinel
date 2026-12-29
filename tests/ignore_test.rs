use sentinel_scan::discover;
use std::fs;
use std::path::PathBuf;

fn make_temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sentinel_ignore_test_{}_{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn ignores_directories_by_name_and_relative_path() {
    let root = make_temp_root("by_name_and_rel");
    for rel in ["keep_app", "acode", "nested/skip_me", "nested/keep_me"] {
        let p = root.join(rel);
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("go.mod"), "module example.com/test\n").unwrap();
    }

    let extra = vec!["acode".to_string(), "nested/skip_me".to_string()];
    let found = discover::discover_projects(&root, 3, &extra);
    let names: Vec<String> = found
        .iter()
        .map(|p| p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"))
        .collect();

    assert!(names.contains(&"keep_app".to_string()));
    assert!(names.contains(&"nested/keep_me".to_string()));
    assert!(!names.contains(&"acode".to_string()));
    assert!(!names.contains(&"nested/skip_me".to_string()));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn loads_sentinelignore_file() {
    let root = make_temp_root("file");
    fs::write(
        root.join(".sentinelignore"),
        "# comment line\n\n  acode/ \nothers\\legacy\\\n",
    )
    .unwrap();

    let patterns = discover::load_sentinelignore(&root);
    assert_eq!(patterns, vec!["acode".to_string(), "others/legacy".to_string()]);

    let _ = fs::remove_dir_all(&root);
}
