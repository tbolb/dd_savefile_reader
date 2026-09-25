use crate::SaveFileDeserialize;
use anyhow::Result;
use savefile_dumper_macro::SaveFileDeserialize;
use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::sync::LazyLock;

const MAX_CORES: usize = 40;
const MAX_ACHIEVEMENTS: usize = 500;
const MAX_DAMAGEREDUCTIONS: usize = 4;
const MAX_LEVELUP_STATS: usize = 11;
const MAX_BUFF_SLOTS: usize = 10;
const MAX_FEATURE_SLOTS: usize = 10;
const MAX_TUTORIAL_SETS: usize = 10;

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, SaveFileDeserialize)]
pub struct LinearColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[derive(Debug, Clone, SaveFileDeserialize)]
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

#[derive(Debug, Clone, SaveFileDeserialize)]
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

#[derive(Debug, Clone, SaveFileDeserialize)]
pub struct OptionsInfo {
    pub fixed_size_options: OptionsFixedStruct,
    pub resolution: Option<String>,

    pub last_level_tag: Option<String>,

    pub username: Option<String>,
    pub password: Option<String>,

    pub search_filters: SearchFilterSettings,
    pub installed_dlc_equipments: Vec<i32>,
}

#[derive(Debug, Clone, SaveFileDeserialize)]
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
    pub hero_name: Option<String>,
    pub hero_template: Option<String>,

    pub hot_key_action_one: Option<String>,
    pub hot_key_action_two: Option<String>,
    pub hot_key_action_three: Option<String>,
    pub hot_key_action_four: Option<String>,
    pub hot_key_action_five: Option<String>,
    pub hot_key_action_six: Option<String>,
    pub hot_key_action_seven: Option<String>,
    pub hot_key_action_eight: Option<String>,
    pub hot_key_action_nine: Option<String>,
    pub hot_key_action_ten: Option<String>,

    pub equipment_count: i32,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, SaveFileDeserialize)]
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

    pub user_equipment_name: Option<String>,
    pub user_forger_name: Option<String>,
    pub description: Option<String>,
    pub equipment_template: Option<String>,
    pub equipment_timestamp: Option<String>,

    pub folder_id: i32,
    pub is_secondary: bool,

    pub stat_equipment_ids: [i32; MAX_BUFF_SLOTS],
    pub stat_equipment_tiers: [i32; MAX_BUFF_SLOTS],

    pub quality_beam_color_override: LinearColor,
    pub equipment_feature_string: Option<String>,

    pub hide_quality_descriptors: i8,
    pub equipment_feature_byte1: i8,
    pub equipment_feature_byte2: i8,

    pub feature_array: [i32; MAX_FEATURE_SLOTS],
}

#[derive(Debug, Clone, PartialEq, PartialOrd, SaveFileDeserialize)]
pub struct ShopSetSaveInfo {
    pub shop_equipment: Vec<EquipmentInfo>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, SaveFileDeserialize)]
pub struct PlayerShopEntrySaveInfo {
    pub equipment: EquipmentInfo,
    pub sell_amount: i32,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, SaveFileDeserialize)]
pub struct ItemFolder {
    pub parent_id: i32,
    pub folder_id: i32,
    pub folder_name: Option<String>,
    pub tag: bool,
}

#[derive(Debug, Clone, SaveFileDeserialize)]
pub struct Hero {
    pub hero_info: HeroInfo,
    pub equipments: Vec<EquipmentInfo>,
}

#[derive(Debug, Clone, SaveFileDeserialize)]
pub struct AchievementInfo {
    pub achievements: [i8; MAX_ACHIEVEMENTS],
}

#[derive(Debug, Clone, SaveFileDeserialize)]
pub struct CoreUnlockInfo {
    pub core_unlocks: [i8; MAX_CORES],
}

#[derive(Debug, Clone, SaveFileDeserialize)]
pub struct CrystalCoreOptions {
    pub core_index: i32,
    pub color_1: LinearColor,
    pub color_2: LinearColor,
    pub color_3: LinearColor,
}

