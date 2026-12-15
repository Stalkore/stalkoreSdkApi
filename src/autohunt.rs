//! Inspects and updates client Auto-Hunt target monsters on the UI thread.
use crate::{status, ApiHeader, Error, Status};

pub const MAX_MOBS: usize = 64;
pub const MAX_MOB_NAME: usize = 64;

pub const POTION_SLOTS: usize = 2;
pub const LOOT_CATEGORIES: usize = 6;
pub const ATTACK_SKILL_SLOTS: usize = 8;
pub const BUFF_SKILL_SLOTS: usize = 8;
pub const RECOVERY_SKILL_SLOTS: usize = 3;
pub const BUFF_ITEM_SLOTS: usize = 8;
pub const BASIC_OPTIONS: usize = 13;

pub const UPDATE_BOOL_OPT: u32 = 1;
pub const UPDATE_VALUE_OPT: u32 = 2;
pub const UPDATE_POTION: u32 = 3;
pub const UPDATE_LOOT_CAT: u32 = 4;
pub const UPDATE_MOVE: u32 = 5;
pub const UPDATE_BUFF_ITEM: u32 = 6;
pub const UPDATE_SKILL: u32 = 7;
pub const UPDATE_RESET: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AutoHuntPotionSlotV1 {
    pub item_id: u32,
    pub percent: u32,
    pub enabled: u8,
    pub reserved: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AutoHuntBuffItemSlotV1 {
    pub item_id: u32,
    pub delay_sec: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AutoHuntSkillSlotV1 {
    pub skill_id: u32,
    pub level: u32,
    pub delay_sec: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AutoHuntSettingsV1 {
    pub hp_potions: [AutoHuntPotionSlotV1; POTION_SLOTS],
    pub sp_potions: [AutoHuntPotionSlotV1; POTION_SLOTS],
    pub debuff_potion: AutoHuntPotionSlotV1,
    pub loot_weight_pct: u32,
    pub loot_weapon_opts: u32,
    pub loot_armor_opts: u32,
    pub tp_item_id: u32,
    pub tp_skill_id: u32,
    pub return_item_id: u32,
    pub return_skill_id: u32,
    pub attack_skills: [AutoHuntSkillSlotV1; ATTACK_SKILL_SLOTS],
    pub buff_skills: [AutoHuntSkillSlotV1; BUFF_SKILL_SLOTS],
    pub heal_skill: AutoHuntSkillSlotV1,
    pub recovery_skills: [AutoHuntSkillSlotV1; RECOVERY_SKILL_SLOTS],
    pub buff_items: [AutoHuntBuffItemSlotV1; BUFF_ITEM_SLOTS],
    pub basic_value: [u32; BASIC_OPTIONS],
    pub basic_enabled: [u8; BASIC_OPTIONS],
    pub loot_cat_enabled: [u8; LOOT_CATEGORIES],
    pub loot_enabled: u8,
    pub loot_overweight_return: u8,
    pub loot_overweight_continue: u8,
    pub return_empty_potion: u8,
    pub return_empty_debuff: u8,
    pub return_empty_buff: u8,
    pub tp_enabled: u8,
    pub return_enabled: u8,
    pub normal_attack: u8,
    pub reserved: [u8; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AutoHuntSettingUpdateV1 {
    pub kind: u32,
    pub arg0: u32,
    pub arg1: u32,
    pub arg2: u32,
    pub arg3: u32,
    pub arg4: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AutoHuntMobV1 {
    pub mob_id: u32,
    pub selected: u8,
    pub on_map: u8,
    pub name_len: u8,
    pub reserved: u8,
    pub name: [u8; MAX_MOB_NAME],
}

impl Default for AutoHuntMobV1 {
    fn default() -> Self {
        Self {
            mob_id: 0,
            selected: 0,
            on_map: 0,
            name_len: 0,
            reserved: 0,
            name: [0; MAX_MOB_NAME],
        }
    }
}

impl AutoHuntMobV1 {
    pub fn name_bytes(&self) -> &[u8] {
        &self.name[..usize::from(self.name_len).min(MAX_MOB_NAME)]
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutoHuntApiV1 {
    pub header: ApiHeader,
    pub list_mobs: Option<
        unsafe extern "C" fn(
            mode: u32,
            out: *mut AutoHuntMobV1,
            capacity: u32,
            count: *mut u32,
        ) -> Status,
    >,
    pub set_target_mobs:
        Option<unsafe extern "C" fn(mode: u32, mob_ids: *const u32, count: u32) -> Status>,
    pub get_settings: Option<unsafe extern "C" fn(mode: u32, out: *mut AutoHuntSettingsV1) -> Status>,
    pub apply_setting:
        Option<unsafe extern "C" fn(mode: u32, update: *const AutoHuntSettingUpdateV1) -> Status>,
}

#[derive(Clone, Copy)]
pub struct AutoHunt(pub(crate) &'static AutoHuntApiV1);

impl AutoHunt {
    pub fn list_mobs_supported(self) -> bool {
        self.0.list_mobs.is_some()
    }

    pub fn set_target_mobs_supported(self) -> bool {
        self.0.set_target_mobs.is_some()
    }

    pub fn get_settings_supported(self) -> bool {
        self.0.get_settings.is_some()
    }

    pub fn apply_setting_supported(self) -> bool {
        self.0.apply_setting.is_some()
    }

    pub fn settings_supported(self) -> bool {
        self.get_settings_supported() && self.apply_setting_supported()
    }

    /// Lists current-map monsters and any selected target IDs in Auto-Hunt.
    /// Returns `Ok(None)` when the client is not ready (e.g. outside a map).
    pub fn list_mobs(self, mode: u32, out: &mut [AutoHuntMobV1]) -> Result<Option<usize>, Error> {
        let call = self.0.list_mobs.ok_or(Error(status::UNKNOWN_SERVICE))?;
        let Ok(capacity) = u32::try_from(out.len()) else {
            return Err(Error(status::INVALID_ARGUMENT));
        };
        let ptr = if out.is_empty() {
            std::ptr::null_mut()
        } else {
            out.as_mut_ptr()
        };
        let mut count = 0u32;
        match unsafe { call(mode, ptr, capacity, &mut count) } {
            status::OK => {
                let count = count as usize;
                if count > out.len() {
                    return Err(Error(status::INTERNAL_ERROR));
                }
                Ok(Some(count))
            }
            status::NOT_READY => Ok(None),
            other => Err(Error(other)),
        }
    }

    /// Sets Auto-Hunt target monsters to `mob_ids`. An empty slice selects all
    /// monsters (`SpecificMob` list cleared).
    pub fn set_target_mobs(self, mode: u32, mob_ids: &[u32]) -> Result<bool, Error> {
        let call = self.0.set_target_mobs.ok_or(Error(status::UNKNOWN_SERVICE))?;
        let Ok(count) = u32::try_from(mob_ids.len()) else {
            return Err(Error(status::INVALID_ARGUMENT));
        };
        let ptr = if mob_ids.is_empty() {
            std::ptr::null()
        } else {
            mob_ids.as_ptr()
        };
        status::outcome(unsafe { call(mode, ptr, count) })
    }

    /// Reads the active Auto-Hunt configuration snapshot. Returns `Ok(None)`
    /// when the client is not ready (e.g. outside a map).
    pub fn get_settings(self, mode: u32) -> Result<Option<AutoHuntSettingsV1>, Error> {
        let call = self.0.get_settings.ok_or(Error(status::UNKNOWN_SERVICE))?;
        let mut settings = AutoHuntSettingsV1::default();
        match unsafe { call(mode, &mut settings) } {
            status::OK => Ok(Some(settings)),
            status::NOT_READY => Ok(None),
            other => Err(Error(other)),
        }
    }

    /// Applies one Auto-Hunt configuration update on the UI thread.
    pub fn apply_setting(self, mode: u32, update: &AutoHuntSettingUpdateV1) -> Result<bool, Error> {
        let call = self.0.apply_setting.ok_or(Error(status::UNKNOWN_SERVICE))?;
        status::outcome(unsafe { call(mode, update) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mob_entry_layout_and_name_slice_are_bounded() {
        assert_eq!(std::mem::size_of::<AutoHuntMobV1>(), 72);
        assert_eq!(std::mem::align_of::<AutoHuntMobV1>(), 4);
        let mut mob = AutoHuntMobV1::default();
        mob.name[..5].copy_from_slice(b"Fabre");
        mob.name_len = 5;
        assert_eq!(mob.name_bytes(), b"Fabre");
        mob.name_len = u8::MAX;
        assert_eq!(mob.name_bytes().len(), MAX_MOB_NAME);
    }

    #[test]
    fn list_and_set_handle_supported_not_ready_and_missing_ops() {
        unsafe extern "C" fn ok_list(
            mode: u32,
            out: *mut AutoHuntMobV1,
            capacity: u32,
            count: *mut u32,
        ) -> Status {
            assert_eq!(mode, 9);
            assert!(capacity >= 1);
            let mut mob = AutoHuntMobV1 {
                mob_id: 25273,
                selected: 1,
                on_map: 1,
                name_len: 4,
                ..Default::default()
            };
            mob.name[..4].copy_from_slice(b"Test");
            unsafe {
                out.write(mob);
                count.write(1);
            }
            status::OK
        }
        unsafe extern "C" fn not_ready_list(
            _: u32,
            _: *mut AutoHuntMobV1,
            _: u32,
            _: *mut u32,
        ) -> Status {
            status::NOT_READY
        }
        unsafe extern "C" fn ok_set(mode: u32, ids: *const u32, count: u32) -> Status {
            assert_eq!(mode, 9);
            if count == 0 {
                assert!(ids.is_null());
            } else {
                let slice = unsafe { std::slice::from_raw_parts(ids, count as usize) };
                assert_eq!(slice, &[25273, 25272]);
            }
            status::OK
        }

        static API_OK: AutoHuntApiV1 = AutoHuntApiV1 {
            header: ApiHeader::of::<AutoHuntApiV1>(),
            list_mobs: Some(ok_list),
            set_target_mobs: Some(ok_set),
            get_settings: None,
            apply_setting: None,
        };
        let ah = AutoHunt(&API_OK);
        assert!(ah.list_mobs_supported());
        assert!(ah.set_target_mobs_supported());
        assert!(!ah.settings_supported());
        let mut buf = [AutoHuntMobV1::default(); 4];
        assert_eq!(ah.list_mobs(9, &mut buf), Ok(Some(1)));
        assert_eq!(buf[0].mob_id, 25273);
        assert_eq!(buf[0].name_bytes(), b"Test");
        assert_eq!(ah.set_target_mobs(9, &[]), Ok(true));
        assert_eq!(ah.set_target_mobs(9, &[25273, 25272]), Ok(true));

        static API_NOT_READY: AutoHuntApiV1 = AutoHuntApiV1 {
            header: ApiHeader::of::<AutoHuntApiV1>(),
            list_mobs: Some(not_ready_list),
            set_target_mobs: None,
            get_settings: None,
            apply_setting: None,
        };
        let ah_nr = AutoHunt(&API_NOT_READY);
        assert_eq!(ah_nr.list_mobs(9, &mut buf), Ok(None));
        assert!(!ah_nr.set_target_mobs_supported());
        assert_eq!(ah_nr.set_target_mobs(9, &[]), Err(Error(status::UNKNOWN_SERVICE)));

        static API_EMPTY: AutoHuntApiV1 = AutoHuntApiV1 {
            header: ApiHeader::of::<AutoHuntApiV1>(),
            list_mobs: None,
            set_target_mobs: None,
            get_settings: None,
            apply_setting: None,
        };
        assert_eq!(AutoHunt(&API_EMPTY).list_mobs(9, &mut buf), Err(Error(status::UNKNOWN_SERVICE)));
    }

    #[test]
    fn settings_layouts_and_wrappers_handle_ok_not_ready_and_errors() {
        assert_eq!(std::mem::size_of::<AutoHuntPotionSlotV1>(), 12);
        assert_eq!(std::mem::align_of::<AutoHuntPotionSlotV1>(), 4);
        assert_eq!(std::mem::size_of::<AutoHuntBuffItemSlotV1>(), 8);
        assert_eq!(std::mem::align_of::<AutoHuntBuffItemSlotV1>(), 4);
        assert_eq!(std::mem::size_of::<AutoHuntSkillSlotV1>(), 12);
        assert_eq!(std::mem::align_of::<AutoHuntSkillSlotV1>(), 4);
        assert_eq!(std::mem::size_of::<AutoHuntSettingsV1>(), 476);
        assert_eq!(std::mem::align_of::<AutoHuntSettingsV1>(), 4);
        assert_eq!(std::mem::size_of::<AutoHuntSettingUpdateV1>(), 24);
        assert_eq!(std::mem::align_of::<AutoHuntSettingUpdateV1>(), 4);

        unsafe extern "C" fn ok_get(mode: u32, out: *mut AutoHuntSettingsV1) -> Status {
            assert_eq!(mode, 9);
            let mut s = AutoHuntSettingsV1 {
                loot_weight_pct: 75,
                ..Default::default()
            };
            s.basic_enabled[4] = 1;
            unsafe { out.write(s) };
            status::OK
        }
        unsafe extern "C" fn ok_apply(mode: u32, update: *const AutoHuntSettingUpdateV1) -> Status {
            assert_eq!(mode, 9);
            let u = unsafe { *update };
            assert_eq!(u.kind, UPDATE_VALUE_OPT);
            assert_eq!(u.arg0, 1);
            assert_eq!(u.arg1, 75);
            status::OK
        }
        unsafe extern "C" fn nr_get(_: u32, _: *mut AutoHuntSettingsV1) -> Status {
            status::NOT_READY
        }
        unsafe extern "C" fn err_apply(_: u32, _: *const AutoHuntSettingUpdateV1) -> Status {
            status::INVALID_ARGUMENT
        }

        static API_SETTINGS_OK: AutoHuntApiV1 = AutoHuntApiV1 {
            header: ApiHeader::of::<AutoHuntApiV1>(),
            list_mobs: None,
            set_target_mobs: None,
            get_settings: Some(ok_get),
            apply_setting: Some(ok_apply),
        };
        let ah = AutoHunt(&API_SETTINGS_OK);
        assert!(ah.get_settings_supported());
        assert!(ah.apply_setting_supported());
        assert!(ah.settings_supported());
        let got = ah.get_settings(9).unwrap().unwrap();
        assert_eq!(got.loot_weight_pct, 75);
        assert_eq!(got.basic_enabled[4], 1);
        let upd = AutoHuntSettingUpdateV1 {
            kind: UPDATE_VALUE_OPT,
            arg0: 1,
            arg1: 75,
            ..Default::default()
        };
        assert_eq!(ah.apply_setting(9, &upd), Ok(true));

        static API_SETTINGS_NR: AutoHuntApiV1 = AutoHuntApiV1 {
            header: ApiHeader::of::<AutoHuntApiV1>(),
            list_mobs: None,
            set_target_mobs: None,
            get_settings: Some(nr_get),
            apply_setting: Some(err_apply),
        };
        let ah_nr = AutoHunt(&API_SETTINGS_NR);
        assert_eq!(ah_nr.get_settings(9), Ok(None));
        assert_eq!(
            ah_nr.apply_setting(9, &upd),
            Err(Error(status::INVALID_ARGUMENT))
        );

        static API_EMPTY: AutoHuntApiV1 = AutoHuntApiV1 {
            header: ApiHeader::of::<AutoHuntApiV1>(),
            list_mobs: None,
            set_target_mobs: None,
            get_settings: None,
            apply_setting: None,
        };
        assert_eq!(
            AutoHunt(&API_EMPTY).get_settings(9),
            Err(Error(status::UNKNOWN_SERVICE))
        );
        assert_eq!(
            AutoHunt(&API_EMPTY).apply_setting(9, &upd),
            Err(Error(status::UNKNOWN_SERVICE))
        );
    }
}
