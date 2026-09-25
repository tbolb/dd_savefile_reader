//! Integration tests for the `.dun` serializer, using only the public API.
//!
//! `tests/data/small.dun` is a trimmed save (1 hero, no equipment, 5 beaten
//! levels, a `b"TRAILING"` unparsed tail).

use savefile_dumper::{
    EquipmentInfo, FieldKind, ItemLocation, Primitive, SaveFile, SaveFileDeserialize,
    SaveFileSerialize, SaveFileVisit, SaveString, StringEncoding, WeaponBonus, decompress,
};
use std::io::Cursor;

const FIXTURE: &[u8] = include_bytes!("data/small.dun");

/// Decompressing a serialized save must reproduce the original payload exactly.
#[test]
fn payload_round_trip_is_byte_exact() {
    let (_, payload, _) = decompress(FIXTURE).expect("fixture should decompress");

    let save = SaveFile::from_bytes(FIXTURE).expect("fixture should parse");
    let repacked = save.to_bytes().expect("serialization should succeed");

    let (_, payload2, _) = decompress(&repacked).expect("repacked file should decompress");
    assert_eq!(
        payload2, payload,
        "decompressed payload changed across a parse/serialize round-trip"
    );
}

/// A serialized save must be valid (CRC checked on reload) and reparse equal.
#[test]
fn file_level_round_trip_and_crc() {
    let save = SaveFile::from_bytes(FIXTURE).expect("fixture should parse");
    let repacked = save.to_bytes().expect("serialization should succeed");

    // `from_bytes` verifies the CRC, proving it was rewritten.
    let reparsed = SaveFile::from_bytes(&repacked).expect("repacked file should reparse");

    assert_eq!(
        format!("{:#?}", save.info()),
        format!("{:#?}", reparsed.info()),
        "reparsed info differs from the original"
    );
    assert_eq!(
        save.unparsed_data(),
        reparsed.unparsed_data(),
        "unparsed data was not preserved"
    );
}

/// Modifying one field must change exactly that field, leaving the rest and the
/// unparsed tail untouched.
#[test]
fn modification_isolation() {
    let mut save = SaveFile::from_bytes(FIXTURE).expect("fixture should parse");

    let index = 0;
    let before = save.info().beaten_levels[index].difficulty_mask;
    // "nightmare hardcore" bit in the high half of the mask.
    let hardcore = 1 << 10;
    let after = before | hardcore;

    save.info_mut().beaten_levels[index].difficulty_mask = after;

    let repacked = save.to_bytes().expect("serialization should succeed");
    let reparsed = SaveFile::from_bytes(&repacked).expect("repacked file should reparse");

    assert_eq!(
        reparsed.info().beaten_levels[index].difficulty_mask,
        after,
        "the modified mask did not survive the round-trip"
    );

    // Everything else should be identical to the modified in-memory value.
    let mut expected = save.info().clone();
    expected.beaten_levels[index].difficulty_mask = after;
    assert_eq!(
        format!("{:#?}", expected),
        format!("{:#?}", reparsed.info()),
        "a field other than the modified mask changed"
    );

    assert_eq!(
        reparsed.unparsed_data(),
        b"TRAILING",
        "unparsed data was not preserved after modification"
    );
}

/// An all-zero buffer is a valid serialized item: zero-length strings, false
/// flags and no variable-length fields.
fn blank_equipment() -> EquipmentInfo {
    const ENOUGH_ZERO_BYTES: usize = 4096;
    EquipmentInfo::deserialize(&mut Cursor::new(vec![0u8; ENOUGH_ZERO_BYTES]))
        .expect("zeroed bytes should parse as equipment")
}

fn payload(save: &SaveFile) -> Vec<u8> {
    let bytes = save.to_bytes().expect("serialization should succeed");
    decompress(&bytes)
        .expect("repacked file should decompress")
        .1
}

fn string_from_bytes(bytes: &[u8]) -> SaveString {
    SaveString::deserialize(&mut Cursor::new(bytes)).expect("string bytes should parse")
}

fn string_to_bytes(string: &SaveString) -> Vec<u8> {
    let mut out = Vec::new();
    string.serialize(&mut out).expect("string should serialize");
    out
}

