use std::process::Command;

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let bin_dir = root.join("src/bin");

    let mut entries: Vec<_> = std::fs::read_dir(bin_dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();

    entries.sort();

    for path in entries {
        let name = path.file_stem().unwrap().to_str().unwrap();

        let status = Command::new("cargo")
            .current_dir(root)
            .args(["run", "-q", "--bin", name])
            .status()
            .unwrap();

        assert!(status.success(), "{name} failed");
    }
}
