//! Param struct definitions (generated from paramdef XMLs) plus hand-written
//! trait glue for params that share a field layout.
//!
//! # How multiplayer enemy scaling resolves (MULTI_PLAY_CORRECTION_PARAM_ST)
//!
//! Unlike Dark Souls 3, where MULTI_PLAY_CORRECTION_PARAM_ST held its multipliers
//! directly, Elden Ring's version is a level of indirection into SpEffects:
//!
//! 1. Each NPC selects a correction row through
//!    [NPC_PARAM_ST::multi_play_correction_param_id] (or -1 for none). There is no
//!    "boss" flag anywhere in this chain: the boss vs regular-enemy split exists
//!    only in *which* correction row an NPC points at.
//! 2. The correction row's [MULTI_PLAY_CORRECTION_PARAM_ST::client1_sp_effect_id],
//!    `client2_sp_effect_id` and `client3_sp_effect_id` each name a SPEFFECT_PARAM_ST
//!    row, keyed by the connected cooperating-client count (the paramdef display names
//!    read "1 cooperating client", "2 clients", "3 clients").
//! 3. The actual multipliers live in those referenced SPEFFECT_PARAM_ST rows, in the
//!    ordinary rate fields (`max_hp_rate`, the `*_attack_power_rate` family, posture).
//!    The correction param itself carries no rates.
//!
//! Rune scaling is separate: MULTI_SOUL_BONUS_RATE_PARAM_ST, not this chain.
//!
//! Confirmed on WW 2.6.2.0 as the lever: a live rig run's writes land on the resolved
//! SPEFFECT_PARAM_ST rate rows. The in-world HP/posture effect requires a two-player
//! session to observe and is not yet confirmed.

use shared::multi_param;

mod generated;

pub use generated::*;

/// A trait that contains the fields shared across all four equipment
/// parameters.
#[multi_param(
    EQUIP_PARAM_ACCESSORY_ST,
    EQUIP_PARAM_GEM_ST,
    EQUIP_PARAM_GOODS_ST,
    EQUIP_PARAM_PROTECTOR_ST,
    EQUIP_PARAM_WEAPON_ST
)]
pub trait EquipParam {
    fields! {
        sell_value: i32,
        sort_id: i32,
        sort_group_id: u8,
        rarity: u8,
        sale_value: i32,
        is_deposit: bool,
        is_discard: bool,
        is_drop: bool,
    }

    /// Returns this as an [EQUIP_PARAM_ACCESSORY_ST], if it is one.
    fn as_accessory(&self) -> Option<&EQUIP_PARAM_ACCESSORY_ST> {
        if let EquipParamStruct::EQUIP_PARAM_ACCESSORY_ST(s) = self.as_enum() {
            Some(s)
        } else {
            None
        }
    }

    /// Returns this as a mutable [EQUIP_PARAM_ACCESSORY_ST], if it is one.
    fn as_accessory_mut(&mut self) -> Option<&mut EQUIP_PARAM_ACCESSORY_ST> {
        if let EquipParamStructMut::EQUIP_PARAM_ACCESSORY_ST(s) = self.as_enum_mut() {
            Some(s)
        } else {
            None
        }
    }

    /// Returns this as an [EQUIP_PARAM_GOODS_ST], if it is one.
    fn as_goods(&self) -> Option<&EQUIP_PARAM_GOODS_ST> {
        if let EquipParamStruct::EQUIP_PARAM_GOODS_ST(s) = self.as_enum() {
            Some(s)
        } else {
            None
        }
    }

    /// Returns this as a mutable [EQUIP_PARAM_GOODS_ST], if it is one.
    fn as_goods_mut(&mut self) -> Option<&mut EQUIP_PARAM_GOODS_ST> {
        if let EquipParamStructMut::EQUIP_PARAM_GOODS_ST(s) = self.as_enum_mut() {
            Some(s)
        } else {
            None
        }
    }

    /// Returns this as an [EQUIP_PARAM_PROTECTOR_ST], if it is one.
    fn as_protector(&self) -> Option<&EQUIP_PARAM_PROTECTOR_ST> {
        if let EquipParamStruct::EQUIP_PARAM_PROTECTOR_ST(s) = self.as_enum() {
            Some(s)
        } else {
            None
        }
    }