#[test]
fn set_stat_bias_round_trip() {
    let mut save = SaveFile::from_bytes(FIXTURE).expect("fixture should parse");
    save.info_mut().box_equipments.push(blank_equipment());
    let location = ItemLocation::Box(0);

    let item = save.equipment_mut(location).unwrap();
    item.set_stat(3, -229);
    item.set_stat(4, 604);
    item.set_damage_reduction(1, -20);
    item.set_weapon_bonus(WeaponBonus::Blocking, 5);
    // Values from notes: -229 is stored as 0xffffff9a, 604 as 0x2db.
    assert_eq!(item.stat_modifiers[3], -102);
    assert_eq!(item.stat_modifiers[4], 0x2db);
    assert_eq!(item.stat(0), -127, "raw 0 must read back unbiased");

    let reparsed =
        SaveFile::from_bytes(&save.to_bytes().unwrap()).expect("edited save should parse");
    let item = reparsed.equipment(location).unwrap();
    assert_eq!(item.stat(3), -229);
    assert_eq!(item.stat(4), 604);
    assert_eq!(item.damage_reduction(1), -20);
    assert_eq!(item.weapon_bonus(WeaponBonus::Blocking), 5);
}

#[test]
fn utf16_string_preserved() {
    // "Hé" as UTF-16 with NUL terminator; length -3 marks UTF-16.
    let raw = [0xfd, 0xff, 0xff, 0xff, b'H', 0, 0xe9, 0, 0, 0];
    let string = string_from_bytes(&raw);
    assert_eq!(string.as_str(), "H\u{e9}");
    assert_eq!(string.encoding(), StringEncoding::Utf16);
    assert_eq!(
        string_to_bytes(&string),
        raw,
        "an unedited string must keep its bytes"
    );
}

#[test]
fn blank_string_variants_preserved() {
    let zero_length = [0, 0, 0, 0];
    let nul_only = [1, 0, 0, 0, 0];
    let space = [2, 0, 0, 0, b' ', 0];
    for raw in [&zero_length[..], &nul_only, &space] {
        let mut string = string_from_bytes(raw);
        assert_eq!(string.non_blank(), None);
        let text = string.as_str().to_owned();
        string.set(text).unwrap();
        assert_eq!(
            string_to_bytes(&string),
            raw,
            "setting the same text must keep the bytes"
        );
    }
}

#[test]
fn edited_string_reencoded() {
    let raw = [0xfd, 0xff, 0xff, 0xff, b'H', 0, b'i', 0, 0, 0];
    let mut string = string_from_bytes(&raw);
    string.set("Hey").unwrap();
    assert_eq!(
        string.encoding(),
        StringEncoding::Cp1252,
        "ASCII text is written as CP1252"
    );
    assert_eq!(string_to_bytes(&string), [4, 0, 0, 0, b'H', b'e', b'y', 0]);

    string.set("").unwrap();
    assert_eq!(string_to_bytes(&string), [0, 0, 0, 0]);

    let mut save = SaveFile::from_bytes(FIXTURE).expect("fixture should parse");
    let old_len = save.info().heroes[0].hero_info.hero_name.as_str().len() as i32;
    save.info_mut().heroes[0]
        .hero_info
        .hero_name
        .set("Renamed")
        .unwrap();
    let reparsed =
        SaveFile::from_bytes(&save.to_bytes().unwrap()).expect("edited save should parse");
    assert_eq!(
        reparsed.info().heroes[0].hero_info.hero_name.as_str(),
        "Renamed"
    );
    // `data_size` is recomputed on write to cover the longer name.
    save.info_mut().data_size += "Renamed".len() as i32 - old_len;
    assert_eq!(
        format!("{:#?}", save.info()),
        format!("{:#?}", reparsed.info()),
        "only the renamed field may change"
    );
}

/// CP1252 cannot represent every character, but the format picks the encoding
/// per string, so such text is written as UTF-16 instead of being rejected.
#[test]
fn cp1252_unrepresentable_string_written_as_utf16() {
    let mut string = string_from_bytes(&[3, 0, 0, 0, b'H', b'i', 0]);
    let text = "\u{2603} snow \u{1f600}";
    string.set(text).unwrap();
    assert_eq!(string.encoding(), StringEncoding::Utf16);

    let bytes = string_to_bytes(&string);
    let reparsed = string_from_bytes(&bytes);
    assert_eq!(reparsed.as_str(), text);
    assert_eq!(reparsed.encoding(), StringEncoding::Utf16);
}

#[test]
fn nul_in_string_rejected() {
    let mut string = string_from_bytes(&[0, 0, 0, 0]);
    assert!(string.set("a\0b").is_err());
    assert_eq!(string.as_str(), "");
}

