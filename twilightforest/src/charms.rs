use crate::items::ARMOR_FIRST_SLOT;
use crate::names::item;
use b173_api::prelude::*;
use b173_api::world::{putWhole, takeWhole};

// TFEventListener's charm handling, the charm of life saves a dying player and the charms of keeping hold items
// through death
mod life
{
    pub const FIRST_HEALTH: f64 = 8.0;
    // EntityPlayer.applyArmorCalculations scales by what twenty five armor points leave
    pub const ARMOR_WHOLE: i32 = 25;
    // TFEventListener.applyDeathItems' regeneration, five seconds at one, thirty at four
    pub const FIRST_TICKS: i32 = 100;
    pub const SECOND_TICKS: i32 = 600;
    pub const SECOND_REGEN: i32 = 3;
}

const MAIN_SLOTS: i32 = 36;
const HOTBAR: i32 = 9;
pub(crate) const ARMOR_SLOTS: i32 = 4;
// beta ItemArmor reduces by three eight six and three for helmet chestplate leggings and boots whatever the material
const ARMOR_POINTS: [i32; 4] = [3, 8, 6, 3];

// InventoryPlayer.consumeInventoryItem
fn consume(player: Player, name: &str) -> bool
{
    for slot in 0..MAIN_SLOTS
    {
        let Some(stack) = player.slot(slot).filter(|stack| stack.item.is(name))
        else
        {
            continue;
        };

        let left: Option<ItemStack> = (stack.count > 1).then(|| ItemStack { count: stack.count - 1, ..stack });
        return player.setSlot(slot, left).is_ok();
    }

    false
}

// boots are slot thirty six, the helmet thirty nine
fn armorValue(player: Player) -> i32
{
    let worn: i32 = (0..ARMOR_SLOTS)
        .filter(|piece| player.slot(ARMOR_FIRST_SLOT + piece).is_some())
        .map(|piece| ARMOR_POINTS[(ARMOR_SLOTS - 1 - piece) as usize])
        .sum();
    worn
}

// TFEventListener.willEntityDie
fn fatal(player: Player, health: f64, amount: i32) -> bool
{
    let left: f64 = f64::from(amount * (life::ARMOR_WHOLE - armorValue(player))) / f64::from(life::ARMOR_WHOLE);
    left.ceil() >= health.floor()
}

// EntityTFCharmEffect, a used charm circles its owner's head twice over, half a turn apart
const CHARM_EFFECT: &str = "charm_effect";

mod orbit
{
    pub const RADIUS: f64 = 1.75;
    pub const SPIN: f64 = 5.0;
    pub const LIFETIME: i32 = 200;
    pub const SIZE: f32 = 0.5;
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct Orbit
{
    // EntityTFCharmEffect saves its owner's name
    #[serde(rename = "m_ownerUid", default)]
    m_owner: Option<EntityUid>,
    m_offset: f64,
    m_age: i32,
    m_texture: String,
}

fn release(world: World, owner: &EntityInfo, charm: &str)
{
    let (volume, pitch): (f32, f32) = (1.5, 1.0);
    world.playSound(owner.pos, "mob.zombie.unfect", volume, pitch);

    let texture: String = crate::items::texture(&charm.replace('_', ""));
    let uid: Option<EntityUid> = Entity { world, id: owner.id }.uid();

    for offset in [0.0, std::f64::consts::PI]
    {
        let Ok(effect) = world.spawnEntity(&format!("twilightforest:{CHARM_EFFECT}"), owner.pos)
        else
        {
            warn("cannot spawn the charm effect");
            continue;
        };

        let orbit: Orbit = Orbit { m_owner: uid, m_offset: offset, m_age: 0, m_texture: texture.clone() };
        if let Err(error) = effect.setSynced(&orbit)
        {
            warn(&format!("charm effect: {}", error.0));
        }
    }
}

struct CharmEffect;

#[entity_behavior]
impl EntityBehavior for CharmEffect
{
    fn onTick(&self, entity: Entity, _info: &EntityInfo)
    {
        let world: World = entity.world;
        if !world.isAuthority()
        {
            return;
        }

        let mut state: Orbit = entity.synced();
        state.m_age += 1;

        let owner: Option<EntityInfo> = state.m_owner.and_then(EntityUid::find).filter(|owner| owner.alive);
        let Some(owner) = owner.filter(|_| state.m_age <= orbit::LIFETIME)
        else
        {
            entity.kill();
            return;
        };

        let turn: f64 = f64::from(state.m_age) / orbit::SPIN + state.m_offset;
        let at: [f64; 3] =
            [owner.pos[0] + turn.cos() * orbit::RADIUS, owner.pos[1], owner.pos[2] - turn.sin() * orbit::RADIUS];

        if let Err(error) = entity.setPosition(at)
        {
            warn(&format!("charm effect: {}", error.0));
        }

        if let Err(error) = entity.setSynced(&state)
        {
            warn(&format!("charm effect: {}", error.0));
        }
    }

