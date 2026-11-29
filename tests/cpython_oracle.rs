#![cfg(brz_cpython_set)]

use brz_collections::{BrzHashSet, CPythonHash};
use std::{
    io::Write,
    process::{Command, Stdio},
};

#[test]
#[ignore = "requires a 64-bit CPython 3.12+ interpreter"]
fn agrees_with_cpython() {
    let python = std::env::var_os("BRZ_TEST_CPYTHON").unwrap_or_else(|| "python3".into());
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cpython_oracle.py");
    let output = Command::new(python).arg(script).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let cases = String::from_utf8(output.stdout).unwrap();
    let mut lines = cases.lines();
    for case in 0..2000 {
        let mut next_line = || {
            lines
                .next()
                .expect("oracle case is incomplete")
                .split_whitespace()
                .map(|value| value.parse::<i64>().unwrap())
                .collect::<Vec<_>>()
        };
        let mut set: BrzHashSet<_> = next_line().into_iter().collect();
        let other: BrzHashSet<_> = next_line().into_iter().collect();
        assert_eq!(
            set.iter().copied().collect::<Vec<_>>(),
            next_line(),
            "initial order in case {case}"
        );
        for value in next_line() {
            set.remove(&value);
        }
        set.extend(next_line());
        let expected = next_line();
        let expected_difference = next_line();
        assert_eq!(set.iter().copied().collect::<Vec<_>>(), expected, "{case}");
        assert_eq!(
            (&set - &other).into_iter().collect::<Vec<_>>(),
            expected_difference,
            "{case}"
        );
    }
    assert!(lines.next().is_none());
}

#[test]
#[ignore = "requires a 64-bit CPython 3.12+ interpreter"]
fn string_and_pair_hashes_and_iteration_agree_with_cpython() {
    let values = ["", "\0", "42", "é", "汉字", "🦀", "aé汉🦀", "1234567890123"]
        .into_iter()
        .map(str::to_owned)
        .chain((0..155).map(|index| format!("item-{index:04}-with-a-long-id")))
        .collect::<Vec<_>>();
    let keys = values.iter().map(String::as_str).collect::<Vec<_>>();
    let pairs = keys
        .iter()
        .enumerate()
        .map(|(index, &key)| (key, keys[(index * 17 + 9) % keys.len()]))
        .collect::<Vec<_>>();

    let python = std::env::var_os("BRZ_TEST_CPYTHON").unwrap_or_else(|| "python3".into());
    let seed = std::env::var("PYTHONHASHSEED").unwrap_or_else(|_| "1".into());
    let oracle = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cpython_strings.py");
    let mut child = Command::new(python)
        .arg(oracle)
        .env("PYTHONHASHSEED", seed)
        .env("PYTHONIOENCODING", "utf-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(values.join("\n").as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let result = String::from_utf8(output.stdout).unwrap();
    let mut lines = result.lines();
    let mut hashes = || {
        lines
            .next()
            .unwrap()
            .split_whitespace()
            .map(|hash| hash.parse::<i64>().unwrap())
            .collect::<Vec<_>>()
    };
    let string_hashes = hashes();
    assert_eq!(
        values
            .iter()
            .map(CPythonHash::cpython_hash)
            .collect::<Vec<_>>(),
        string_hashes
    );
    assert_eq!(
        keys.iter()
            .map(CPythonHash::cpython_hash)
            .collect::<Vec<_>>(),
        string_hashes
    );
    assert_eq!(
        pairs
            .iter()
            .map(CPythonHash::cpython_hash)
            .collect::<Vec<_>>(),
        hashes()
    );

    let mut order = || {
        lines
            .next()
            .unwrap()
            .split_whitespace()
            .map(|index| keys[index.parse::<usize>().unwrap()])
            .collect::<Vec<_>>()
    };
    let expected = order();
    let mut owned: BrzHashSet<_> = values.iter().cloned().collect();
    let mut borrowed: BrzHashSet<_> = keys.iter().copied().collect();
    assert_eq!(
        owned.iter().map(String::as_str).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(borrowed.iter().copied().collect::<Vec<_>>(), expected);
    for value in values.iter().step_by(5) {
        assert!(owned.remove(value));
        assert!(borrowed.remove(&value.as_str()));
    }
    owned.extend(values.iter().step_by(11).cloned());
    borrowed.extend(keys.iter().step_by(11).copied());
    let expected = order();
    assert_eq!(
        owned.iter().map(String::as_str).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(borrowed.iter().copied().collect::<Vec<_>>(), expected);
    let other: BrzHashSet<_> = keys.iter().step_by(7).copied().collect();
    assert_eq!(
        (&borrowed - &other).into_iter().collect::<Vec<_>>(),
        order()
    );

    let borrowed_pairs: BrzHashSet<_> = pairs.iter().copied().collect();
    let owned_pairs: BrzHashSet<_> = pairs
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect();
    let expected = order();
    assert_eq!(
        borrowed_pairs.iter().map(|(a, _)| *a).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        owned_pairs
            .iter()
            .map(|(a, _)| a.as_str())
            .collect::<Vec<_>>(),
        expected
    );
    let first: BrzHashSet<_> = borrowed_pairs.iter().map(|(a, _)| *a).collect();
    let second: BrzHashSet<_> = borrowed_pairs.iter().map(|(_, b)| *b).collect();
    assert_eq!(first.into_iter().collect::<Vec<_>>(), order());
    assert_eq!(second.into_iter().collect::<Vec<_>>(), order());
    assert!(lines.next().is_none());
}