    /// Returns this as a mutable [EQUIP_PARAM_PROTECTOR_ST], if it is one.
    fn as_protector_mut(&mut self) -> Option<&mut EQUIP_PARAM_PROTECTOR_ST> {
        if let EquipParamStructMut::EQUIP_PARAM_PROTECTOR_ST(s) = self.as_enum_mut() {
            Some(s)
        } else {
            None
        }
    }

    /// Returns this as an [EQUIP_PARAM_WEAPON_ST], if it is one.
    fn as_weapon(&self) -> Option<&EQUIP_PARAM_WEAPON_ST> {
        if let EquipParamStruct::EQUIP_PARAM_WEAPON_ST(s) = self.as_enum() {
            Some(s)
        } else {
            None
        }
    }

    /// Returns this as a mutable [EQUIP_PARAM_WEAPON_ST], if it is one.
    fn as_weapon_mut(&mut self) -> Option<&mut EQUIP_PARAM_WEAPON_ST> {
        if let EquipParamStructMut::EQUIP_PARAM_WEAPON_ST(s) = self.as_enum_mut() {
            Some(s)
        } else {
            None
        }
    }
}

/// A trait that contains the fields shared across all equipment parameters that
/// aren't armor.
#[multi_param(
    EQUIP_PARAM_ACCESSORY_ST,
    EQUIP_PARAM_GEM_ST,
    EQUIP_PARAM_GOODS_ST,
    EQUIP_PARAM_WEAPON_ST
)]
pub trait EquipParamNonProtector: EquipParam {
    fields! {
        icon_id: u16,
        trophy_seq_id: i16,
    }
}

/// A trait that contains the fields shared across the four equipment parameters
/// that typically represent physical objects (everything but ashes of war).
#[multi_param(
    EQUIP_PARAM_ACCESSORY_ST,
    EQUIP_PARAM_GOODS_ST,
    EQUIP_PARAM_PROTECTOR_ST,
    EQUIP_PARAM_WEAPON_ST
)]
pub trait EquipParamPhysical: EquipParam {
    fields! {
        weight: f32,
    }
}

/// A trait that contains the fields shared across the equipment parameters that
/// the player can wear as equipment (talismans, armor, and weapons).
#[multi_param(
    EQUIP_PARAM_ACCESSORY_ST,
    EQUIP_PARAM_PROTECTOR_ST,
    EQUIP_PARAM_WEAPON_ST
)]
pub trait EquipParamWearable: EquipParamPhysical {
    fields! {
        equip_model_id: u16,
        trophy_s_grade_id: i16,
        equip_model_category: u8,
        equip_model_gender: u8,
        #[multi_param(
            rename(param = EQUIP_PARAM_PROTECTOR_ST, name = "resident_sp_effect_id"),
            rename(param = EQUIP_PARAM_WEAPON_ST, name = "resident_sp_effect_id"),
        )]
        resident_sp_effect_id1: i32,
        #[multi_param(rename(param = EQUIP_PARAM_WEAPON_ST, name = "resident_sp_effect_id1"))]
        resident_sp_effect_id2: i32,
        #[multi_param(rename(param = EQUIP_PARAM_WEAPON_ST, name = "resident_sp_effect_id2"))]
        resident_sp_effect_id3: i32,
    }
}

/// A trait that contains the fields shared across the equipment parameters that
/// don't involve weapons (talismans, armor, and goods).
#[multi_param(
    EQUIP_PARAM_ACCESSORY_ST,
    EQUIP_PARAM_GOODS_ST,
    EQUIP_PARAM_PROTECTOR_ST
)]
pub trait EquipParamNonWeapon: EquipParamPhysical {
    fields! {
        basic_price: i32,
        shop_lv: i16,
    }
}

/// A trait that contains the fields shared across the equipment parameters that
/// commonly provide passive effects (goods and talismans).
#[multi_param(EQUIP_PARAM_ACCESSORY_ST, EQUIP_PARAM_GOODS_ST)]
pub trait EquipParamPassive: EquipParamPhysical {
    fields! {
        sfx_variation_id: i32,
        behavior_id: i32,
        basic_price: i32,
        ref_category: u8,
        sp_effect_category: u8,
        vagrant_item_lot_id: i32,
        vagrant_bonus_ene_drop_item_lot_id: i32,
        vagrant_item_ene_drop_item_lot_id: i32,
    }
}