    // RenderTFCharm, the charm's icon facing the camera at half size
    fn pose(&self, input: &PoseInput) -> Pose
    {
        let state: Orbit = b173_api::fromBytes(&input.synced).unwrap_or_default();
        let mut program: crate::models::Program = crate::models::Program::new();
        program
            .texture(&state.m_texture)
            .faceCamera()
            .scale(orbit::SIZE, orbit::SIZE, orbit::SIZE)
            .normal(0.0, 1.0, 0.0)
            .quad([
                [-0.5, -0.25, 0.0, 0.0, 1.0],
                [0.5, -0.25, 0.0, 1.0, 1.0],
                [0.5, 0.75, 0.0, 1.0, 0.0],
                [-0.5, 0.75, 0.0, 0.0, 0.0],
            ]);
        Pose { pre: Vec::new(), model: program.take() }
    }
}

// TFEventListener.livingHurt, a charm of life in the inventory cancels the killing blow
fn hurt(event: &mut Event)
{
    let EventData::Attack { entity: target, amount, .. } = event.data().clone()
    else
    {
        return;
    };
    let world: World = World { dimension: target.world };
    if target.player.is_none() || !world.isAuthority()
    {
        return;
    }
    let player: Player = Player { id: target.id };
    let entity: Entity = Entity { world, id: target.id };
    let health: f64 = entity.field(EntityField::Health);
    if !fatal(player, health, amount)
    {
        return;
    }
    let second: bool = consume(player, item::CHARM_OF_LIFE_2);
    if !second && !consume(player, item::CHARM_OF_LIFE_1)
    {
        return;
    }

    event.cancel();

    if second
    {
        // the second charm's resistance and fire resistance have no beta stat, its regeneration and full heal stay
        entity.setField(EntityField::Health, entity.field(EntityField::MaxHealth));
        crate::effects::give(entity, crate::effects::Effect::Regeneration, life::SECOND_REGEN, life::SECOND_TICKS);
    }
    else
    {
        entity.setField(EntityField::Health, life::FIRST_HEALTH);
        crate::effects::give(entity, crate::effects::Effect::Regeneration, 0, life::FIRST_TICKS);
    }
    release(
        world,
        &target,
        if second
        {
            item::CHARM_OF_LIFE_2
        }
        else
        {
            item::CHARM_OF_LIFE_1
        },
    );
}

// what a player kept through death in saved player data so a quit or a restart before respawn loses nothing
#[derive(Serialize, Deserialize, Default)]
struct Kept
{
    m_slots: Vec<(i32, WholeStack)>,
    m_charm: Option<String>,
}

// the store before whole stacks, still read so a save from then gets its items back
#[derive(Serialize, Deserialize, Default)]
struct Legacy
{
    m_slots: Vec<Stored>,
    m_charm: Option<String>,
}

// an item by name so the store outlives any change of numeric ids
#[derive(Serialize, Deserialize, Default)]
struct Stored
{
    m_slot: i32,
    m_item: String,
    m_count: i32,
    m_damage: i32,
}

const KEPT_KEY: &str = "kept_whole";
const LEGACY_KEY: &str = "kept";

fn take(player: Player, slots: impl Iterator<Item = i32>, kept: &mut Kept)
{
    for slot in slots
    {
        match takeWhole(StackRef::Inventory { player: player.id, slot }, i32::MAX, false)
        {
            Ok(Some(whole)) => kept.m_slots.push((slot, whole)),
            Ok(None) =>
            {}
            Err(error) => warn(&format!("kept slot {slot} not taken: {}", error.0)),
        }
    }
}

fn heldSlot(player: Player) -> Option<i32>
{
    let held: ItemStack = player.held()?;
    (0..HOTBAR).find(|slot| player.slot(*slot).is_some_and(|stack| stack == held))
}

// TFEventListener.livingDies, the best charm of keeping decides what is set aside, tower keys always are
fn died(event: &mut Event)
{
    let EventData::Death { entity: target, .. } = event.data().clone()
    else
    {
        return;
    };
    let world: World = World { dimension: target.world };
    if target.player.is_none() || !world.isAuthority()
    {
        return;
    }

    let player: Player = Player { id: target.id };
    // a store left from an earlier death that was never restored keeps its items
    let mut kept: Kept = player.data(KEPT_KEY);
    let before: usize = kept.m_slots.len();
    let armor = || ARMOR_FIRST_SLOT..ARMOR_FIRST_SLOT + ARMOR_SLOTS;

    if consume(player, item::CHARM_OF_KEEPING_3)
    {
        take(player, armor().chain(0..MAIN_SLOTS), &mut kept);
        kept.m_charm = Some(item::CHARM_OF_KEEPING_3.to_owned());
    }
    else if consume(player, item::CHARM_OF_KEEPING_2)
    {
        take(player, armor().chain(0..HOTBAR), &mut kept);
        kept.m_charm = Some(item::CHARM_OF_KEEPING_2.to_owned());
    }
    else if consume(player, item::CHARM_OF_KEEPING_1)
    {
        let held: Option<i32> = heldSlot(player);
        take(player, armor().chain(held), &mut kept);
        kept.m_charm = Some(item::CHARM_OF_KEEPING_1.to_owned());
    }
    let keys: Vec<i32> =
        (0..MAIN_SLOTS).filter(|slot| player.slot(*slot).is_some_and(|stack| stack.item.is(item::TOWER_KEY))).collect();
    take(player, keys.into_iter(), &mut kept);

    if kept.m_slots.len() == before && kept.m_charm.is_none()
    {
        return;
    }

    if let Err(error) = player.setData(KEPT_KEY, &kept)
    {
        warn(&format!("kept items not saved so they drop: {}", error.0));
        let fresh: Vec<(i32, WholeStack)> = kept.m_slots.split_off(before);
        put(player, fresh);
    }
}

// a kept stack goes back to its slot and what does not fit there into the inventory or at the player's feet
fn put(player: Player, slots: Vec<(i32, WholeStack)>)
{
    for (slot, whole) in slots
    {
        let left: i32 =
            putWhole(StackRef::Inventory { player: player.id, slot }, whole.clone(), false).unwrap_or_else(|error|
            {
                warn(&format!("kept slot {slot} not put back: {}", error.0));
                whole.count
            });
        if left <= 0
        {
            continue;
        }

        if let Err(error) = player.giveWhole(WholeStack { count: left, ..whole })
        {
            warn(&format!("kept item lost: {}", error.0));
        }
    }
}

// a kept item from the old store goes back to its slot or into the inventory or at the player's feet
fn putStored(player: Player, slots: Vec<Stored>)
{
    for stored in slots
    {
        let stack: ItemStack = ItemStack::of(stored.m_item.as_str(), stored.m_count).withDamage(stored.m_damage);
        if player.slot(stored.m_slot).is_none() && player.setSlot(stored.m_slot, Some(stack.clone())).is_ok()
        {
            continue;
        }

        if player.give(stack.clone()).is_ok()
        {
            continue;
        }

        let Some(info) = player.info()
        else
        {
            warn("kept item lost with no player to drop it at");
            continue;
        };
        let world: World = World { dimension: info.world };
        if let Err(error) = world.spawnItem(info.pos, stack)
        {
            warn(&format!("kept item lost: {}", error.0));
        }
    }
}

// TFEventListener.onPlayerRespawn, the store is cleared before the items come back so nothing doubles
fn restore(player: Player)
{
    let Some(info) = player.info().filter(|info| World { dimension: info.world }.isAuthority() && info.alive)
    else
    {
        return;
    };
    let kept: Kept = player.data(KEPT_KEY);
    let legacy: Legacy = player.data(LEGACY_KEY);
    let fresh: bool = !kept.m_slots.is_empty() || kept.m_charm.is_some();
    let old: bool = !legacy.m_slots.is_empty() || legacy.m_charm.is_some();
    if !fresh && !old
    {
        return;
    }

    if fresh
    {
        if let Err(error) = player.setData(KEPT_KEY, &Kept::default())
        {
            warn(&format!("kept items stay stored: {}", error.0));
            return;
        }

        put(player, kept.m_slots);
    }

    if old
    {
        if let Err(error) = player.setData(LEGACY_KEY, &Legacy::default())
        {
            warn(&format!("old kept items stay stored: {}", error.0));
            return;
        }

        putStored(player, legacy.m_slots);
    }

    if let Some(charm) = kept.m_charm.or(legacy.m_charm)
    {
        release(World { dimension: info.world }, &info, &charm);
    }
}

fn respawned(event: &mut Event)
{
    if let EventData::Player { player, .. } = event.data().clone()
    {
        restore(Player { id: player });
    }
}

pub(crate) fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    ctx.entities().register(
        CHARM_EFFECT,
        EntitySpec
        {
            template: Identifier::parse("minecraft:projectile").ok(),
            size: Some([0.25, 0.25]),
            tracking_range: Some(64),
            update_frequency: Some(1),
            model: Some(EntityModelSpec { shadow: 0.0, ..EntityModelSpec::default() }),
            ..EntitySpec::default()
        },
        Some(std::rc::Rc::new(CharmEffect)),
    )?;
    ctx.events().on::<LivingHurt>(Priority::High, hurt)?;
    ctx.events().on::<LivingDeath>(Priority::High, died)?;
    ctx.events().on::<PlayerRespawn>(Priority::Normal, respawned)?;
    ctx.events().on::<PlayerLogin>(Priority::Normal, respawned)?;
    Ok(())
}