#[derive(Debug, Clone, SaveFileDeserialize)]
pub struct LevelProgressInfo {
    pub campaign_tag: Option<String>,
    pub difficulty_mask: i32,
}

#[derive(Debug, Clone, SaveFileDeserialize)]
pub struct ItemBoxInfo {
    pub stored_mana: i32,
    pub high_info_stored_mana: [i32; 3],
}

#[derive(Debug, Clone, SaveFileDeserialize)]
pub struct SaveFileInfo {
    pub version_number: i32,
    pub size: i32, // this is not right but..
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

pub fn get_save_info(data: &[u8]) -> Result<SaveFileInfo> {
    let mut cursor = Cursor::new(data);

    let mut save_info = SaveFileInfo::deserialize(&mut cursor)?;

    for equipment in save_info
        .heroes
        .iter_mut()
        .flat_map(|hero| hero.equipments.iter_mut())
        .chain(save_info.box_equipments.iter_mut())
        .chain(save_info.unknown_equipments.iter_mut())
        .chain(save_info.floor_equipments.iter_mut())
        .chain(
            save_info
                .shop_sets
                .iter_mut()
                .flat_map(|s| s.shop_equipment.iter_mut()),
        )
        .chain(save_info.shop_entries.iter_mut().map(|s| &mut s.equipment))
    {
        equipment
            .damage_reduction_percentage
            .iter_mut()
            .for_each(|perc| *perc = (*perc).wrapping_sub(127));
        equipment
            .stat_modifiers
            .iter_mut()
            .for_each(|stat| *stat = (*stat).wrapping_sub(127));

        equipment.weapon_number_of_projectiles_bonus = equipment
            .weapon_number_of_projectiles_bonus
            .wrapping_sub(127);

        equipment.weapon_blocking_bonus = equipment.weapon_blocking_bonus.wrapping_sub(127);
        equipment.weapon_reload_speed_bonus = equipment.weapon_reload_speed_bonus.wrapping_sub(127);
        equipment.weapon_knockback_bonus = equipment.weapon_knockback_bonus.wrapping_sub(127);
        equipment.weapon_charge_speed_bonus = equipment.weapon_charge_speed_bonus.wrapping_sub(127);
        equipment.weapon_shots_per_second_bonus =
            equipment.weapon_shots_per_second_bonus.wrapping_sub(127);

        if let Some(equipment_template) = equipment.equipment_template.clone() {
            if equipment.user_equipment_name.is_none() {
                equipment.user_equipment_name =
                    get_equipment_field(&equipment_template, "UserEquipmentName")
                        .and_then(|name| {
                            if name.is_empty() || name == " " {
                                None
                            } else {
                                Some(name)
                            }
                        })
                        .or_else(|| {
                            let allow_randomization =
                                get_equipment_field(&equipment_template, "AllowNameRandomization")
                                    .map(|v| v != "false")
                                    .unwrap_or(true);

                            if allow_randomization {
                                get_random_base_name(
                                    &equipment_template,
                                    equipment.name_index_base as usize,
                                )
                            } else {
                                get_equipment_field(&equipment_template, "EquipmentName")
                            }
                        });
            }

            if equipment.user_forger_name.is_none() {
                equipment.user_forger_name =
                    get_equipment_field(&equipment_template, "UserForgerName")
                        .and_then(|name| {
                            if name.is_empty() || name == " " {
                                None
                            } else {
                                Some(name)
                            }
                        })
                        .or(get_equipment_field(&equipment_template, "BaseForgerName"))
            }
            if equipment.description.is_none() {
                equipment.description =
                    get_equipment_field(&equipment_template, "EquipmentDescription");
            }
        }
    }

    Ok(save_info)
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

fn get_equipment_field(equipment_name: &str, field: &str) -> Option<String> {
    EQUIPMENT_MAP
        .get(equipment_name)
        .and_then(|data| data.fields.get(field))
        .cloned()
}

fn get_random_base_name(equipment_name: &str, index: usize) -> Option<String> {
    EQUIPMENT_MAP
        .get(equipment_name)
        .and_then(|data| data.random_base_names.get(index))
        .cloned()
}
