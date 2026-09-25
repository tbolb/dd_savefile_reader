use crate::{SaveFileDeserialize, SaveFileSerialize, SaveString};
use anyhow::Result;
use savefile_dumper_macro::{SaveFileDeserialize, SaveFileSerialize, SaveFileVisit};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::sync::LazyLock;

const MAX_CORES: usize = 40;
const MAX_ACHIEVEMENTS: usize = 500;
pub const MAX_DAMAGEREDUCTIONS: usize = 4;
pub const MAX_LEVELUP_STATS: usize = 11;
const MAX_BUFF_SLOTS: usize = 10;
const MAX_FEATURE_SLOTS: usize = 10;
const MAX_TUTORIAL_SETS: usize = 10;

#[derive(Debug, Copy, Clone, PartialEq, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct LinearColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct SearchFilterSettings {
    pub level_indices_to_filter: Vec<i32>,
    pub difficulties_to_filter: Vec<i32>,
    pub filter_challenge_missions: i8,
    pub filter_campaign_missions: i8,
    pub filter_pure_strategy: i8,
    pub filter_infinite_build: i8,
    pub filter_infinite_waves: i8,

    pub filter_host_class: i8,
    pub filter_host_level: i8,
    pub filter_host_level_start: i8,
    pub filter_host_level_end: i8,
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct OptionsFixedStruct {
    pub auto_show_level_up: bool,
    pub allow_friendly_fire: bool,
    pub use_gamepad: bool,
    pub auto_adjust_camera_for_phase: bool,

    pub show_tutorials: bool,
    pub shown_tutorials: [i32; MAX_TUTORIAL_SETS],

    pub volume_sfx: f32,
    pub volume_music: f32,

    pub voice_play_volume: f32,
    pub voice_capture_volume: f32,
    pub push_to_talk: bool,
    pub incoming_voice: bool,
    pub outgoing_voice: bool,

    pub gamma: f32,
    pub saturation_intensity: f32,
    pub ui_scale_percent: f32,

    pub post_processing: bool,

    pub show_floating_damage_numbers: bool,
    pub right_stick_turns_camera_scheme: bool,
    pub invert_camera_pitch: bool,
    pub swap_triggers_and_buttons: bool,
    pub full_screen: bool,
    pub split_screen_config: i8,
    pub current_difficulty: i8,
    pub lobby_item_lock: bool,
    pub default_chase_camera: bool,
    pub default_camera_target_distance: f32,
    pub default_placing_tower_camera_distance: f32,
    pub mouse_camera_rotation_speed: f32,
    pub item_quality_filter: i32,
    pub hide_accessory: bool,
    pub enable_outline_effect: bool,

    pub graphics_quality: i8,

    pub frame_rate_limit: f32,

    pub inventory_sorting_filter: i8,

    pub minimum_level: i32,

    pub saved_login_info: bool,
    pub custom_game_meta_flags: Vec<i8>,

    pub custome_unlocks: Vec<i32>,
    pub hero_unlocks: Vec<i32>,
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct OptionsInfo {
    pub fixed_size_options: OptionsFixedStruct,
    pub resolution: SaveString,

    pub last_level_tag: SaveString,

    pub username: SaveString,
    pub password: SaveString,

    pub search_filters: SearchFilterSettings,
    pub installed_dlc_equipments: Vec<i32>,
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct HeroInfo {
    pub is_initialized: bool,

    pub hero_health_modifier: i32,
    pub hero_speed_modifier: i32,
    pub hero_damage_modifier: i32,
    pub hero_casting_modifier: i32,

    pub hero_ability_one_modifier: i32,
    pub hero_ability_two_modifier: i32,

    pub hero_defense_health_modifier: i32,
    pub hero_defense_attack_rate_modifier: i32,
    pub hero_defense_damage_modifier: i32,
    pub hero_defense_area_of_effect_modifier: i32,

    pub hero_level: i32,
    pub hero_experience: i32,
    pub mana_power: i32,

    pub guid1: i32,
    pub guid2: i32,
    pub guid3: i32,
    pub guid4: i32,

    pub current_costume_index: i32,
    pub c1: LinearColor,
    pub c2: LinearColor,
    pub c3: LinearColor,

    pub did_respec: i8,
    pub gave_exp_bonus: i8,
    pub allow_rename: i8,
    pub hero_name: SaveString,
    pub hero_template: SaveString,

    pub hot_key_action_one: SaveString,
    pub hot_key_action_two: SaveString,
    pub hot_key_action_three: SaveString,
    pub hot_key_action_four: SaveString,
    pub hot_key_action_five: SaveString,
    pub hot_key_action_six: SaveString,
    pub hot_key_action_seven: SaveString,
    pub hot_key_action_eight: SaveString,
    pub hot_key_action_nine: SaveString,
    pub hot_key_action_ten: SaveString,

    pub equipment_count: i32,
}

#[derive(Debug, Clone, PartialEq, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct EquipmentInfo {
    pub is_initialized: bool,

    pub damage_reduction_index: [i8; MAX_DAMAGEREDUCTIONS],
    pub damage_reduction_percentage: [i8; MAX_DAMAGEREDUCTIONS],
    pub stat_modifiers: [i32; MAX_LEVELUP_STATS],
    pub spawn_stat_modifiers: [i32; MAX_LEVELUP_STATS],

    pub weapon_damage_bonus: i32,
    pub weapon_number_of_projectiles_bonus: i8,
    pub weapon_speed_of_projectiles_bonus: i32,
    pub weapon_additional_damage_type_index: i8,
    pub weapon_additional_damage_amount: i32,
    pub weapon_draw_scale_multiplier: f32,
    pub weapon_swing_speed_multiplier: f32,
    pub level: i32,
    pub stored_mana: i32,
    pub spawn_quality: f32,
    pub spawn_randomizer_multiplier: f32,

    pub weapon_blocking_bonus: i8,
    pub weapon_alt_damage_bonus: i32,
    pub weapon_clip_ammo_bonus: i32,
    pub weapon_reload_speed_bonus: i8,
    pub weapon_knockback_bonus: i8,
    pub weapon_charge_speed_bonus: i8,
    pub weapon_shots_per_second_bonus: i8,

    pub name_index_base: i8,
    pub name_index_damage_reduction: i8,
    pub name_index_quality_descriptor: i8,

    pub primary_color_set: i8,
    pub secondary_color_set: i8,

    pub equipment_id_1: i32,
    pub equipment_id_2: i32,

    pub minimum_sell_worth: i32,
    pub maximum_sell_worth: i32,
    pub max_equipment_level: i32,

    pub dropped_location_x: i32,
    pub dropped_location_y: i32,
    pub dropped_location_z: i32,

    pub can_be_upgraded: i8,
    pub allow_renaming_at_max_upgrade: i8,

    pub cant_be_dropped: i8,
    pub cant_be_sold: i8,
    pub auto_lock_in_item_box: i8,
    pub did_onetime_effect: i8,
    pub is_locked: i8,
    pub manual_lr: i8,

    pub primary_color_override: LinearColor,
    pub secondary_color_override: LinearColor,

    pub user_equipment_name: SaveString,
    pub user_forger_name: SaveString,
    pub description: SaveString,
    pub equipment_template: SaveString,
    pub equipment_timestamp: SaveString,

    pub folder_id: i32,
    pub is_secondary: bool,

    pub stat_equipment_ids: [i32; MAX_BUFF_SLOTS],
    pub stat_equipment_tiers: [i32; MAX_BUFF_SLOTS],

    pub quality_beam_color_override: LinearColor,
    pub equipment_feature_string: SaveString,

    pub hide_quality_descriptors: i8,
    pub equipment_feature_byte1: i8,
    pub equipment_feature_byte2: i8,

    pub feature_array: [i32; MAX_FEATURE_SLOTS],
}

#[derive(Debug, Clone, PartialEq, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct ShopSetSaveInfo {
    pub shop_equipment: Vec<EquipmentInfo>,
}

