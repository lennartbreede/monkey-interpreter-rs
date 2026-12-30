//! Every file in `examples/` runs without an error. Only that: `puts` writes
//! straight to stdout, so what an example prints isn't checked.

use std::fs;
use std::path::Path;

use monkey::script;

#[test]
fn examples() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut count = 0;
    for entry in fs::read_dir(&dir).expect("examples/ should be readable") {
        let path = entry.expect("examples/ should be readable").path();
        if path
            .extension()
            .is_none_or(|extension| extension != "monkey")
        {
            continue;
        }
        let source = fs::read_to_string(&path).expect("an example should be readable");
        assert_eq!(script::run(&source), Ok(()), "example: {}", path.display());
        count += 1;
    }
    assert!(count > 0, "no examples found in {}", dir.display());
}
