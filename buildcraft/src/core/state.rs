use crate::core::dir;
use b173_api::prelude::*;
use std::collections::BTreeMap;
use std::rc::Rc;

pub(crate) const FACING: &str = "facing";

pub(crate) fn when(property: &str, values: &[&str], shown: impl Fn(&str) -> bool) -> Vec<BTreeMap<String, String>>
{
    values
        .iter()
        .filter(|value| shown(value))
        .map(|value| BTreeMap::from([(property.to_owned(), (*value).to_owned())]))
        .collect()
}

// no states means every state
pub(crate) fn cuboids(cuboid: &Cuboid, whens: Vec<BTreeMap<String, String>>) -> Vec<StateCuboid>
{
    if whens.is_empty()
    {
        return vec![StateCuboid { cuboid: cuboid.clone(), when: BTreeMap::new() }];
    }

    whens.into_iter().map(|when| StateCuboid { cuboid: cuboid.clone(), when }).collect()
}

pub(crate) fn face(state: Option<Rc<StateData>>, property: &str) -> Option<i32> { dir::named(state?.get(property)?) }

pub(crate) fn faceAt(world: World, pos: BlockPos, property: &str) -> Option<i32> { face(world.stateAt(pos), property) }

// same block states keep the tile entity
pub(crate) fn set(world: World, pos: BlockPos, property: &str, value: &str)
{
    let Some(block) = world.blockName(pos)
    else
    {
        warn(&format!("no block at {pos:?} to set {property} on"));
        return;
    };

    if let Err(error) = world.setBlockState(pos, StateData::of(block).with(property, value))
    {
        warn(&format!("could not set {property} to {value} at {pos:?}: {error}"));
    }
}
