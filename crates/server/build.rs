//! The web apps are embedded from `apps/web/dist`. A Rust-only checkout has no
//! such folder, so put a placeholder there instead of failing to compile.

use std::path::Path;

const PLACEHOLDER: &str = "<!doctype html>\n<meta charset=\"utf-8\">\n<title>AirQuiz</title>\n\
<p>The web app is not built. Run npm run build in apps/web, then build again.</p>\n";

fn main() -> std::io::Result<()> {
    let dist = Path::new("../../apps/web/dist");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", dist.display());
    std::fs::create_dir_all(dist)?;
    for page in ["index.html", "teacher.html"] {
        let path = dist.join(page);
        if !path.exists() {
            std::fs::write(path, PLACEHOLDER)?;
        }
    }
    Ok(())
}
