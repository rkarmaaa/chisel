//! Puts the icon, the name and the version in chisel.exe. The linker takes a compiled resource file, which is simple
//! enough to write here without a resource compiler.

use std::path::Path;

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;

fn resource(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for n in [0xffff, kind, 0xffff, id] {
        out.extend(n.to_le_bytes());
    }
    // Data version, memory flags, language, version, characteristics.
    out.extend([0; 16]);
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
}

/// A block of version information: its size, the size and type of its value, a name, then the rest.
fn block(name: &str, value: &[u8], text: bool, inside: &[Vec<u8>]) -> Vec<u8> {
    let length = if text { value.len() / 2 } else { value.len() };
    let mut out = vec![0, 0];
    out.extend((length as u16).to_le_bytes());
    out.extend(u16::from(text).to_le_bytes());
    out.extend(utf16(name));
    for part in std::iter::once(value).chain(inside.iter().map(Vec::as_slice)) {
        out.resize(out.len().next_multiple_of(4), 0);
        out.extend(part);
    }
    let size = out.len() as u16;
    out[..2].copy_from_slice(&size.to_le_bytes());
    out
}

fn utf16(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

/// What Windows shows in the file's properties and in Task Manager.
fn version() -> Vec<u8> {
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let n: Vec<u32> = version.split('.').map(|n| n.parse().unwrap_or(0)).collect();
    let (high, low) = (n[0] << 16 | n[1], n[2] << 16);
    // Signature, structure version, file and product version, flags, Windows, a program.
    let fixed = [0xfeef_04bd, 0x1_0000, high, low, high, low, 0x3f, 0, 0x4_0004, 1, 0, 0, 0u32];
    let fixed: Vec<u8> = fixed.into_iter().flat_map(u32::to_le_bytes).collect();
    let name = if std::env::var_os("CARGO_CFG_DEBUG_ASSERTIONS").is_some() { "Chisel (Dev)" } else { "Chisel" };
    let strings = [
        ("CompanyName", "rkarmaaa"),
        ("FileDescription", name),
        ("FileVersion", &version),
        ("LegalCopyright", "© 2026 rkarmaaa, MIT license"),
        ("OriginalFilename", "chisel.exe"),
        ("ProductName", name),
        ("ProductVersion", &version),
    ];
    let strings: Vec<_> = strings.iter().map(|(k, v)| block(k, &utf16(v), true, &[])).collect();
    // US English in Unicode.
    let table = block("StringFileInfo", &[], true, &[block("040904b0", &[], true, &strings)]);
    let translation = block("VarFileInfo", &[], true, &[block("Translation", &[0x09, 0x04, 0xb0, 0x04], false, &[])]);
    block("VS_VERSION_INFO", &fixed, false, &[table, translation])
}

fn main() {
    println!("cargo:rerun-if-changed=chisel.ico");
    let ico = std::fs::read("chisel.ico").expect("chisel.ico");
    let int = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;

    let mut out = vec![];
    resource(&mut out, 0, 0, &[]);
    // The group is the .ico header, with ids in place of file offsets.
    let mut group = ico[..6].to_vec();
    for i in 0..ico[4] as usize {
        let entry = 6 + i * 16;
        let (size, offset) = (int(entry + 8), int(entry + 12));
        let id = i as u16 + 1;
        resource(&mut out, RT_ICON, id, &ico[offset..offset + size]);
        group.extend(&ico[entry..entry + 12]);
        group.extend(id.to_le_bytes());
    }
    resource(&mut out, RT_GROUP_ICON, 1, &group);
    resource(&mut out, RT_VERSION, 1, &version());

    let path = Path::new(&std::env::var("OUT_DIR").unwrap()).join("chisel.res");
    std::fs::write(&path, out).unwrap();
    println!("cargo:rustc-link-arg-bins={}", path.display());

    // Only updates, the editor and the genie effect need these: the light mode, which goes on all day, never loads them.
    for dll in ["winhttp.dll", "bcrypt.dll", "dwmapi.dll", "dcomp.dll"] {
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{dll}");
    }
    println!("cargo:rustc-link-arg-bins=delayimp.lib");
}
