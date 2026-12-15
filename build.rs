use std::env;
use std::fs;
use std::path::PathBuf;

/// Generador puro en Rust de un objeto COFF (.rsrc) para Windows (x86_64 / x86)
/// que embebe assets/icon.ico (RT_ICON + RT_GROUP_ICON ID 1) y app.manifest (RT_MANIFEST ID 1)
/// sin depender de windres.exe, rc.exe ni crates externos.
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let ico_bytes = fs::read("assets/icon.ico").expect("No se pudo leer assets/icon.ico");
    let manifest_bytes = fs::read("app.manifest").expect("No se pudo leer app.manifest");

    let (icon_images, group_icon_data) = parse_ico(&ico_bytes);

    // Árbol de recursos: Vec<(type_id, Vec<(res_id, data)>)> ordenado por ID ascendente
    let mut rt_icons: Vec<(u32, Vec<u8>)> = Vec::with_capacity(icon_images.len());
    for (idx, img) in icon_images.into_iter().enumerate() {
        rt_icons.push(((idx + 1) as u32, img));
    }

    let resources: Vec<(u32, Vec<(u32, Vec<u8>)>)> = vec![
        (3, rt_icons),                      // RT_ICON
        (14, vec![(1, group_icon_data)]),   // RT_GROUP_ICON (ID 1 = ícono principal del .exe)
        (24, vec![(1, manifest_bytes)]),    // RT_MANIFEST (ID 1 = manifiesto de la aplicación)
    ];

    let is_x64 = env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64");
    let coff = build_coff_rsrc(&resources, is_x64);

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR no definido"));
    let obj_path = out_dir.join("k380fnlockr_res.o");
    fs::write(&obj_path, coff).expect("No se pudo escribir k380fnlockr_res.o");

    println!("cargo:rustc-link-arg={}", obj_path.display());
}

fn read_u16(buf: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([buf[off], buf[off + 1]])
}

fn read_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]])
}

fn parse_ico(ico: &[u8]) -> (Vec<Vec<u8>>, Vec<u8>) {
    assert!(ico.len() >= 6, "assets/icon.ico inválido");
    let res_type = read_u16(ico, 2);
    let count = read_u16(ico, 4) as usize;
    assert!(res_type == 1 && count > 0, "assets/icon.ico no contiene íconos válidos");

    let mut group = Vec::with_capacity(6 + count * 14);
    group.extend_from_slice(&0u16.to_le_bytes()); // idReserved
    group.extend_from_slice(&1u16.to_le_bytes()); // idType = 1
    group.extend_from_slice(&(count as u16).to_le_bytes());

    let mut images = Vec::with_capacity(count);
    for i in 0..count {
        let entry_off = 6 + i * 16;
        let width = ico[entry_off];
        let height = ico[entry_off + 1];
        let color_count = ico[entry_off + 2];
        let reserved = ico[entry_off + 3];
        let planes = read_u16(ico, entry_off + 4);
        let bit_count = read_u16(ico, entry_off + 6);
        let bytes_in_res = read_u32(ico, entry_off + 8);
        let image_offset = read_u32(ico, entry_off + 12) as usize;

        let end = image_offset + bytes_in_res as usize;
        assert!(end <= ico.len(), "Imagen {} fuera de rango en icon.ico", i);
        images.push(ico[image_offset..end].to_vec());

        // GRPICONDIRENTRY (14 bytes)
        group.push(width);
        group.push(height);
        group.push(color_count);
        group.push(reserved);
        group.extend_from_slice(&planes.to_le_bytes());
        group.extend_from_slice(&bit_count.to_le_bytes());
        group.extend_from_slice(&bytes_in_res.to_le_bytes());
        group.extend_from_slice(&((i + 1) as u16).to_le_bytes()); // nID
    }

    (images, group)
}

fn push_u16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_dir_header(out: &mut Vec<u8>, num_id_entries: u16) {
    push_u32(out, 0); // Characteristics
    push_u32(out, 0); // TimeDateStamp
    push_u16(out, 0); // MajorVersion
    push_u16(out, 0); // MinorVersion
    push_u16(out, 0); // NumberOfNamedEntries
    push_u16(out, num_id_entries);
}