#[derive(Debug, Clone, PartialEq, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct PlayerShopEntrySaveInfo {
    pub equipment: EquipmentInfo,
    pub sell_amount: i32,
}

#[derive(Debug, Clone, PartialEq, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct ItemFolder {
    pub parent_id: i32,
    pub folder_id: i32,
    pub folder_name: SaveString,
    pub tag: bool,
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct Hero {
    pub hero_info: HeroInfo,
    pub equipments: Vec<EquipmentInfo>,
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct AchievementInfo {
    pub achievements: [i8; MAX_ACHIEVEMENTS],
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct CoreUnlockInfo {
    pub core_unlocks: [i8; MAX_CORES],
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct CrystalCoreOptions {
    pub core_index: i32,
    pub color_1: LinearColor,
    pub color_2: LinearColor,
    pub color_3: LinearColor,
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct LevelProgressInfo {
    pub campaign_tag: SaveString,
    pub difficulty_mask: i32,
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct ItemBoxInfo {
    pub stored_mana: i32,
    pub high_info_stored_mana: [i32; 3],
}

#[derive(Debug, Clone, SaveFileDeserialize, SaveFileSerialize, SaveFileVisit)]
pub struct SaveFileInfo {
    /// Distinct from the container version at file offset 0; observed to always be 0.
    pub save_version: i32,
    /// Bytes of serialized save after this 8-byte prefix, recomputed by
    /// [`crate::SaveFile::to_bytes`]. Anything past it is kept verbatim in
    /// [`crate::SaveFile::unparsed_data`].
    pub data_size: i32,
    pub options: OptionsInfo,
    pub heroes: Vec<Hero>,
    pub achievements: AchievementInfo,
    pub core_info: CoreUnlockInfo,
    pub core_options: CrystalCoreOptions,
    pub beaten_levels: Vec<LevelProgressInfo>,
    pub unlocked_levels: Vec<LevelProgressInfo>,
    pub item_box: ItemBoxInfo,
    pub box_equipments: Vec<EquipmentInfo>,
    pub unknown_equipments: Vec<EquipmentInfo>,
    pub floor_equipments: Vec<EquipmentInfo>,
    pub shop_sets: Vec<ShopSetSaveInfo>,
    pub shop_entries: Vec<PlayerShopEntrySaveInfo>,
    pub item_folders: Vec<ItemFolder>,
    pub local_shop_item_folders: Vec<ItemFolder>,
}

/// Several `i8`/`i32` equipment values are stored offset by this amount so
/// that zero encodes as `0x7f`.
const STAT_BIAS: i8 = 127;

fn unbias(raw: i8) -> i8 {
    raw.wrapping_sub(STAT_BIAS)
}

fn bias(value: i8) -> i8 {
    value.wrapping_add(STAT_BIAS)
}

macro_rules! weapon_bonuses {
    ($($variant:ident => $field:ident),* $(,)?) => {
        /// Biased `i8` weapon bonuses of [`EquipmentInfo`].
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum WeaponBonus {
            $($variant),*
        }

        impl EquipmentInfo {
            pub fn weapon_bonus(&self, bonus: WeaponBonus) -> i8 {
                match bonus {
                    $(WeaponBonus::$variant => unbias(self.$field)),*
                }
            }

            pub fn set_weapon_bonus(&mut self, bonus: WeaponBonus, value: i8) {
                match bonus {
                    $(WeaponBonus::$variant => self.$field = bias(value)),*
                }
            }
        }
    };
}

weapon_bonuses! {
    NumberOfProjectiles => weapon_number_of_projectiles_bonus,
    Blocking => weapon_blocking_bonus,
    ReloadSpeed => weapon_reload_speed_bonus,
    Knockback => weapon_knockback_bonus,
    ChargeSpeed => weapon_charge_speed_bonus,
    ShotsPerSecond => weapon_shots_per_second_bonus,
}

impl EquipmentInfo {
    /// Level-up stat `index` (`0..MAX_LEVELUP_STATS`) as shown in game.
    pub fn stat(&self, index: usize) -> i32 {
        self.stat_modifiers[index].wrapping_sub(i32::from(STAT_BIAS))
    }

    pub fn set_stat(&mut self, index: usize, value: i32) {
        self.stat_modifiers[index] = value.wrapping_add(i32::from(STAT_BIAS));
    }

    /// All level-up stats as shown in game.
    pub fn stats(&self) -> [i32; MAX_LEVELUP_STATS] {
        std::array::from_fn(|i| self.stat(i))
    }

    /// Resistance percentage `index` (`0..MAX_DAMAGEREDUCTIONS`) as shown in game.
    pub fn damage_reduction(&self, index: usize) -> i8 {
        unbias(self.damage_reduction_percentage[index])
    }

    pub fn set_damage_reduction(&mut self, index: usize, value: i8) {
        self.damage_reduction_percentage[index] = bias(value);
    }

    pub fn damage_reductions(&self) -> [i8; MAX_DAMAGEREDUCTIONS] {
        std::array::from_fn(|i| self.damage_reduction(i))
    }

    fn template(&self) -> Option<&str> {
        self.equipment_template.non_blank()
    }

    /// The user-given name, else the name the game derives from the template.
    pub fn display_name(&self) -> Option<&str> {
        if let Some(name) = self.user_equipment_name.non_blank() {
            return Some(name);
        }
        let template = self.template()?;
        get_equipment_field(template, "UserEquipmentName")
            .and_then(non_blank)
            .or_else(|| {
                let allow_randomization = get_equipment_field(template, "AllowNameRandomization")
                    .is_none_or(|v| v != "false");
                if allow_randomization {
                    let index = usize::try_from(self.name_index_base).ok()?;
                    get_random_base_name(template, index)
                } else {
                    get_equipment_field(template, "EquipmentName")
                }
            })
    }

    pub fn forger_name(&self) -> Option<&str> {
        if let Some(name) = self.user_forger_name.non_blank() {
            return Some(name);
        }
        let template = self.template()?;
        get_equipment_field(template, "UserForgerName")
            .and_then(non_blank)
            .or_else(|| get_equipment_field(template, "BaseForgerName"))
    }

    /// The saved description, else the template's.
    pub fn display_description(&self) -> Option<&str> {
        if let Some(description) = self.description.non_blank() {
            return Some(description);
        }
        get_equipment_field(self.template()?, "EquipmentDescription")
    }
}

/// Where an [`EquipmentInfo`] lives in a [`SaveFileInfo`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemLocation {
    /// `heroes[hero].equipments[index]`
    Hero(usize, usize),
    /// `box_equipments[index]`
    Box(usize),
    /// `floor_equipments[index]`
    Floor(usize),
    /// `unknown_equipments[index]`
    Unknown(usize),
    /// `shop_sets[set].shop_equipment[index]`
    ShopSet(usize, usize),
    /// `shop_entries[index].equipment`
    ShopEntry(usize),
}

impl ItemLocation {
    /// The [`crate::SaveFileVisit`] path of the item.
    pub fn path(&self) -> String {
        match self {
            ItemLocation::Hero(hero, index) => format!("heroes[{hero}].equipments[{index}]"),
            ItemLocation::Box(index) => format!("box_equipments[{index}]"),
            ItemLocation::Floor(index) => format!("floor_equipments[{index}]"),
            ItemLocation::Unknown(index) => format!("unknown_equipments[{index}]"),
            ItemLocation::ShopSet(set, index) => {
                format!("shop_sets[{set}].shop_equipment[{index}]")
            }
            ItemLocation::ShopEntry(index) => format!("shop_entries[{index}].equipment"),
        }
    }
}

impl SaveFileInfo {
    pub fn equipment(&self, location: ItemLocation) -> Option<&EquipmentInfo> {
        match location {
            ItemLocation::Hero(hero, index) => self.heroes.get(hero)?.equipments.get(index),
            ItemLocation::Box(index) => self.box_equipments.get(index),
            ItemLocation::Floor(index) => self.floor_equipments.get(index),
            ItemLocation::Unknown(index) => self.unknown_equipments.get(index),
            ItemLocation::ShopSet(set, index) => self.shop_sets.get(set)?.shop_equipment.get(index),
            ItemLocation::ShopEntry(index) => self.shop_entries.get(index).map(|e| &e.equipment),
        }
    }

    pub fn equipment_mut(&mut self, location: ItemLocation) -> Option<&mut EquipmentInfo> {
        match location {
            ItemLocation::Hero(hero, index) => self.heroes.get_mut(hero)?.equipments.get_mut(index),
            ItemLocation::Box(index) => self.box_equipments.get_mut(index),
            ItemLocation::Floor(index) => self.floor_equipments.get_mut(index),
            ItemLocation::Unknown(index) => self.unknown_equipments.get_mut(index),
            ItemLocation::ShopSet(set, index) => {
                self.shop_sets.get_mut(set)?.shop_equipment.get_mut(index)
            }
            ItemLocation::ShopEntry(index) => {
                self.shop_entries.get_mut(index).map(|e| &mut e.equipment)
            }
        }
    }

    /// Every equipment item with its location, in on-disk order.
    pub fn all_equipment(&self) -> impl Iterator<Item = (ItemLocation, &EquipmentInfo)> {
        fn indexed<'a>(
            items: &'a [EquipmentInfo],
            location: impl Fn(usize) -> ItemLocation + 'a,
        ) -> impl Iterator<Item = (ItemLocation, &'a EquipmentInfo)> + 'a {
            items.iter().enumerate().map(move |(i, e)| (location(i), e))
        }

        let heroes = self
            .heroes
            .iter()
            .enumerate()
            .flat_map(|(h, hero)| indexed(&hero.equipments, move |i| ItemLocation::Hero(h, i)));
        let shop_sets = self.shop_sets.iter().enumerate().flat_map(|(s, set)| {
            indexed(&set.shop_equipment, move |i| ItemLocation::ShopSet(s, i))
        });
        let shop_entries = self
            .shop_entries
            .iter()
            .enumerate()
            .map(|(i, entry)| (ItemLocation::ShopEntry(i), &entry.equipment));

        heroes
            .chain(indexed(&self.box_equipments, ItemLocation::Box))
            .chain(indexed(&self.unknown_equipments, ItemLocation::Unknown))
            .chain(indexed(&self.floor_equipments, ItemLocation::Floor))
            .chain(shop_sets)
            .chain(shop_entries)
    }
}

const EXTRA_ITEM_INFO: &str = include_str!("./../item_default_info.txt");

static EQUIPMENT_MAP: LazyLock<HashMap<String, EquipmentData>> =
    LazyLock::new(|| parse_equipment_data(EXTRA_ITEM_INFO));

#[derive(Debug, Clone)]
struct EquipmentData {
    fields: HashMap<String, String>,
    random_base_names: Vec<String>,
}

fn parse_equipment_data(data: &str) -> HashMap<String, EquipmentData> {
    let mut map = HashMap::new();
    let mut lines = data.lines().peekable();

    while let Some(line) = lines.next() {
        if line.starts_with("HeroEquipment")
            && let Some(full_name) = extract_equipment_name(line)
        {
            let mut fields = HashMap::new();
            let mut random_names = Vec::new();

            loop {
                match lines.peek() {
                    Some(next_line) if next_line.starts_with("HeroEquipment") => {
                        break;
                    }
                    Some(_) => {
                        let line = lines.next().unwrap();
                        let trimmed = line.trim();

                        if trimmed.starts_with("RandomBaseNames[") {
                            if let Some(idx) = extract_array_index(trimmed)
                                && let Some(start) = trimmed.find("StringValue=\"")
                            {
                                let start = start + "StringValue=\"".len();
                                if let Some(end) = trimmed[start..].find('"') {
                                    let value = trimmed[start..start + end].to_string();
                                    if random_names.len() <= idx {
                                        random_names.resize(idx + 1, String::new());
                                    }
                                    random_names[idx] = value;
                                }
                            }
                        } else if let Some(eq_pos) = trimmed.find('=') {
                            let key = trimmed[..eq_pos].trim().to_string();
                            let value_part = trimmed[eq_pos + 1..].trim();

                            let value = if let Some(quoted) = value_part.strip_prefix('"') {
                                quoted
                                    .find('"')
                                    .map(|end| quoted[..end].to_string())
                                    .unwrap_or_else(|| value_part.to_string())
                            } else {
                                value_part.to_string()
                            };

                            fields.insert(key, value);
                        }
                    }
                    None => break,
                }
            }

            map.insert(
                full_name,
                EquipmentData {
                    fields,
                    random_base_names: random_names,
                },
            );
        }
    }
    map
}

fn extract_equipment_name(line: &str) -> Option<String> {
    if !line.contains("HeroEquipment") {
        return None;
    }
    line.find('\'').and_then(|start| {
        let rest = &line[start + 1..];
        rest.find('\'').map(|end| rest[..end].to_string())
    })
}

fn extract_array_index(line: &str) -> Option<usize> {
    line.find('[').and_then(|start| {
        let rest = &line[start + 1..];
        rest.find(']').and_then(|end| rest[..end].parse().ok())
    })
}

fn get_equipment_field(equipment_name: &str, field: &str) -> Option<&'static str> {
    EQUIPMENT_MAP
        .get(equipment_name)
        .and_then(|data| data.fields.get(field))
        .map(String::as_str)
}

fn get_random_base_name(equipment_name: &str, index: usize) -> Option<&'static str> {
    EQUIPMENT_MAP
        .get(equipment_name)
        .and_then(|data| data.random_base_names.get(index))
        .map(String::as_str)
}

fn non_blank(text: &str) -> Option<&str> {
    (!text.is_empty() && text != " ").then_some(text)
}
