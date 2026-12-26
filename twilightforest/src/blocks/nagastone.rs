use super::{Kind, base, texture};
use crate::names::{self, block};
use b173_api::math::Face;
use b173_api::prelude::*;

mod naga
{
    pub const HARDNESS: f32 = 1.5;
    pub const RESISTANCE: f32 = 10.0;
    pub const HEADS: i32 = 4;
    pub const BODIES: i32 = 12;
    pub const FIRST_BODY: i32 = 4;
    pub const BODY_ITEM: i32 = 13;
    pub const HEAD_ITEM: i32 = 1;
    pub const STRAIGHT: i32 = 12;
    pub const DOWN_BEND: i32 = 4;
    pub const UP_BEND: i32 = 8;
    pub const FLAT_BEND: i32 = 15;
}

#[derive(Clone, Copy)]
enum Sprite
{
    FaceLeft,
    FaceRight,
    Cross,
    FaceFront,
    TopTip,
    TopLong,
    BottomTip,
    BottomLong,
    LeftDown,
    RightDown,
    LeftUp,
    RightUp,
    TipLeft,
    LongSide,
    TipRight,
    TurnTop,
}

const SPRITES: [&str; 16] = [
    "nagastone_face_left",
    "nagastone_face_right",
    "nagastone_cross_section",
    "nagastone_face_front",
    "nagastone_top_tip",
    "nagastone_tip_long",
    "nagastone_bottom_tip",
    "nagastone_bottom_long",
    "nagastone_left_down",
    "nagastone_right_down",
    "nagastone_left_up",
    "nagastone_right_up",
    "nagastone_tip_left",
    "nagastone_long_side",
    "nagastone_tip_right",
    "nagastone_turn_top",
];

struct Shape
{
    m_faces: [Sprite; 6],
    m_turns: [u8; 6],
}

const SHAPES: [Shape; 16] =
{
    use Sprite::*;
    [
        Shape { m_faces: [BottomTip, TopTip, FaceFront, Cross, FaceLeft, FaceRight], m_turns: [2, 1, 0, 0, 0, 0] },
        Shape { m_faces: [BottomTip, TopTip, Cross, FaceFront, FaceRight, FaceLeft], m_turns: [1, 2, 0, 0, 0, 0] },
        Shape { m_faces: [BottomTip, TopTip, FaceRight, FaceLeft, FaceFront, Cross], m_turns: [3, 0, 0, 0, 0, 0] },
        Shape { m_faces: [BottomTip, TopTip, FaceLeft, FaceRight, Cross, FaceFront], m_turns: [0, 3, 0, 0, 0, 0] },
        Shape { m_faces: [Cross, TopTip, Cross, TipRight, LeftDown, RightDown], m_turns: [1, 2, 0, 2, 0, 0] },
        Shape { m_faces: [Cross, TopTip, TipLeft, Cross, RightDown, LeftDown], m_turns: [2, 1, 2, 0, 0, 0] },
        Shape { m_faces: [Cross, TopTip, RightDown, LeftDown, Cross, TipLeft], m_turns: [0, 3, 0, 0, 0, 2] },
        Shape { m_faces: [Cross, TopTip, LeftDown, RightDown, TipRight, Cross], m_turns: [3, 0, 0, 0, 2, 0] },
        Shape { m_faces: [BottomTip, Cross, Cross, TipLeft, LeftUp, RightUp], m_turns: [1, 2, 0, 2, 0, 0] },
        Shape { m_faces: [BottomTip, Cross, TipRight, Cross, RightUp, LeftUp], m_turns: [2, 1, 2, 0, 0, 0] },
        Shape { m_faces: [BottomTip, Cross, RightUp, LeftUp, Cross, TipRight], m_turns: [0, 3, 0, 0, 0, 2] },
        Shape { m_faces: [BottomTip, Cross, LeftUp, RightUp, TipLeft, Cross], m_turns: [3, 0, 0, 0, 2, 0] },
        Shape { m_faces: [BottomLong, TopLong, LongSide, LongSide, Cross, Cross], m_turns: [0; 6] },
        Shape { m_faces: [BottomLong, TopLong, Cross, Cross, LongSide, LongSide], m_turns: [1, 1, 0, 0, 0, 0] },
        Shape { m_faces: [Cross, Cross, LongSide, LongSide, LongSide, LongSide], m_turns: [0, 0, 2, 2, 2, 2] },
        Shape { m_faces: [Cross, TurnTop, LongSide, LongSide, LongSide, LongSide], m_turns: [0; 6] },
    ]
};

