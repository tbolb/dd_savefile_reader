use anyhow::Result;
use anyhow::anyhow;
use std::collections::HashMap;
use std::io::{BufRead, Cursor, Read, Seek, SeekFrom};
use std::sync::LazyLock;

use crate::read_bool;
use crate::read_f32;
use crate::read_i8;
use crate::read_i8_array;
use crate::read_i8_vec;
use crate::read_i32;
use crate::read_i32_array;
use crate::read_i32_vec;
use crate::read_linear_color;
use crate::read_string;

const EXTRA_ITEM_INFO: &str = include_str!("./../item_default_info.txt");

const MAX_DAMAGEREDUCTIONS: usize = 4;
const MAX_LEVELUP_STATS: usize = 11;
const MAX_BUFF_SLOTS: usize = 10;
const MAX_FEATURE_SLOTS: usize = 10;
const MAX_TUTORIAL_SETS: usize = 10;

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

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct LinearColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

#[derive(Debug, Clone)]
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

impl SearchFilterSettings {
    pub fn deserialize<R: Read + BufRead>(cursor: &mut R) -> Result<Self> {
        let level_indices_to_filter = read_i32_vec(cursor)?;
        let difficulties_to_filter = read_i32_vec(cursor)?;
        let filter_challenge_missions = read_i8(cursor)?;
        let filter_campaign_missions = read_i8(cursor)?;
        let filter_pure_strategy = read_i8(cursor)?;
        let filter_infinite_build = read_i8(cursor)?;
        let filter_infinite_waves = read_i8(cursor)?;

        let filter_host_class = read_i8(cursor)?;
        let filter_host_level = read_i8(cursor)?;
        let filter_host_level_start = read_i8(cursor)?;
        let filter_host_level_end = read_i8(cursor)?;

        Ok(Self {
            level_indices_to_filter,
            difficulties_to_filter,
            filter_challenge_missions,
            filter_campaign_missions,
            filter_pure_strategy,
            filter_infinite_build,
            filter_infinite_waves,

            filter_host_class,
            filter_host_level,
            filter_host_level_start,
            filter_host_level_end,
        })
    }
}

#[derive(Debug, Clone)]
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

impl OptionsFixedStruct {
    pub fn deserialize<R: Read + BufRead>(cursor: &mut R) -> Result<Self> {
        let auto_show_level_up = read_bool(cursor)?;
        let allow_friendly_fire = read_bool(cursor)?;
        let use_gamepad = read_bool(cursor)?;
        let auto_adjust_camera_for_phase = read_bool(cursor)?;

        let show_tutorials = read_bool(cursor)?;
        let shown_tutorials: [i32; MAX_TUTORIAL_SETS] = read_i32_array(cursor)?;

        let volume_sfx = read_f32(cursor)?;
        let volume_music = read_f32(cursor)?;

        let voice_play_volume = read_f32(cursor)?;
        let voice_capture_volume = read_f32(cursor)?;
        let push_to_talk = read_bool(cursor)?;
        let incoming_voice = read_bool(cursor)?;
        let outgoing_voice = read_bool(cursor)?;

        let gamma = read_f32(cursor)?;
        let saturation_intensity = read_f32(cursor)?;
        let ui_scale_percent = read_f32(cursor)?;

        let post_processing = read_bool(cursor)?;
        let show_floating_damage_numbers = read_bool(cursor)?;
        let right_stick_turns_camera_scheme = read_bool(cursor)?;
        let invert_camera_pitch = read_bool(cursor)?;
        let swap_triggers_and_buttons = read_bool(cursor)?;
        let full_screen = read_bool(cursor)?;
        let split_screen_config = read_i8(cursor)?;
        let current_difficulty = read_i8(cursor)?;
        let lobby_item_lock = read_bool(cursor)?;
        let default_chase_camera = read_bool(cursor)?;
        let default_camera_target_distance = read_f32(cursor)?;
        let default_placing_tower_camera_distance = read_f32(cursor)?;
        let mouse_camera_rotation_speed = read_f32(cursor)?;
        let item_quality_filter = read_i32(cursor)?;
        let hide_accessory = read_bool(cursor)?;
        let enable_outline_effect = read_bool(cursor)?;

        let graphics_quality = read_i8(cursor)?;

        let frame_rate_limit = read_f32(cursor)?;

        let inventory_sorting_filter = read_i8(cursor)?;

        let minimum_level = read_i32(cursor)?;

        let saved_login_info = read_bool(cursor)?;
        let custom_game_meta_flags = read_i8_vec(cursor)?;

        let custome_unlocks = read_i32_vec(cursor)?;
        let hero_unlocks = read_i32_vec(cursor)?;

        Ok(Self {
            auto_show_level_up,
            allow_friendly_fire,
            use_gamepad,
            auto_adjust_camera_for_phase,

            show_tutorials,
            shown_tutorials,

            volume_sfx,
            volume_music,

            voice_play_volume,
            voice_capture_volume,
            push_to_talk,
            incoming_voice,
            outgoing_voice,

            gamma,
            saturation_intensity,
            ui_scale_percent,

            post_processing,

            show_floating_damage_numbers,
            right_stick_turns_camera_scheme,
            invert_camera_pitch,
            swap_triggers_and_buttons,
            full_screen,
            split_screen_config,
            current_difficulty,
            lobby_item_lock,
            default_chase_camera,
            default_camera_target_distance,
            default_placing_tower_camera_distance,
            mouse_camera_rotation_speed,
            item_quality_filter,
            hide_accessory,
            enable_outline_effect,

            graphics_quality,

            frame_rate_limit,

            inventory_sorting_filter,

            minimum_level,

            saved_login_info,
            custom_game_meta_flags,

            custome_unlocks,
            hero_unlocks,
        })
    }
}

