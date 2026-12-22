use super::*;

/// A fixture of the MDZip specification, copied in `tests/fixtures/mdzip`.
pub(crate) fn fixture(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mdzip").join(name)
}

fn json(name: &str) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(fixture(name)).unwrap()).unwrap()
}

#[test]
fn path_validation_cases() {
    for case in json("path-validation-cases.json").as_array().unwrap() {
        let path = case["path"].as_str().unwrap();
        let got = check_path(path);
        if case["valid"].as_bool().unwrap() {
            assert_eq!(got, Ok(()), "{}", case["name"]);
        } else {
            let err = got.expect_err(case["name"].as_str().unwrap());
            assert_eq!(err.code, case["errorCode"].as_str().unwrap(), "{}", case["name"]);
            assert!(err.detail.contains(path), "{}: {}", case["name"], err.detail);
        }
    }
}

#[test]
fn directory_entries_may_end_with_a_slash() {
    assert_eq!(check_path("docs/"), Ok(()));
    assert_eq!(check_path("docs//").unwrap_err().code, "ERR_PATH_INVALID");
    assert_eq!(check_path("").unwrap_err().code, "ERR_PATH_INVALID");
}

#[test]
fn entry_set_cases() {
    for case in json("entry-set-cases.json")["cases"].as_array().unwrap() {
        let names: Vec<String> = case["entries"].as_array().unwrap().iter().map(|e| e.as_str().unwrap().to_string()).collect();
        let got = check_names(&names);
        if case["valid"].as_bool().unwrap() {
            assert_eq!(got, Ok(()), "{}", case["name"]);
        } else {
            assert_eq!(got.expect_err(case["name"].as_str().unwrap()).code, case["errorCode"].as_str().unwrap(), "{}", case["name"]);
        }
    }
}

#[test]
fn unsafe_names_are_refused_with_the_entry() {
    let names = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let err = check_names(&names(&["index.md", "../escape.md"])).unwrap_err();
    assert_eq!(err.code, "ERR_PATH_TRAVERSAL");
    assert!(err.to_string().ends_with("(ERR_PATH_TRAVERSAL)"), "{err}");
    assert!(err.detail.contains("../escape.md"));
    let err = check_names(&names(&["docs", "docs/a.md"])).unwrap_err();
    assert_eq!(err.code, "ERR_PATH_CONFLICT");
    assert!(err.detail.contains("docs"));
}

/// Cases of `link-resolution-cases.json` from a document in an archive, with the default context.
/// syspad doesn't follow links that leave the archive: host, archive and denied targets are all `Outside`.
#[test]
fn link_resolution_cases() {
    let all = json("link-resolution-cases.json");
    let entries: HashSet<String> =
        all["host"]["archives"]["MyVault/Project.mdz"]["entries"].as_array().unwrap().iter().map(|e| e.as_str().unwrap().to_string()).collect();
    let mut checked = 0;
    for case in all["cases"].as_array().unwrap() {
        if case["from"]["archive"].as_str() != Some("MyVault/Project.mdz") || case.get("context").is_some() {
            continue;
        }
        let (from, link, want) = (case["from"]["path"].as_str().unwrap(), case["link"].as_str().unwrap(), &case["expected"]);
        let got = resolve(from, link, |p| entries.contains(p));
        let name = case["name"].as_str().unwrap();
        match (want["kind"].as_str().unwrap(), want["reason"].as_str()) {
            ("internal", _) => {
                let fragment = want["fragment"].as_str().map(str::to_string);
                assert_eq!(got, Link::Inside { path: want["entry"].as_str().unwrap().to_string(), fragment }, "{name}");
            }
            ("url", _) => assert_eq!(got, Link::External, "{name}"),
            ("host" | "archive", _) | ("unresolved", Some("denied")) => assert_eq!(got, Link::Outside, "{name}"),
            ("unresolved", Some("invalid")) => assert_eq!(got, Link::Unresolved, "{name}"),
            // Not found: either a missing entry, or a missing file next to the archive.
            ("unresolved", Some("not-found")) => assert!(matches!(got, Link::Unresolved | Link::Outside), "{name}: {got:?}"),
            other => panic!("{name}: case kind {other:?}"),
        }
        checked += 1;
    }
    assert!(checked >= 30, "{checked}");
}

#[test]
fn links_inside_and_out() {
    let entries = ["index.md", "chapters/intro.md", "images/map.png"];
    let has = |p: &str| entries.contains(&p);
    assert_eq!(resolve("chapters/intro.md", "../images/map.png#x", has), Link::Inside { path: "images/map.png".into(), fragment: Some("x".into()) });
    assert_eq!(resolve("chapters/intro.md", "../../Notes.md", has), Link::Outside);
    assert_eq!(resolve("chapters/intro.md", "missing.md", has), Link::Unresolved);
    assert_eq!(resolve("index.md", "mailto:ops@example.com", has), Link::External);
    assert_eq!(resolve("index.md", "../index.md", has), Link::Outside);
    assert_eq!(resolve("index.md", "%+1.md", has), Link::Unresolved);
    // A decomposed name finds the composed entry.
    let cafe = ["caf\u{e9}.md"];
    assert_eq!(resolve("index.md", "cafe%CC%81.md", |p| cafe.contains(&p)), Link::Inside { path: "caf\u{e9}.md".into(), fragment: None });
}
