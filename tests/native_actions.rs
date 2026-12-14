use stalkore_sdk_api::{
    attack::AttackApiV1,
    item::ItemApiV1,
    npc::NpcApiV1,
    packet::{self, PacketApiV1, PacketReportV1},
    skill::SkillApiV1,
    status, ApiHeader, SdkApi, ABI_VERSION, ATTACK_SERVICE, ITEM_SERVICE, NPC_SERVICE,
    PACKET_SERVICE, SKILL_SERVICE,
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
unsafe extern "C" fn pickup(mode: u32, item: u32) -> i32 {
    if mode != 7 || item == 0 {
        return status::INVALID_ARGUMENT;
    }
    CALLS.fetch_add(1, Ordering::AcqRel);
    status::OK
}

unsafe extern "C" fn equip(mode: u32, index: u32, location: u32) -> i32 {
    if mode != 7 || index == 0 || index > 65535 || location == 0 || location >= 1 << 22 {
        return status::INVALID_ARGUMENT;
    }
    CALLS.fetch_add(1, Ordering::AcqRel);
    status::OK
}
unsafe extern "C" fn unequip(mode: u32, slot: u32) -> i32 {
    if mode != 7 || !(slot <= 9 || slot == 15) {
        return status::INVALID_ARGUMENT;
    }
    CALLS.fetch_add(1, Ordering::AcqRel);
    status::OK
}
unsafe extern "C" fn use_item(mode: u32, index: u32) -> i32 {
    if mode != 7 || index == 0 || index > 65535 {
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
static ITEM: ItemApiV1 = ItemApiV1 {
    header: ApiHeader::of::<ItemApiV1>(),
    pickup: Some(pickup),
    equip: Some(equip),
    unequip: Some(unequip),
    use_item: Some(use_item),
};

unsafe extern "C" fn send_experimental(
    mode: u32,
    packet: *const u8,
    length: u32,
    report: *mut PacketReportV1,
) -> i32 {
    if mode != 7 || length != 8 || packet.is_null() || report.is_null() {
        return status::INVALID_ARGUMENT;
    }
    let packet = std::slice::from_raw_parts(packet, 8);
    if packet[..2] != [0x3F, 0x0C] {
        return status::INVALID_ARGUMENT;
    }
    report.write(PacketReportV1 {
        state_before: [1, 2, 3, 4, 5, 6, 7, 8],
        state_after: [packet[2], packet[7], 0, 0, 0, 0, 0, 9],
        vtable: 0x013f_57d0,
        table_length: 7,
        prologues: [[0x55, 0x8b, 0xec, 0x83, 0xec, 0x08, 0x8d, 0x45]; 3],
        guard: 0,
        marker_ignored: 1,
    });
    status::OK
}

static PACKET: PacketApiV1 = PacketApiV1 {
    header: ApiHeader::of::<PacketApiV1>(),
    send_experimental: Some(send_experimental),
};

unsafe extern "C" fn query(service: u32, version: u32, out: *mut *const ApiHeader) -> i32 {
    if version != ABI_VERSION {
        return status::UNSUPPORTED_VERSION;
    }
    let table = match service {
        ATTACK_SERVICE => &ATTACK.header,
        SKILL_SERVICE => &SKILL.header,
        NPC_SERVICE => &NPC.header,
        ITEM_SERVICE => &ITEM.header,
        PACKET_SERVICE => &PACKET.header,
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
    let item = api.item().unwrap();
    assert!(item.pickup_supported());
    assert_eq!(item.pickup(7, 4), Ok(true));
    assert_eq!(
        item.pickup(7, 0),
        Err(status::Error(status::INVALID_ARGUMENT))
    );
    assert!(item.equip_supported());
    assert_eq!(item.equip(7, 3, 2), Ok(true));
    assert_eq!(
        item.equip(7, 0, 2),
        Err(status::Error(status::INVALID_ARGUMENT))
    );
    assert_eq!(
        item.equip(7, 3, 0),
        Err(status::Error(status::INVALID_ARGUMENT))
    );
    assert!(item.unequip_supported());
    assert_eq!(item.unequip(7, 9), Ok(true));
    assert_eq!(item.unequip(7, 15), Ok(true));
    assert_eq!(
        item.unequip(7, 10),
        Err(status::Error(status::INVALID_ARGUMENT))
    );
    assert!(item.use_item_supported());
    assert_eq!(item.use_item(7, 5), Ok(true));
    assert_eq!(
        item.use_item(7, 0),
        Err(status::Error(status::INVALID_ARGUMENT))
    );
    assert_eq!(CALLS.load(Ordering::Acquire), 8);
    assert_eq!(
        std::mem::size_of::<ItemApiV1>(),
        std::mem::size_of::<ApiHeader>() + 4 * std::mem::size_of::<usize>()
    );
}

#[test]
fn the_experimental_packet_service_returns_the_state_report() {
    let packet = unsafe { SdkApi::from_query(query) }.packet().unwrap();
    assert!(packet.send_experimental_supported());
    let wire = [0x3F, 0x0C, 0x1A, 0x01, 0, 0, 0, 0xAA];
    let (sent, report) = packet.send_experimental(7, &wire);
    assert_eq!(sent, Ok(true));
    assert_eq!(report.state_before, [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(report.state_after, [0x1A, 0xAA, 0, 0, 0, 0, 0, 9]);
    assert_eq!(report.vtable, 0x013f_57d0);
    assert_eq!(report.table_length, 7);
    assert_eq!(report.prologues[2][..3], [0x55, 0x8b, 0xec]);
    assert_eq!(
        (report.guard, report.marker_ignored),
        (packet::GUARD_NONE, 1)
    );
    // A refusal still returns the report, here the untouched default.
    for refused in [&wire[..7], &[0x98, 0x09, 0, 0, 0, 0, 0, 0][..]] {
        let (result, report) = packet.send_experimental(7, refused);
        assert_eq!(result, Err(status::Error(status::INVALID_ARGUMENT)));
        assert_eq!(report, PacketReportV1::default());
    }
    assert_eq!(
        std::mem::size_of::<PacketApiV1>(),
        std::mem::size_of::<ApiHeader>() + std::mem::size_of::<usize>()
    );
    assert_eq!(std::mem::size_of::<PacketReportV1>(), 56);
}