#[derive(Debug, Clone)]
pub struct OptionsInfo {
    pub fixed_size_options: OptionsFixedStruct,
    pub resolution: Option<String>,

    pub last_level_tag: Option<String>,

    pub username: Option<String>,
    pub password: Option<String>,

    pub search_filters: SearchFilterSettings,
    pub installed_dlc_equipments: Vec<i32>,
}

impl OptionsInfo {
    pub fn deserialize<R: Read + BufRead>(cursor: &mut R) -> Result<Self> {
        let fixed_size_options = OptionsFixedStruct::deserialize(cursor)?;

        let resolution = read_string(cursor)?;

        let last_level_tag = read_string(cursor)?;

        let username = read_string(cursor)?;
        let password = read_string(cursor)?;

        let search_filters = SearchFilterSettings::deserialize(cursor)?;
        let installed_dlc_equipments = read_i32_vec(cursor)?;

        Ok(Self {
            fixed_size_options,
            resolution,

            last_level_tag,

            username,
            password,

            search_filters,
            installed_dlc_equipments,
        })
    }
}

#[derive(Debug, Clone)]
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

impl HeroInfo {
    pub fn deserialize<R: Read + BufRead>(cursor: &mut R) -> Result<Self> {
        let is_initialized = read_bool(cursor)?;

        let hero_health_modifier = read_i32(cursor)?;
        let hero_speed_modifier = read_i32(cursor)?;
        let hero_damage_modifier = read_i32(cursor)?;
        let hero_casting_modifier = read_i32(cursor)?;
        let hero_ability_one_modifier = read_i32(cursor)?;
        let hero_ability_two_modifier = read_i32(cursor)?;

        let hero_defense_health_modifier = read_i32(cursor)?;
        let hero_defense_attack_rate_modifier = read_i32(cursor)?;
        let hero_defense_damage_modifier = read_i32(cursor)?;
        let hero_defense_area_of_effect_modifier = read_i32(cursor)?;

        let hero_level = read_i32(cursor)?;
        let hero_experience = read_i32(cursor)?;
        let mana_power = read_i32(cursor)?;

        let guid1 = read_i32(cursor)?;
        let guid2 = read_i32(cursor)?;
        let guid3 = read_i32(cursor)?;
        let guid4 = read_i32(cursor)?;

        let current_costume_index = read_i32(cursor)?;
        let c1 = read_linear_color(cursor)?;
        let c2 = read_linear_color(cursor)?;
        let c3 = read_linear_color(cursor)?;

        let did_respec = read_i8(cursor)?;
        let gave_exp_bonus = read_i8(cursor)?;
        let allow_rename = read_i8(cursor)?;
        let hero_name = read_string(cursor)?;
        let hero_template = read_string(cursor)?;

        let hot_key_action_one = read_string(cursor)?;
        let hot_key_action_two = read_string(cursor)?;
        let hot_key_action_three = read_string(cursor)?;
        let hot_key_action_four = read_string(cursor)?;
        let hot_key_action_five = read_string(cursor)?;
        let hot_key_action_six = read_string(cursor)?;
        let hot_key_action_seven = read_string(cursor)?;
        let hot_key_action_eight = read_string(cursor)?;
        let hot_key_action_nine = read_string(cursor)?;
        let hot_key_action_ten = read_string(cursor)?;

        let equipment_count = read_i32(cursor)?;

        Ok(Self {
            is_initialized,

            hero_health_modifier,
            hero_speed_modifier,
            hero_damage_modifier,
            hero_casting_modifier,
            hero_ability_one_modifier,
            hero_ability_two_modifier,

            hero_defense_health_modifier,
            hero_defense_attack_rate_modifier,
            hero_defense_damage_modifier,
            hero_defense_area_of_effect_modifier,

            hero_level,
            hero_experience,
            mana_power,

            guid1,
            guid2,
            guid3,
            guid4,

            current_costume_index,
            c1,
            c2,
            c3,

            did_respec,
            gave_exp_bonus,
            allow_rename,
            hero_name,
            hero_template,

            hot_key_action_one,
            hot_key_action_two,
            hot_key_action_three,
            hot_key_action_four,
            hot_key_action_five,
            hot_key_action_six,
            hot_key_action_seven,
            hot_key_action_eight,
            hot_key_action_nine,
            hot_key_action_ten,

            equipment_count,
        })
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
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

impl EquipmentInfo {
    pub fn deserialize<R: Read + BufRead>(cursor: &mut R) -> Result<Self> {
        let is_initialized = read_bool(cursor)?;

        let damage_reduction_index: [i8; MAX_DAMAGEREDUCTIONS] = read_i8_array(cursor)?;
        let mut damage_reduction_percentage: [i8; MAX_DAMAGEREDUCTIONS] = read_i8_array(cursor)?;
        damage_reduction_percentage
            .iter_mut()
            .for_each(|perc| *perc = (*perc).wrapping_sub(127));

        let mut stat_modifiers: [i32; MAX_LEVELUP_STATS] = read_i32_array(cursor)?;
        stat_modifiers
            .iter_mut()
            .for_each(|stat| *stat = (*stat).wrapping_sub(127));

        let spawn_stat_modifiers: [i32; MAX_LEVELUP_STATS] = read_i32_array(cursor)?;

        let weapon_damage_bonus = read_i32(cursor)?;
        let weapon_number_of_projectiles_bonus = (read_i8(cursor)?).wrapping_sub(127);
        let weapon_speed_of_projectiles_bonus = read_i32(cursor)?;
        let weapon_additional_damage_type_index = read_i8(cursor)?;
        let weapon_additional_damage_amount = read_i32(cursor)?;
        let weapon_draw_scale_multiplier = read_f32(cursor)?;
        let weapon_swing_speed_multiplier = read_f32(cursor)?;
        let level = read_i32(cursor)?;
        let stored_mana = read_i32(cursor)?;
        let spawn_quality = read_f32(cursor)?;
        let spawn_randomizer_multiplier = read_f32(cursor)?;

        let weapon_blocking_bonus = (read_i8(cursor)?).wrapping_sub(127);
        let weapon_alt_damage_bonus = read_i32(cursor)?;
        let weapon_clip_ammo_bonus = read_i32(cursor)?;
        let weapon_reload_speed_bonus = (read_i8(cursor)?).wrapping_sub(127);
        let weapon_knockback_bonus = (read_i8(cursor)?).wrapping_sub(127);
        let weapon_charge_speed_bonus = (read_i8(cursor)?).wrapping_sub(127);
        let weapon_shots_per_second_bonus = (read_i8(cursor)?).wrapping_sub(127);

        let name_index_base = read_i8(cursor)?;
        let name_index_damage_reduction = read_i8(cursor)?;
        let name_index_quality_descriptor = read_i8(cursor)?;

        let primary_color_set = read_i8(cursor)?;
        let secondary_color_set = read_i8(cursor)?;

        let equipment_id_1 = read_i32(cursor)?;
        let equipment_id_2 = read_i32(cursor)?;

        let minimum_sell_worth = read_i32(cursor)?;
        let maximum_sell_worth = read_i32(cursor)?;
        let max_equipment_level = read_i32(cursor)?;

        let dropped_location_x = read_i32(cursor)?;
        let dropped_location_y = read_i32(cursor)?;
        let dropped_location_z = read_i32(cursor)?;

        let can_be_upgraded = read_i8(cursor)?;
        let allow_renaming_at_max_upgrade = read_i8(cursor)?;

        let cant_be_dropped = read_i8(cursor)?;
        let cant_be_sold = read_i8(cursor)?;
        let auto_lock_in_item_box = read_i8(cursor)?;
        let did_onetime_effect = read_i8(cursor)?;
        let is_locked = read_i8(cursor)?;
        let manual_lr = read_i8(cursor)?;

        let primary_color_override = read_linear_color(cursor)?;
        let secondary_color_override = read_linear_color(cursor)?;

        let mut user_equipment_name = read_string(cursor)?;
        let mut user_forger_name = read_string(cursor)?;
        let mut description = read_string(cursor)?;

        let equipment_template = read_string(cursor)?;
        let equipment_timestamp = read_string(cursor)?;

        if let Some(equipment_template) = equipment_template.clone()
            && user_equipment_name.is_none()
        {
            user_equipment_name = get_equipment_field(&equipment_template, "UserEquipmentName");

            if user_equipment_name.is_none() || user_equipment_name == Some(" ".into()) {
                user_equipment_name = get_equipment_field(&equipment_template, "EquipmentName");

                let allow_randomization =
                    get_equipment_field(&equipment_template, "AllowNameRandomization")
                        .map(|v| v != "false")
                        .unwrap_or(true);

                if allow_randomization {
                    user_equipment_name =
                        get_random_base_name(&equipment_template, name_index_base as usize);
                }
            }
        }

        if let Some(equipment_template) = equipment_template.clone()
            && user_forger_name.is_none()
        {
            user_forger_name = get_equipment_field(&equipment_template, "UserForgerName");

            if user_forger_name.is_none() || user_forger_name == Some(" ".into()) {
                user_forger_name = get_equipment_field(&equipment_template, "BaseForgerName");
            }
        }
        if let Some(equipment_template) = equipment_template.clone()
            && description.is_none()
        {
            description = get_equipment_field(&equipment_template, "EquipmentDescription");
        }

        let folder_id = read_i32(cursor)?;
        let is_secondary = read_bool(cursor)?;

        let stat_equipment_ids: [i32; MAX_BUFF_SLOTS] = read_i32_array(cursor)?;
        let stat_equipment_tiers: [i32; MAX_BUFF_SLOTS] = read_i32_array(cursor)?;

        let quality_beam_color_override = read_linear_color(cursor)?;
        let equipment_feature_string = read_string(cursor)?;

        let hide_quality_descriptors = read_i8(cursor)?;
        let equipment_feature_byte1 = read_i8(cursor)?;
        let equipment_feature_byte2 = read_i8(cursor)?;

        let feature_array: [i32; MAX_FEATURE_SLOTS] = read_i32_array(cursor)?;

        Ok(Self {
            is_initialized,

            damage_reduction_index,
            damage_reduction_percentage,
            stat_modifiers,
            spawn_stat_modifiers,

            weapon_damage_bonus,
            weapon_number_of_projectiles_bonus,
            weapon_speed_of_projectiles_bonus,
            weapon_additional_damage_type_index,
            weapon_additional_damage_amount,
            weapon_draw_scale_multiplier,
            weapon_swing_speed_multiplier,
            level,
            stored_mana,
            spawn_quality,
            spawn_randomizer_multiplier,

            weapon_blocking_bonus,
            weapon_alt_damage_bonus,
            weapon_clip_ammo_bonus,
            weapon_reload_speed_bonus,
            weapon_knockback_bonus,
            weapon_charge_speed_bonus,
            weapon_shots_per_second_bonus,

            name_index_base,
            name_index_damage_reduction,
            name_index_quality_descriptor,

            primary_color_set,
            secondary_color_set,

            equipment_id_1,
            equipment_id_2,

            minimum_sell_worth,
            maximum_sell_worth,
            max_equipment_level,

            dropped_location_x,
            dropped_location_y,
            dropped_location_z,

            can_be_upgraded,
            allow_renaming_at_max_upgrade,

            cant_be_dropped,
            cant_be_sold,
            auto_lock_in_item_box,
            did_onetime_effect,
            is_locked,
            manual_lr,

            primary_color_override,
            secondary_color_override,

            user_equipment_name,
            user_forger_name,
            description,
            equipment_template,
            equipment_timestamp,

            folder_id,
            is_secondary,

            stat_equipment_ids,
            stat_equipment_tiers,

            quality_beam_color_override,
            equipment_feature_string,

            hide_quality_descriptors,
            equipment_feature_byte1,
            equipment_feature_byte2,

            feature_array,
        })
    }
    pub fn get_size(&self) -> usize {
        let mut constants = 4;

        constants += 1 * MAX_DAMAGEREDUCTIONS;
        constants += 1 * MAX_DAMAGEREDUCTIONS;
        constants += 4 * MAX_LEVELUP_STATS;
        constants += 4 * MAX_LEVELUP_STATS;

        constants += 4;
        constants += 1;
        constants += 4;
        constants += 1;
        constants += 4 * 7;

        constants += 1;
        constants += 4 * 2;
        constants += 1 * 4;

        constants += 1 * 3;

        constants += 1 * 2;

        constants += 2 * 4;

        constants += 3 * 4;

        constants += 3 * 4;

        constants += 2 * 1;

        constants += 2 * 6;

        constants += 4 * 4 * 2;

        constants += 4 + 1 + self.user_equipment_name.clone().unwrap_or_default().len();
        constants += 4 + 1 + self.user_forger_name.clone().unwrap_or_default().len();
        constants += 4 + 1 + self.description.clone().unwrap_or_default().len();
        constants += 4 + 1 + self.equipment_template.clone().unwrap_or_default().len();
        constants += 4 + 1 + self.equipment_timestamp.clone().unwrap_or_default().len();

        constants += 4;
        constants += 1;

        constants += 4 * MAX_BUFF_SLOTS;
        constants += 4 * MAX_BUFF_SLOTS;

        constants += 4 * 4;

        constants += 4
            + 1
            + self
                .equipment_feature_string
                .clone()
                .unwrap_or_default()
                .len();

        constants += 1 * 3;

        constants += 4 * MAX_FEATURE_SLOTS;

        constants
    }
}

use std::fmt;

impl fmt::Display for EquipmentInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            escape_csv(self.user_equipment_name.as_deref().unwrap_or("Unknown")),
            escape_csv(self.user_forger_name.as_deref().unwrap_or("Unknown")),
            escape_csv(self.description.as_deref().unwrap_or("Unknown")),
            self.damage_reduction_percentage[0], // Generic
            self.damage_reduction_percentage[1], // Poison
            self.damage_reduction_percentage[2], // Fire
            self.damage_reduction_percentage[3], // Lightning
            self.stat_modifiers[1],              // Hero Health
            self.stat_modifiers[2],              // Hero Speed
            self.stat_modifiers[3],              // Hero Damage
            self.stat_modifiers[4],              // Hero Cast Rate
            self.stat_modifiers[5],              // Hero Ability 1
            self.stat_modifiers[6],              // Hero Ability 2
            self.stat_modifiers[7],              // Tower Health
            self.stat_modifiers[8],              // Tower Rate
            self.stat_modifiers[9],              // Tower Damage
            self.stat_modifiers[10],             // Tower Range
            self.weapon_damage_bonus,
            self.weapon_number_of_projectiles_bonus,
            self.weapon_speed_of_projectiles_bonus,
            self.weapon_additional_damage_type_index,
            self.weapon_additional_damage_amount,
            self.weapon_draw_scale_multiplier,
            self.weapon_swing_speed_multiplier,
            self.level,
            self.stored_mana,
            self.weapon_blocking_bonus,
            self.weapon_alt_damage_bonus,
            self.weapon_clip_ammo_bonus,
            self.weapon_reload_speed_bonus,
            self.weapon_knockback_bonus,
            self.weapon_charge_speed_bonus,
            self.weapon_shots_per_second_bonus,
            self.name_index_quality_descriptor,
            self.primary_color_set,
            self.secondary_color_set,
            self.max_equipment_level,
            self.dropped_location_x,
            self.dropped_location_y,
            self.dropped_location_z,
            self.is_locked,
            self.manual_lr,
            self.folder_id,
        )
    }
}

