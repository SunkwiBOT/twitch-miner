use super::*;

fn mines(plan: &Plan) -> bool {
    plan.slots
        .iter()
        .any(|slot| slot.purpose.kind() == SlotPurposeKind::Drop)
}

// ! Whether a place stays empty for a channel the account left: `back` is the plan that watches it.
// Points or a Drop may take the place. Fewer channels watched is no empty place when Twitch credits
// no more of them, the Drop's own channel then being one of the points channels.
pub fn left_empty(plan: &Plan, back: &Plan, channel_id: &str) -> bool {
    let full = plan.slots.len() >= plan.capacity as usize && (mines(plan) || !mines(back));

    plan.slots.len() < back.slots.len()
        && !full
        && back.slots.iter().any(|slot| slot.channel.id == channel_id)
}
