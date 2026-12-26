pub(crate) mod dir;
pub(crate) mod math;
pub(crate) mod random;
pub(crate) mod sprites;
pub(crate) mod stacks;

use b173_api::{Entity, EntityState, warn};

// false comes first as the default
pub(crate) const FLAG: [&str; 2] = ["false", "true"];

pub(crate) const NAMESPACE: &str = "ic2";

pub(crate) fn store<T>(state: &EntityState<T>, entity: Entity, value: &T)
where T: serde::Serialize + serde::de::DeserializeOwned + Default
{
    if let Err(error) = state.set(entity, value)
    {
        warn(&format!("entity {} state: {error}", entity.id));
    }
}

pub(crate) fn own(name: &str) -> String { format!("{NAMESPACE}:{name}") }

pub(crate) fn blockTexture(name: &str) -> String { format!("ic2:block/{name}") }

pub(crate) fn itemTexture(name: &str) -> String { format!("ic2:item/{name}") }

pub(crate) fn sound(name: &str) -> String { format!("ic2.{name}") }