fn align4(out: &mut Vec<u8>) {
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

fn build_coff_rsrc(resources: &[(u32, Vec<(u32, Vec<u8>)>)], is_x64: bool) -> Vec<u8> {
    let total_types = resources.len();
    let total_ids: usize = resources.iter().map(|(_, items)| items.len()).sum();

    // Calcular tamaños exactos de cada nivel del árbol .rsrc
    let root_size = 16 + total_types * 8;
    let level2_size: usize = resources.iter().map(|(_, items)| 16 + items.len() * 8).sum();
    let level3_size = total_ids * (16 + 8); // 1 entrada de idioma (0x0409) por cada ID
    let data_entries_offset = root_size + level2_size + level3_size;
    let raw_data_start = data_entries_offset + total_ids * 16;

    let mut rsrc = Vec::with_capacity(raw_data_start + 16384);

    // Nivel 1: directorio raíz (Tipos)
    write_dir_header(&mut rsrc, total_types as u16);
    let mut cur_l2 = root_size;
    for (type_id, items) in resources {
        push_u32(&mut rsrc, *type_id);
        push_u32(&mut rsrc, (cur_l2 as u32) | 0x8000_0000);
        cur_l2 += 16 + items.len() * 8;
    }

    // Nivel 2: directorios de IDs por cada Tipo
    let mut cur_l3 = root_size + level2_size;
    for (_, items) in resources {
        write_dir_header(&mut rsrc, items.len() as u16);
        for (res_id, _) in items {
            push_u32(&mut rsrc, *res_id);
            push_u32(&mut rsrc, (cur_l3 as u32) | 0x8000_0000);
            cur_l3 += 24;
        }
    }

    // Nivel 3: directorios de idioma (0x0409) apuntando a IMAGE_RESOURCE_DATA_ENTRY
    let mut cur_data_entry = data_entries_offset;
    for (_, items) in resources {
        for _ in items {
            write_dir_header(&mut rsrc, 1);
            push_u32(&mut rsrc, 0x0409); // LANG_ENGLISH_US (estándar neutro para Win32)
            push_u32(&mut rsrc, cur_data_entry as u32);
            cur_data_entry += 16;
        }
    }

    // Reservar espacio para IMAGE_RESOURCE_DATA_ENTRY y recolectar datos + relocations
    assert_eq!(rsrc.len(), data_entries_offset);
    let mut relocations: Vec<u32> = Vec::with_capacity(total_ids);
    let mut raw_blob: Vec<u8> = Vec::new();

    for (_, items) in resources {
        for (_, data) in items {
            let entry_off = rsrc.len() as u32;
            relocations.push(entry_off);

            let data_rva_in_section = (raw_data_start + raw_blob.len()) as u32;
            push_u32(&mut rsrc, data_rva_in_section); // OffsetToData (ajustado por relocation)
            push_u32(&mut rsrc, data.len() as u32);   // Size
            push_u32(&mut rsrc, 0);                   // CodePage
            push_u32(&mut rsrc, 0);                   // Reserved

            raw_blob.extend_from_slice(data);
            align4(&mut raw_blob);
        }
    }

    assert_eq!(rsrc.len(), raw_data_start);
    rsrc.extend_from_slice(&raw_blob);
    align4(&mut rsrc);

    // Construir archivo objeto COFF completo
    let raw_data_ptr: u32 = 20 + 40;
    let reloc_ptr: u32 = raw_data_ptr + rsrc.len() as u32;
    let symtab_ptr: u32 = reloc_ptr + (relocations.len() as u32) * 10;

    let mut coff = Vec::with_capacity(symtab_ptr as usize + 32);

    // 1. IMAGE_FILE_HEADER (20 bytes)
    push_u16(&mut coff, if is_x64 { 0x8664 } else { 0x014C }); // Machine
    push_u16(&mut coff, 1);                                    // NumberOfSections
    push_u32(&mut coff, 0);                                    // TimeDateStamp
    push_u32(&mut coff, symtab_ptr);                           // PointerToSymbolTable
    push_u32(&mut coff, 1);                                    // NumberOfSymbols
    push_u16(&mut coff, 0);                                    // SizeOfOptionalHeader
    push_u16(&mut coff, if is_x64 { 0 } else { 0x0100 });       // Characteristics

    // 2. IMAGE_SECTION_HEADER ".rsrc" (40 bytes)
    coff.extend_from_slice(b".rsrc\0\0\0");
    push_u32(&mut coff, 0);                   // VirtualSize
    push_u32(&mut coff, 0);                   // VirtualAddress
    push_u32(&mut coff, rsrc.len() as u32);   // SizeOfRawData
    push_u32(&mut coff, raw_data_ptr);        // PointerToRawData
    push_u32(&mut coff, reloc_ptr);           // PointerToRelocations
    push_u32(&mut coff, 0);                   // PointerToLinenumbers
    push_u16(&mut coff, relocations.len() as u16); // NumberOfRelocations
    push_u16(&mut coff, 0);                   // NumberOfLinenumbers
    push_u32(&mut coff, 0x4000_0040);         // IMAGE_SCN_CNT_INITIALIZED_DATA | IMAGE_SCN_MEM_READ

    // 3. Raw data de .rsrc
    coff.extend_from_slice(&rsrc);

    // 4. Relocations (10 bytes cada una)
    let reloc_type: u16 = if is_x64 { 0x0003 } else { 0x0007 }; // ADDR32NB / DIR32NB
    for rva in relocations {
        push_u32(&mut coff, rva); // VirtualAddress
        push_u32(&mut coff, 0);   // SymbolTableIndex (símbolo 0 = ".rsrc")
        push_u16(&mut coff, reloc_type);
    }

    // 5. Symbol Table (1 símbolo: ".rsrc", 18 bytes)
    coff.extend_from_slice(b".rsrc\0\0\0");
    push_u32(&mut coff, 0); // Value
    push_u16(&mut coff, 1); // SectionNumber (1-based)
    push_u16(&mut coff, 0); // Type
    coff.push(3);           // StorageClass = IMAGE_SYM_CLASS_STATIC
    coff.push(0);           // NumberOfAuxSymbols

    // 6. String Table vacía (4 bytes = longitud 4)
    push_u32(&mut coff, 4);

    coff
}