const DIRECTIONS: [[i32; 3]; 6] = [[0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0], [0, -1, 0], [0, 1, 0]];

// metas count from the item's source meta
pub(crate) fn sourceHead(meta: i32) -> i32 { (meta + naga::HEAD_ITEM) % naga::HEADS }

pub(crate) fn sourceBody(meta: i32) -> i32
{
    (meta + naga::BODY_ITEM - naga::FIRST_BODY) % naga::BODIES + naga::FIRST_BODY
}

// named states in source meta order
const HEAD_FACINGS: [&str; 4] = ["north", "south", "west", "east"];
const BODY_SHAPES: [&str; 12] = [
    "down_north",
    "down_south",
    "down_west",
    "down_east",
    "up_north",
    "up_south",
    "up_west",
    "up_east",
    "x",
    "z",
    "y",
    "flat",
];

pub(crate) fn sourceState(source: i32) -> (&'static str, &'static str, &'static str)
{
    match source
    {
        0..naga::FIRST_BODY => (block::NAGASTONE_HEAD, "facing", HEAD_FACINGS[source as usize]),
        _ => (block::NAGASTONE, "shape", BODY_SHAPES[(source - naga::FIRST_BODY) as usize % BODY_SHAPES.len()]),
    }
}

fn setSource(ctx: &BlockCtx, source: i32)
{
    if !ctx.isAuthority()
    {
        return;
    }

    let (_, property, value): (&str, &str, &str) = sourceState(source);

    // beta notifies neighbours for unchanged states too
    if ctx.stateAt().is_some_and(|state| state.get(property) == Some(value))
    {
        return;
    }

    if let Err(error) = ctx.world().setProperty(ctx.pos(), property, value)
    {
        warn(&format!("nagastone at {:?}: {}", ctx.pos(), error.0));
    }
}

fn headSource(ctx: &BlockCtx) -> usize { names::pick(ctx.stateAt(), "facing", &HEAD_FACINGS).unwrap_or(0) }

fn bodySource(ctx: &BlockCtx) -> usize
{
    names::pick(ctx.stateAt(), "shape", &BODY_SHAPES).unwrap_or(0) + naga::FIRST_BODY as usize
}

fn nagastone(world: World, pos: BlockPos) -> bool
{
    let found: i32 = world.block(pos);
    blockIs(found, block::NAGASTONE) || blockIs(found, block::NAGASTONE_HEAD)
}

fn connection(world: World, pos: BlockPos, skip: [Option<usize>; 2]) -> Option<usize>
{
    (0..DIRECTIONS.len()).filter(|direction| !skip.contains(&Some(*direction))).find(|direction|
    {
        let [dx, dy, dz] = DIRECTIONS[*direction];
        nagastone(world, pos.offset(dx, dy, dz))
    })
}

fn fitHead(world: World, pos: BlockPos) -> Option<i32>
{
    let first: usize = connection(world, pos, [None, None])?;
    let second: Option<usize> = connection(world, pos, [Some(first), None]);
    let level: bool = (1..4).contains(&first) && !second.is_some_and(|second| second <= 3);
    level.then(|| [1, 0, 3, 2][first])
}

fn fitBody(world: World, pos: BlockPos) -> Option<i32>
{
    let first: usize = connection(world, pos, [None, None])?;
    let second: usize = connection(world, pos, [Some(first), None])?;
    if connection(world, pos, [Some(first), Some(second)]).is_some()
    {
        return None;
    }

    let source: i32 = match (first, second)
    {
        (2, 3) | (3, 2) => naga::STRAIGHT,
        _ if first + second == 1 => naga::STRAIGHT + 1,
        _ if first + second == 9 => naga::STRAIGHT + 2,
        (4, other) | (other, 4) => naga::DOWN_BEND | other as i32,
        (5, other) | (other, 5) => naga::UP_BEND | other as i32,
        _ => naga::FLAT_BEND,
    };
    Some(source)
}

struct Head;

#[block_behavior]
impl BlockBehavior for Head
{
    fn onPlaced(&self, ctx: &mut BlockCtx, face: i32)
    {
        let source: i32 = match Face::fromIndex(face)
        {
            Some(Face::North) => 0,
            Some(Face::West) => 2,
            Some(Face::East) => 3,
            _ => 1,
        };
        setSource(ctx, source);
    }

    fn onNeighborChanged(&self, ctx: &mut BlockCtx, _neighbor: i32)
    {
        if !ctx.isAuthority()
        {
            return;
        }

        if let Some(source) = fitHead(ctx.world(), ctx.pos())
        {
            setSource(ctx, source);
        }
    }

    fn textureFor(&self, face: i32, state: &StateData) -> Option<String>
    {
        source(state, "facing", &HEAD_FACINGS).map(|source| faceTexture(source, face))
    }

    fn faceRotations(&self, ctx: &mut BlockCtx) -> Option<[u8; 6]> { Some(SHAPES[headSource(ctx)].m_turns) }
}

struct Body;

#[block_behavior]
impl BlockBehavior for Body
{
    fn onPlaced(&self, ctx: &mut BlockCtx, face: i32)
    {
        let axis: i32 = match Face::fromIndex(face)
        {
            Some(Face::Down | Face::Up) => 2,
            Some(Face::North | Face::South) => 1,
            _ => 0,
        };
        setSource(ctx, naga::STRAIGHT + axis);
    }

    fn onNeighborChanged(&self, ctx: &mut BlockCtx, _neighbor: i32)
    {
        if !ctx.isAuthority()
        {
            return;
        }

        if let Some(source) = fitBody(ctx.world(), ctx.pos())
        {
            setSource(ctx, source);
        }
    }

    fn textureFor(&self, face: i32, state: &StateData) -> Option<String>
    {
        source(state, "shape", &BODY_SHAPES).map(|source| faceTexture(source + naga::FIRST_BODY as usize, face))
    }

    fn faceRotations(&self, ctx: &mut BlockCtx) -> Option<[u8; 6]> { Some(SHAPES[bodySource(ctx)].m_turns) }
}

fn source(state: &StateData, property: &str, values: &[&str]) -> Option<usize>
{
    values.iter().position(|value| state.get(property) == Some(*value))
}

fn faceTexture(source: usize, face: i32) -> String
{
    let shape: &Shape = &SHAPES[source.min(SHAPES.len() - 1)];
    texture(SPRITES[shape.m_faces[face.clamp(0, 5) as usize] as usize])
}

pub(crate) fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    // reserves atlas slots for the hook sprites
    for name in SPRITES
    {
        let _ = b173_api::world::terrainSlot(&texture(name));
    }

    // values stay in stored metadata order
    let heads: Vec<&str> = (0..naga::HEADS).map(|meta| HEAD_FACINGS[sourceHead(meta) as usize]).collect();
    let bodies: Vec<&str> =
        (0..naga::BODIES).map(|meta| BODY_SHAPES[(sourceBody(meta) - naga::FIRST_BODY) as usize]).collect();

    super::put(
        ctx,
        block::NAGASTONE_HEAD,
        base("minecraft:block", "Nagastone Head", Kind::Rock, naga::HARDNESS)
            .resistance(naga::RESISTANCE)
            .texture(&texture("nagastone_face_front"))
            .property(Property::values("facing", &heads))
            .behavior(Head),
    )?;
    super::put(
        ctx,
        block::NAGASTONE,
        base("minecraft:block", "Nagastone", Kind::Rock, naga::HARDNESS)
            .resistance(naga::RESISTANCE)
            .texture(&texture("nagastone_long_side"))
            .property(Property::values("shape", &bodies))
            .behavior(Body),
    )
}
