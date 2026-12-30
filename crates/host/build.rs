//! Puts the icon in chisel.exe. The linker takes a compiled resource file, which is simple
//! enough to write here without a resource compiler.

use std::path::Path;

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;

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

    let path = Path::new(&std::env::var("OUT_DIR").unwrap()).join("chisel.res");
    std::fs::write(&path, out).unwrap();
    println!("cargo:rustc-link-arg-bins={}", path.display());
}
