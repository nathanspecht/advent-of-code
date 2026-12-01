use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    let solutions = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("src/solutions");
    println!("cargo:rerun-if-changed=src/solutions");

    let mut entries = Vec::new();
    for entry in fs::read_dir(solutions)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str().and_then(|name| name.strip_suffix(".rs")) else {
            continue;
        };
        let Some((day, part)) = name
            .strip_prefix("day")
            .and_then(|name| name.split_once('_'))
        else {
            continue;
        };
        if day.len() == 2 && day.bytes().all(|b| b.is_ascii_digit()) && matches!(part, "a" | "b") {
            entries.push((
                day.parse::<u8>().unwrap(),
                part.to_ascii_uppercase(),
                name.to_owned(),
                entry.path(),
            ));
        }
    }
    entries.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));

    let mut modules = String::new();
    let mut registry = String::from("pub const SOLUTIONS: &[(&str, fn())] = &[\n");
    for (day, part, name, path) in entries {
        modules.push_str(&format!("#[path = {:?}]\nmod {name};\n", path));
        registry.push_str(&format!("    (\"{day}{part}\", {name}::run),\n"));
    }
    registry.push_str("];\n");
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("solutions.rs"),
        modules + &registry,
    )
}