#[test]
fn visitor_set_changes_only_the_edited_field() {
    let mut save = SaveFile::from_bytes(FIXTURE).expect("fixture should parse");
    let original = payload(&save);

    let path = "options.fixed_size_options.gamma";
    let Primitive::F32(gamma) = save.info().get(path).unwrap() else {
        panic!("{path} should be an f32");
    };
    let new_gamma = gamma + 1.0;
    save.info_mut()
        .set(path, Primitive::F32(new_gamma))
        .unwrap();
    assert_eq!(save.info().get(path).unwrap(), Primitive::F32(new_gamma));

    let edited = payload(&save);
    assert_eq!(edited.len(), original.len());
    let changed: Vec<usize> = (0..original.len())
        .filter(|&i| original[i] != edited[i])
        .collect();
    let offset = edited
        .windows(4)
        .position(|w| w == new_gamma.to_le_bytes())
        .expect("new gamma should be in the payload");
    assert!(!changed.is_empty());
    assert!(
        changed.iter().all(|&i| (offset..offset + 4).contains(&i)),
        "bytes outside the edited f32 changed: {changed:?}"
    );

    save.info_mut().set(path, Primitive::F32(gamma)).unwrap();
    assert_eq!(
        payload(&save),
        original,
        "restoring the value must restore the bytes"
    );
}

#[test]
fn visitor_paths_and_errors() {
    let mut save = SaveFile::from_bytes(FIXTURE).expect("fixture should parse");
    save.info_mut().box_equipments.push(blank_equipment());
    let info = save.info_mut();

    info.set("box_equipments[0].stat_modifiers[5]", Primitive::I32(42))
        .unwrap();
    assert_eq!(info.box_equipments[0].stat_modifiers[5], 42);
    info.set(
        "heroes[0].hero_info.hero_name",
        Primitive::Str("Visited".into()),
    )
    .unwrap();
    assert_eq!(info.heroes[0].hero_info.hero_name.as_str(), "Visited");

    assert!(
        info.set("box_equipments[0].level", Primitive::I8(1))
            .is_err(),
        "type mismatch"
    );
    assert!(
        info.get("box_equipments[1].level").is_err(),
        "index out of range"
    );
    assert!(info.get("heroes[0].no_such_field").is_err());
    assert!(info.get("heroes").is_err(), "a list has no primitive value");
    assert_eq!(info.at("heroes").unwrap().kind(), FieldKind::Vec);
}

#[test]
fn visitor_walk_enumerates_every_leaf() {
    let save = SaveFile::from_bytes(FIXTURE).expect("fixture should parse");
    let info = save.info();

    let mut leaves = Vec::new();
    info.walk(&mut |path, node| {
        if let Some(value) = node.primitive() {
            leaves.push((path.to_owned(), value));
        }
    });

    assert_eq!(leaves[0], ("save_version".to_owned(), Primitive::I32(0)));
    assert!(
        leaves
            .iter()
            .any(|(path, _)| path == "heroes[0].hero_info.hero_name")
    );
    for (path, value) in &leaves {
        assert_eq!(
            &info.get(path).unwrap(),
            value,
            "walk path {path} must resolve via get"
        );
    }
}

#[test]
fn equipment_locations_resolve() {
    let mut save = SaveFile::from_bytes(FIXTURE).expect("fixture should parse");
    let info = save.info_mut();
    info.heroes[0].equipments.push(blank_equipment());
    info.box_equipments.push(blank_equipment());
    info.floor_equipments.push(blank_equipment());

    let locations: Vec<ItemLocation> = info.all_equipment().map(|(location, _)| location).collect();
    assert_eq!(
        locations,
        [
            ItemLocation::Hero(0, 0),
            ItemLocation::Box(0),
            ItemLocation::Floor(0)
        ]
    );
    for location in locations {
        assert!(info.equipment(location).is_some());
        assert_eq!(info.at(&location.path()).unwrap().kind(), FieldKind::Struct);
    }
    assert!(info.equipment(ItemLocation::ShopEntry(0)).is_none());
}

#[test]
fn display_fields_fall_back_to_template_defaults() {
    let mut item = blank_equipment();
    item.equipment_template
        .set("HolidayWeapon_Archetypes.Monk.HeroEquipment_DreidleSpear")
        .unwrap();
    assert_eq!(item.display_name(), Some("Spear of Light "));
    assert_eq!(item.forger_name(), Some("Unknown"));
    assert_eq!(
        item.display_description(),
        Some("It burned brightly for 8 days... adds Heroic Fire Damage.")
    );

    item.user_equipment_name.set("Mine").unwrap();
    assert_eq!(item.display_name(), Some("Mine"));
    assert_eq!(
        item.user_equipment_name.as_str(),
        "Mine",
        "raw field is not normalized"
    );
}
