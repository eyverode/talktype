//! Tareas del proyecto:
//!   cargo empaquetar [perfil] [carpeta]   deja talktype-setup.exe, su .sha256 y version.json
//!   cargo licencias                       rehace LICENCIAS-TERCEROS.txt al cambiar las dependencias
//! Empaquetar necesita VULKAN_SDK en el entorno y su carpeta Lib en LIB.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, fs};

type Res<T> = Result<T, Box<dyn Error>>;
const TARGET: &str = "x86_64-pc-windows-msvc";

fn main() -> Res<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()?;
    // Sin el prefijo \\?\, que los scripts de C++ no entienden.
    let root = PathBuf::from(root.to_string_lossy().trim_start_matches(r"\\?\"));
    let args: Vec<String> = env::args().skip(1).collect();
    let arg = |i: usize, default: &str| args.get(i).cloned().unwrap_or(default.into());
    match args.first().map(String::as_str) {
        Some("empaquetar") => package(&root, &arg(1, "rapido"), &arg(2, "dist")),
        Some("licencias") => licences(&root),
        _ => Err("uso: cargo empaquetar [perfil] [carpeta] | cargo licencias".into()),
    }
}

fn cargo(root: &Path) -> Command {
    let mut command = Command::new(env::var_os("CARGO").unwrap_or("cargo".into()));
    command.current_dir(root).env_remove("TALKTYPE_PAYLOAD");
    command
}

fn run(command: &mut Command) -> Res<()> {
    let status = command.status()?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("{command:?}: {status}").into())
}

fn output(command: &mut Command) -> Res<String> {
    let out = command.stderr(Stdio::inherit()).output()?;
    if !out.status.success() {
        return Err(format!("{command:?}: {}", out.status).into());
    }
    Ok(String::from_utf8(out.stdout)?)
}

