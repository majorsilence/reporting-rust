//! With the `bundled` feature (on by default), downloads the rdlnative library for the target into OUT_DIR, where
//! `RdlLibrary::load_bundled` finds it. The release and the checksum of each download are pinned in native.sha256.
//!
//! Nothing is downloaded when RDLNATIVE_LIB is set (the build uses your own copy) or on docs.rs.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=native.sha256");
    println!("cargo:rerun-if-env-changed=RDLNATIVE_LIB");
    #[cfg(feature = "bundled")]
    bundled::run();
}

#[cfg(feature = "bundled")]
mod bundled {
    use sha2::{Digest, Sha256};
    use std::{env, error::Error, fs, io, path::Path};

    const ASSET: &str = "majorsilence-reporting-rdlnative";
    const RELEASES: &str = "https://github.com/majorsilence/Reporting/releases/download";
    const MAX_DOWNLOAD: u64 = 500 * 1024 * 1024;

    pub fn run() {
        let own_copy = env::var_os("RDLNATIVE_LIB").is_some_and(|v| !v.is_empty());
        if own_copy || env::var_os("DOCS_RS").is_some() {
            return;
        }
        let var = |name| env::var(name).unwrap_or_default();
        let (os, arch) = (var("CARGO_CFG_TARGET_OS"), var("CARGO_CFG_TARGET_ARCH"));
        let arch = match arch.as_str() {
            "x86_64" => "x64",
            "aarch64" => "arm64",
            _ => "",
        };
        let (asset, rid) = match os.as_str() {
            "linux" if var("CARGO_CFG_TARGET_ENV") == "gnu" => (format!("linux-{arch}"), format!("linux-{arch}")),
            "macos" => ("osx".into(), format!("osx-{arch}")),
            "windows" => (format!("windows-{arch}"), format!("win-{arch}")),
            _ => Default::default(),
        };
        if arch.is_empty() || asset.is_empty() {
            println!("cargo:warning=there is no rdlnative library for {}; pass your own to RdlLibrary::load", var("TARGET"));
            return;
        }

        let dir = Path::new(&env::var_os("OUT_DIR").expect("OUT_DIR")).join("native");
        if let Err(e) = install(&asset, &rid, &dir) {
            panic!(
                "could not install the rdlnative library: {e}\nTo build without downloading it, set RDLNATIVE_LIB to your own \
                 copy or turn off the `bundled` feature (default-features = false)."
            );
        }
        println!("cargo:rustc-env=BUNDLED_NATIVE_DIR={}", dir.display());
    }

    fn install(asset: &str, rid: &str, dir: &Path) -> Result<(), Box<dyn Error>> {
        let suffix = format!("-{ASSET}-{asset}.zip");
        let pins = fs::read_to_string("native.sha256")?;
        let (sha256, file) = pins
            .lines()
            .filter_map(|l| l.split_once("  "))
            .find(|(_, file)| file.ends_with(&suffix))
            .ok_or_else(|| format!("native.sha256 has no {asset} download"))?;
        let version = file.trim_end_matches(&suffix);

        let stamp = dir.join(".installed");
        if fs::read_to_string(&stamp).is_ok_and(|s| s == sha256) {
            return Ok(());
        }

        let url = format!("{RELEASES}/v{version}/{file}");
        let mut zip = Vec::new();
        io::Read::read_to_end(
            &mut io::Read::take(ureq::get(&url).call()?.into_reader(), MAX_DOWNLOAD),
            &mut zip,
        )?;
        let actual: String = Sha256::digest(&zip).iter().map(|b| format!("{b:02x}")).collect();
        if actual != sha256 {
            return Err(format!("{url} does not match its checksum in native.sha256").into());
        }

        if dir.exists() {
            fs::remove_dir_all(dir)?;
        }
        fs::create_dir_all(dir)?;
        let mut zip = zip::ZipArchive::new(io::Cursor::new(zip))?;
        let mut count = 0;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i)?;
            let path = entry.name().replace('\\', "/");
            // Only the files of <rid>/publish itself, so no .dSYM bundles.
            let Some((_, name)) = format!("/{path}")
                .split_once(&format!("/{rid}/publish/"))
                .map(|(a, b)| (a.to_owned(), b.to_owned()))
            else {
                continue;
            };
            if name.is_empty() || name.contains('/') || name.ends_with(".dbg") || name.ends_with(".pdb") {
                continue;
            }
            io::copy(&mut entry, &mut fs::File::create(dir.join(name))?)?;
            count += 1;
        }
        if count == 0 {
            return Err(format!("{url} has no files for {rid}").into());
        }
        fs::write(stamp, sha256)?;
        Ok(())
    }
}