fn escape_csv(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub fn csv_header() -> &'static str {
    "Equipment Name,Forge Name,Description,Generic Resistance,Poison Resistance,Fire Resistance,Lightning Resistance,Hero Health,Hero Speed,Hero Damage,Hero Cast Rate,Ability 1,Ability 2,Tower Health,Tower Rate,Tower Damage,Tower Range,Weapon Damage Bonus,Weapon Number of Projectiles Bonus,Weapon Speed of Projectiles Bonus,Weapon Additional Damage Type Index,Weapon Additional Damage Amount,Weapon Draw Scale Multiplier,Weapon Swing Speed Multiplier,Level,Stored Mana,Weapon Blocking Bonus,Weapon Alt Damage Bonus,Weapon Clip Ammo Bonus,Weapon Reload Speed Bonus,Weapon Knockback Bonus,Weapon Charge Speed Bonus,Weapon Shots Per Second Bonus,Name Index Quality Descriptor,Primary Color Set,Secondary Color Set,Max Equipment Level,Dropped Location X,Dropped Location Y,Dropped Location Z,Is Locked,Manual LR,Folder ID"
}

#[derive(Debug, Clone)]
pub struct Hero {
    pub hero_info: HeroInfo,
    pub equipments: Vec<EquipmentInfo>,
}