fn package(root: &Path, profile: &str, dest: &str) -> Res<()> {
    let meta: Value = serde_json::from_str(&output(cargo(root).args([
        "metadata",
        "--format-version",
        "1",
        "--no-deps",
    ]))?)?;
    let target = meta["target_directory"]
        .as_str()
        .ok_or("sin target_directory")?;
    let bin = Path::new(target).join(if profile == "dev" { "debug" } else { profile });
    let build = |extra: &[&str], payload: Option<&Path>| {
        let mut command = cargo(root);
        command
            .args(["build", "--locked", "--profile", profile, "-p"])
            .args(extra);
        if let Some(payload) = payload {
            command.env("TALKTYPE_PAYLOAD", payload);
        }
        run(&mut command)
    };
    build(&["talktype"], None)?;
    build(&["talktype-setup", "--bin", "uninstall"], None)?;

    let payload = bin.join("carga");
    if payload.exists() {
        fs::remove_dir_all(&payload)?;
    }
    copy_dir(&root.join("app/resources"), &payload.join("resources"))?;
    for exe in ["talktype.exe", "uninstall.exe"] {
        copy_masked(&bin.join(exe), &payload.join(exe))?;
    }
    for text in ["LICENSE", "LICENCIAS-TERCEROS.txt"] {
        fs::copy(root.join(text), payload.join(text))?;
    }
    for entry in fs::read_dir(root.join("app/transcribe-libs"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "dll") {
            fs::copy(&path, payload.join(path.file_name().unwrap()))?;
        }
    }
    build(
        &[
            "talktype-setup",
            "--features",
            "payload",
            "--bin",
            "talktype-setup",
        ],
        Some(&payload),
    )?;

    let dest = root.join(dest);
    fs::create_dir_all(&dest)?;
    let setup = dest.join("talktype-setup.exe");
    copy_masked(&bin.join("talktype-setup.exe"), &setup)?;
    let bytes = fs::read(&setup)?;
    let sha: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let version = meta["packages"]
        .as_array()
        .and_then(|all| all.iter().find(|p| p["name"] == "talktype"))
        .and_then(|p| p["version"].as_str())
        .ok_or("sin versión de talktype")?;
    fs::write(
        dest.join("talktype-setup.exe.sha256"),
        format!("{sha}  talktype-setup.exe\n"),
    )?;
    fs::write(
        dest.join("version.json"),
        format!("{{\"version\":\"{version}\",\"sha256\":\"{sha}\"}}\n"),
    )?;
    println!(
        "{} · {version} · {:.1} MB",
        setup.display(),
        bytes.len() as f64 / 1e6
    );
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Res<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

/// Los mensajes de error de Rust llevan la carpeta del usuario que compila.
fn copy_masked(from: &Path, to: &Path) -> Res<()> {
    let mut bytes = fs::read(from)?;
    if let Some(home) = env::var_os("USERPROFILE") {
        mask_user(&mut bytes, home.to_str().ok_or("USERPROFILE no es UTF-8")?);
    }
    Ok(fs::write(to, bytes)?)
}

/// Tapa con «x» el nombre de usuario, sin cambiar el largo del binario.
fn mask_user(bytes: &mut [u8], home: &str) {
    let needle = format!("{home}\\").into_bytes();
    let Some(name) = home.rfind('\\').map(|i| i + 1).filter(|&i| i < home.len()) else {
        return;
    };
    let mut i = 0;
    while i + needle.len() <= bytes.len() {
        if bytes[i] == needle[0] && bytes[i..].starts_with(&needle) {
            bytes[i + name..i + home.len()].fill(b'x');
            i += needle.len();
        } else {
            i += 1;
        }
    }
}

fn licences(root: &Path) -> Res<()> {
    let meta: Value = serde_json::from_str(&output(cargo(root).args([
        "metadata",
        "--format-version",
        "1",
        "--filter-platform",
        TARGET,
    ]))?)?;
    // Solo lo que se reparte: ni esta herramienta ni lo que solo usa ella.
    let tree = output(cargo(root).args([
        "tree",
        "-p",
        "talktype",
        "-p",
        "talktype-setup",
        "-e",
        "normal",
        "--target",
        TARGET,
        "--prefix",
        "none",
        "-f",
        "{p}",
    ]))?;
    let used: HashSet<(&str, &str)> = tree
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((words.next()?, words.next()?.trim_start_matches('v')))
        })
        .collect();

    let mut packages: Vec<&Value> = meta["packages"]
        .as_array()
        .ok_or("sin paquetes")?
        .iter()
        .collect();
    packages.sort_by_key(|p| p["name"].as_str());
    // En orden de aparición, con los nombres que comparten cada texto.
    let (mut texts, mut index) = (Vec::<(String, BTreeSet<String>)>::new(), HashMap::new());
    let mut bare = Vec::new();
    for p in packages {
        let text = |key: &str| p[key].as_str().unwrap_or_default();
        if p["source"].is_null() || !used.contains(&(text("name"), text("version"))) {
            continue;
        }
        let licence = p["license"].as_str().unwrap_or("ver archivo");
        let name = format!("{} {} ({licence})", text("name"), text("version"));
        let folder = Path::new(text("manifest_path"))
            .parent()
            .ok_or("paquete sin carpeta")?;
        let files = licence_files(folder)?;
        if files.is_empty() {
            bare.push(name.clone());
        }
        for file in files {
            let body = read_text(&file)?;
            let at = *index.entry(body.clone()).or_insert_with(|| {
                texts.push((body, BTreeSet::new()));
                texts.len() - 1
            });
            texts[at].1.insert(name.clone());
        }
    }

    let rule = "=".repeat(78);
    let mut out = vec![
        "Talktype incluye material de terceros. Estos son sus avisos y licencias.".to_string(),
        String::new(),
    ];
    for (folder, only_txt) in [("licencias", false), ("app/resources/fonts", true)] {
        let mut files: Vec<PathBuf> = fs::read_dir(root.join(folder))?
            .map(|e| e.map(|e| e.path()))
            .collect::<Result<_, _>>()?;
        files.retain(|f| !only_txt || f.extension().is_some_and(|e| e == "txt"));
        files.sort();
        for f in files {
            let title = f.file_stem().unwrap().to_string_lossy().into_owned();
            out.extend([
                rule.clone(),
                title,
                rule.clone(),
                read_text(&f)?,
                String::new(),
            ]);
        }
    }
    let count = texts.len();
    for (text, names) in texts {
        out.push(rule.clone());
        out.extend(names);
        out.extend([rule.clone(), text, String::new()]);
    }
    let missing = bare.len();
    if missing > 0 {
        let title = "Sin archivo de licencia en su paquete; se usan con la licencia que declaran:";
        out.extend([rule.clone(), title.into()]);
        out.extend(bare);
        out.push(String::new());
    }
    fs::write(root.join("LICENCIAS-TERCEROS.txt"), out.join("\n"))?;
    println!(
        "{} paquetes, {count} textos, {missing} sin archivo",
        used.len()
    );
    Ok(())
}

fn licence_files(folder: &Path) -> Res<Vec<PathBuf>> {
    const NAMES: [&str; 5] = ["LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE"];
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_uppercase();
        if entry.file_type()?.is_file() && NAMES.iter().any(|n| name.starts_with(n)) {
            files.push(entry.path());
        }
    }
    files.sort();
    Ok(files)
}

fn read_text(path: &Path) -> Res<String> {
    let text = String::from_utf8_lossy(&fs::read(path)?).replace("\r\n", "\n");
    Ok(text.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::mask_user;

    #[test]
    fn the_user_name_is_hidden_and_the_length_kept() {
        let mut bytes = br"a C:\Users\ana\.cargo\x C:\Users\anabel\y C:\Users\ana".to_vec();
        let before = bytes.len();
        mask_user(&mut bytes, r"C:\Users\ana");
        assert_eq!(bytes.len(), before);
        assert_eq!(
            &bytes[..],
            br"a C:\Users\xxx\.cargo\x C:\Users\anabel\y C:\Users\ana"
        );
    }
}
