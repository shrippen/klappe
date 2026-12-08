//! The store's rule for line ends (it may not use `script/`) and `unify_newlines` agree.
#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;

use klappe_script::unify_newlines;
use klappe_store::load_script_file;

const INPUTS: [&str; 6] = [
    "",
    "a\r\nb\r\n",
    "a\rb\r",
    "a\r\nb\rc\nd\r\r\ne",
    "\r\n\r\n",
    "no break",
];

#[test]
fn the_store_and_the_script_crate_unify_alike() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("line-ends");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    for (i, text) in INPUTS.iter().enumerate() {
        let file = dir.join(format!("{i}.fountain"));
        fs::write(&file, text).unwrap();

        assert_eq!(
            load_script_file(&file).unwrap(),
            unify_newlines(text),
            "{text:?}"
        );
    }
}