#[derive(Debug, Clone)]
pub struct SaveFileInfo {
    pub options: OptionsInfo,
    pub heroes: Vec<Hero>,
    pub box_equipments: Vec<EquipmentInfo>,
    pub unknown_equipments: Vec<EquipmentInfo>,
    pub floor_equipments: Vec<EquipmentInfo>,
}

pub fn get_save_info(data: &[u8]) -> Result<SaveFileInfo> {
    let mut cursor = Cursor::new(data);
    cursor.seek(SeekFrom::Start(8))?;

    let options = OptionsInfo::deserialize(&mut cursor)?;

    let num_heroes = usize::try_from(read_i32(&mut cursor)?)?;
    let mut heroes = Vec::with_capacity(num_heroes);

    for _ in 0..num_heroes {
        let hero = HeroInfo::deserialize(&mut cursor)?;

        let num_equipments = usize::try_from(read_i32(&mut cursor)?)?;
        let mut equipments = Vec::with_capacity(num_equipments);
        for _ in 0..num_equipments {
            equipments.push(EquipmentInfo::deserialize(&mut cursor)?);
        }

        heroes.push(Hero {
            hero_info: hero,
            equipments,
        });
    }
    let pattern = "CAMPDW".as_bytes();

    let pos = data
        .windows(pattern.len())
        .position(|item| item == pattern)
        .ok_or(anyhow!("failed to seek to progress info"))?;

    cursor.seek(SeekFrom::Start(pos as u64 - 4))?;

    let mut before = cursor.position();
    while let Ok(Some(tag)) = read_string(&mut cursor) {
        if !tag
            .chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase())
        {
            break;
        }
        read_i32(&mut cursor)?;
        before = cursor.position();
    }
    cursor.set_position(before);

    // skip next set of progress info
    let size = read_i32(&mut cursor)?;
    for _ in 0..size {
        read_string(&mut cursor)?;
        read_i32(&mut cursor)?;
    }

    // this is the item box data
    cursor.seek_relative(4 + 3 * 4)?;

    let size = usize::try_from(read_i32(&mut cursor)?)?;

    let mut box_equipments = Vec::with_capacity(size);
    for _ in 0..size {
        box_equipments.push(EquipmentInfo::deserialize(&mut cursor)?);
    }

    let size = usize::try_from(read_i32(&mut cursor)?)?;
    let mut unknown_equipments = Vec::with_capacity(size);

    for _ in 0..size {
        unknown_equipments.push(EquipmentInfo::deserialize(&mut cursor)?);
    }

    let size = usize::try_from(read_i32(&mut cursor)?)?;

    let mut floor_equipments = Vec::with_capacity(size);
    for _ in 0..size {
        floor_equipments.push(EquipmentInfo::deserialize(&mut cursor)?);
    }

    Ok(SaveFileInfo {
        options,
        heroes,
        box_equipments,
        unknown_equipments,
        floor_equipments,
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
