use stalkore_sdk_api::{
    attack::AttackApiV1, npc::NpcApiV1, skill::SkillApiV1, status, ApiHeader, SdkApi, ABI_VERSION,
    ATTACK_SERVICE, NPC_SERVICE, SKILL_SERVICE,
};
use std::sync::atomic::{AtomicU32, Ordering};

static CALLS: AtomicU32 = AtomicU32::new(0);

unsafe extern "C" fn attack(mode: u32, target: u32, repeat: u32) -> i32 {
    if mode != 7 || target == 0 || repeat > 1 {
        return status::INVALID_ARGUMENT;
    }
    CALLS.fetch_add(1, Ordering::AcqRel);
    status::OK
}
unsafe extern "C" fn target(mode: u32, skill: u32, level: u32, target: u32) -> i32 {
    if mode != 7 || skill == 0 || level == 0 || target == 0 {
        return status::INVALID_ARGUMENT;
    }
    CALLS.fetch_add(1, Ordering::AcqRel);
    status::OK
}
unsafe extern "C" fn ground(_: u32, _: u32, _: u32, _: u32, _: u32) -> i32 {
    status::NOT_READY
}
unsafe extern "C" fn contact(mode: u32, id: u32, sprite: u32) -> i32 {
    if mode != 7 || id == 0 || sprite == 0 {
        return status::INVALID_ARGUMENT;
    }
    CALLS.fetch_add(1, Ordering::AcqRel);
    status::OK
}

static ATTACK: AttackApiV1 = AttackApiV1 {
    header: ApiHeader::of::<AttackApiV1>(),
    request: Some(attack),
};
static SKILL: SkillApiV1 = SkillApiV1 {
    header: ApiHeader::of::<SkillApiV1>(),
    target: Some(target),
    ground: Some(ground),
};
static NPC: NpcApiV1 = NpcApiV1 {
    header: ApiHeader::of::<NpcApiV1>(),
    contact: Some(contact),
    advance: None,
    choose: None,
    close: None,
    number: None,
};

unsafe extern "C" fn query(service: u32, version: u32, out: *mut *const ApiHeader) -> i32 {
    if version != ABI_VERSION {
        return status::UNSUPPORTED_VERSION;
    }
    let table = match service {
        ATTACK_SERVICE => &ATTACK.header,
        SKILL_SERVICE => &SKILL.header,
        NPC_SERVICE => &NPC.header,
        _ => return status::UNKNOWN_SERVICE,
    };
    unsafe { out.write(table) };
    status::OK
}

#[test]
fn typed_actions_cross_the_abi_and_do_not_imply_game_success() {
    let api = unsafe { SdkApi::from_query(query) };
    assert_eq!(api.attack().unwrap().request(7, 2, false), Ok(true));
    assert_eq!(api.skill().unwrap().target(7, 3, 1, 2), Ok(true));
    assert_eq!(api.skill().unwrap().ground(7, 3, 1, 1, 2), Ok(false));
    let npc = api.npc().unwrap();
    assert!(npc.contact_supported());
    assert!(!npc.replies_supported());
    assert_eq!(npc.contact(7, 2, 3), Ok(true));
    assert_eq!(CALLS.load(Ordering::Acquire), 3);
}
