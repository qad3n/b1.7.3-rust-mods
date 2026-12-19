use crate::display::Category;
use crate::spawner;
use b173_api::prelude::*;
use std::cell::{RefCell, RefMut};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

const ANY_DAMAGE: i32 = -1;
// blue italics as later REI versions name the owning mod under an item
const ORIGIN_STYLE: &str = "§9§o";
const CHEST: &str = "minecraft:chest";

// an item and damage pair, the identity every list, filter and recipe lookup works on
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub(crate) struct Key
{
    pub m_id: i32,
    pub m_damage: i32,
}

impl Key
{
    pub(crate) fn of(stack: &StackData) -> Self { Self { m_id: stack.id, m_damage: stack.damage } }

    pub(crate) fn ofStack(stack: &ItemStack) -> Option<Self>
    {
        stack.item.id().ok().map(|id| Self { m_id: id, m_damage: stack.damage })
    }

    // the id alone finds the mod so damaged tools match too, only a spawner keeps the mob it holds
    fn origin(self) -> Self
    {
        if spawner::held(&self)
        {
            self
        }
        else
        {
            Self { m_id: self.m_id, m_damage: 0 }
        }
    }

    // a recipe ingredient with damage -1 takes every damage of its item
    pub(crate) fn accepts(self, other: Self) -> bool
    {
        self.m_id == other.m_id && (self.wildcard() || self.m_damage == other.m_damage)
    }

    pub(crate) fn wildcard(self) -> bool { self.m_damage == ANY_DAMAGE }

    pub(crate) fn stack(self, count: i32) -> ItemStack
    {
        ItemStack::fromRaw(StackData { id: self.m_id, count, damage: self.m_damage.max(0) })
    }
}

pub(crate) struct Entry
{
    pub m_key: Key,
    pub m_max: i32,
    pub m_name: String,
    pub m_search: String,
    pub m_namespace: String,
    pub m_vanilla: bool,
}

impl Entry
{
    // vanilla first then each mod by namespace keeping id order inside a group
    fn group(&self) -> (bool, &str) { (!self.m_vanilla, &self.m_namespace) }
}

pub(crate) struct Catalog
{
    pub m_entries: Vec<Entry>,
    pub m_recipes: Vec<RecipeView>,
    pub m_loot: Vec<LootView>,
    pub m_machines: Vec<MachineView>,
    m_byKey: HashMap<Key, usize>,
    m_origins: HashMap<Key, String>,
    m_mods: HashMap<String, String>,
    m_details: RefCell<HashMap<i32, Rc<[String]>>>,
    m_members: RefCell<HashMap<Identifier, Rc<[Key]>>>,
    m_chest: Option<Key>,
    m_features: Rc<Vec<FeatureInfo>>,
    m_containers: Vec<FluidContainerSpec>,
    pub m_generation: i32,
}

thread_local!
{
    static CATALOG: RefCell<Option<Rc<Catalog>>> = const { RefCell::new(None) };
}

// built on first use, after every mod registered its items and recipes
// rebuilt whenever the loader remaps ids or rebuilds recipes, as on joining a server with its own recipe table
pub(crate) fn get() -> Rc<Catalog>
{
    let generation: i32 = contentGeneration();

    CATALOG.with(|cached|
    {
        let mut cached: RefMut<Option<Rc<Catalog>>> = cached.borrow_mut();
        match cached.as_ref().filter(|catalog| catalog.m_generation == generation)
        {
            Some(catalog) => Rc::clone(catalog),
            None => Rc::clone(cached.insert(Rc::new(Catalog::build(generation)))),
        }
    })
}

pub(crate) fn inputs(recipe: &RecipeView) -> Vec<Key>
{
    match &recipe.shape
    {
        RecipeShape::Shaped { inputs, .. } => inputs.iter().flatten().map(Key::of).collect(),
        RecipeShape::Shapeless { inputs } => inputs.iter().map(Key::of).collect(),
        RecipeShape::Smelting { input } => vec![Key::of(input)],
    }
}

impl Catalog
{
    fn build(generation: i32) -> Self
    {
        let mut entries: Vec<Entry> = itemCatalog().into_iter().filter_map(Self::listed).collect();
        entries.sort_by(|left, right| left.group().cmp(&right.group()));

        let spawners: Vec<Entry> = spawner::stacks().into_iter().filter_map(Self::named).collect();
        // each mob's spawner sits right after the plain one even when its mob comes from a mod
        let at: usize = spawners
            .first()
            .and_then(|first| entries.iter().position(|entry| entry.m_key.m_id == first.m_key.m_id))
            .map_or(entries.len(), |index| index + 1);
        entries.splice(at..at, spawners);

        let mut words: HashMap<i32, String> = HashMap::new();
        for entry in &mut entries
        {
            let tagged: &String = words.entry(entry.m_key.m_id).or_insert_with(|| tagWords(entry.m_key.m_id));
            entry.m_search.push_str(tagged);
        }

        let byKey: HashMap<Key, usize> =
            entries.iter().enumerate().map(|(index, entry)| (entry.m_key, index)).collect();
        let names: HashMap<String, String> = names(&entries);
        let origins: HashMap<Key, String> = origins(&entries, &names);
        let mods: HashMap<String, String> =
            names.into_iter().map(|(namespace, name)| (namespace, name.to_lowercase())).collect();

        Self
        {
            m_entries: entries,
            m_recipes: recipeList(),
            m_loot: lootList(),
            m_machines: machineList(),
            m_byKey: byKey,
            m_origins: origins,
            m_mods: mods,
            m_details: RefCell::new(HashMap::new()),
            m_members: RefCell::new(HashMap::new()),
            m_chest: ItemRef::from(CHEST).id().ok().map(|id| Key { m_id: id, m_damage: 0 }),
            m_features: featureList(),
            m_containers: fluidContainers(),
            m_generation: generation,
        }
    }

    fn listed(stack: ItemStack) -> Option<Entry>
    {
        let key: Key = Key::ofStack(&stack)?;
        let name: String = displayName(&key.stack(1));
        let registered: Option<Identifier> = nameOf(RegistryKind::Item, key.m_id);
        let namespace: String = registered.as_ref().map(|id| id.namespace().to_owned()).unwrap_or_default();

        Some(Entry
        {
            m_key: key,
            m_max: stack.count,
            m_search: name.to_lowercase(),
            m_name: name,
            m_namespace: namespace,
            m_vanilla: registered.as_ref().is_some_and(Identifier::isVanilla),
        })
    }

    // a spawner belongs to the mod of the mob it holds
    fn named((stack, name, mob): (ItemStack, String, Identifier)) -> Option<Entry>
    {
        let mut entry: Entry = Self::listed(stack)?;
        entry.m_search = name.to_lowercase();
        entry.m_name = name;
        entry.m_namespace = mob.namespace().to_owned();
        entry.m_vanilla = mob.isVanilla();
        Some(entry)
    }

    pub(crate) fn entry(&self, key: Key) -> Option<&Entry>
    {
        self.m_byKey.get(&key).map(|index| &self.m_entries[*index])
    }

    pub(crate) fn origin(&self, key: Key) -> Option<&str> { self.m_origins.get(&key.origin()).map(String::as_str) }

    // asked of the host once per item id, so hovering costs nothing after the first frame
    pub(crate) fn details(&self, id: i32) -> Rc<[String]>
    {
        Rc::clone(self.m_details.borrow_mut().entry(id).or_insert_with(|| self.detail(id).into()))
    }

    // the registry id, then every item tag and the tags of the block it places
    fn detail(&self, id: i32) -> Vec<String>
    {
        let Some(item) = nameOf(RegistryKind::Item, id)
        else
        {
            return Vec::new();
        };

        let mut lines: Vec<String> = vec![item.to_string()];
        lines.extend(self.tags(id).iter().map(|tag| format!("#{tag}")));
        lines.extend(self.generated(&item));
        lines.extend(self.holds(&item));
        lines
    }

    // the worldgen features of any mod that place this block, by name and dimension
    fn generated(&self, item: &Identifier) -> Vec<String>
    {
        self.m_features
            .iter()
            .filter(|feature| match &feature.spec.kind
            {
                FeatureKind::Ore(ore) => ore.block == *item,
                FeatureKind::Tree(tree) => tree.log == *item || tree.leaves == *item,
                FeatureKind::Custom => false,
            })
            .map(|feature|
            {
                let off: &str = if feature.enabled { "" } else { ", turned off" };
                format!("Generates in {} by {}{off}", feature.spec.dimension, feature.id)
            })
            .collect()
    }

    // the fluid a container item holds
    fn holds(&self, item: &Identifier) -> Vec<String>
    {
        self.m_containers
            .iter()
            .filter(|container| container.full == *item)
            .map(|container| format!("Holds {} mB of {}", container.amount, container.fluid))
            .collect()
    }

    pub(crate) fn name(&self, key: Key) -> String
    {
        self.entry(key).map_or_else(|| displayName(&key.stack(1)), |entry| entry.m_name.clone())
    }

    // the damage a wildcard ingredient shows at one step of its cycle through every damage listed for its item
    pub(crate) fn variant(&self, key: Key, step: usize) -> Key
    {
        if key.m_damage != ANY_DAMAGE
        {
            return key;
        }

        let count: usize = self.damages(key).count();
        self.damages(key).nth(step % count.max(1)).unwrap_or(Key { m_id: key.m_id, m_damage: 0 })
    }

    pub(crate) fn recipesFor(&self, key: Key) -> Vec<usize>
    {
        (0..self.m_recipes.len()).filter(|index| Key::of(&self.m_recipes[*index].output) == key).collect()
    }

    pub(crate) fn usagesOf(&self, key: Key) -> Vec<usize>
    {
        (0..self.m_recipes.len())
            .filter(|index| inputs(&self.m_recipes[*index]).iter().any(|input| input.accepts(key)))
            .collect()
    }

    // tables dropping the item, as a mob, a broken block or a chest
    // machine recipes giving the item, as machine and recipe indices
    pub(crate) fn machineRecipesFor(&self, key: Key) -> Vec<(usize, usize)>
    {
        self.machineRecipes(|recipe| slotsAccept(&recipe.outputs, key))
    }

    // machine recipes taking the item, every recipe of a machine the item runs
    pub(crate) fn machineUsagesOf(&self, key: Key) -> Vec<(usize, usize)>
    {
        let stations: Vec<usize> =
            (0..self.m_machines.len()).filter(|machine| station(&self.m_machines[*machine], key)).collect();
        let mut found: Vec<(usize, usize)> = Vec::new();

        for (machine, view) in self.m_machines.iter().enumerate()
        {
            let all: bool = stations.contains(&machine);
            let recipes = view.recipes.iter().enumerate().filter(|(_, recipe)| all || slotsAccept(&recipe.inputs, key));
            found.extend(recipes.map(|(recipe, _)| (machine, recipe)));
        }

        found
    }

    // crafting or smelting when a mod named the item one of their workstations
    pub(crate) fn vanillaStations(&self, key: Key) -> Vec<Category>
    {
        self.m_machines
            .iter()
            .filter(|view| station(view, key))
            .filter_map(|view| match (view.id.isVanilla(), view.id.path())
            {
                (true, CRAFTING) => Some(Category::Crafting),
                (true, SMELTING) => Some(Category::Smelting),
                _ => None,
            })
            .collect()
    }

    fn machineRecipes(&self, wanted: impl Fn(&MachineRecipeView) -> bool) -> Vec<(usize, usize)>
    {
        let mut found: Vec<(usize, usize)> = Vec::new();

        for (machine, view) in self.m_machines.iter().enumerate()
        {
            let recipes = view.recipes.iter().enumerate().filter(|(_, recipe)| wanted(recipe));
            found.extend(recipes.map(|(recipe, _)| (machine, recipe)));
        }

        found
    }

    pub(crate) fn lootFor(&self, key: Key) -> Vec<usize>
    {
        (0..self.m_loot.len())
            .filter(|index| self.m_loot[*index].drops.iter().any(|drop| Key::of(&drop.stack).accepts(key)))
            .collect()
    }

    // tables of what the item is the source of, a block's drops, a spawner's mob or a chest's loot
    pub(crate) fn lootFrom(&self, key: Key) -> Vec<usize>
    {
        (0..self.m_loot.len()).filter(|index| self.source(&self.m_loot[*index].source) == Some(key)).collect()
    }

    // the stack standing for a table's source, a mob through its spawner
    pub(crate) fn source(&self, source: &LootSource) -> Option<Key>
    {
        match source
        {
            LootSource::Block { block, meta } => Some(Key { m_id: *block, m_damage: *meta }),
            LootSource::Entity { entity } => spawner::key(entity),
            LootSource::Chest { .. } => self.m_chest,
        }
    }

    pub(crate) fn tags(&self, id: i32) -> BTreeSet<Identifier> { tags(id) }

    // every item a tag holds, a block member through its item, each damage of a member taken
    pub(crate) fn members(&self, tag: &Identifier) -> Rc<[Key]>
    {
        Rc::clone(self.m_members.borrow_mut().entry(tag.clone()).or_insert_with(|| members(tag).into()))
    }

    // a search matches every word against the name and tags, @word against the owning mod id or name
    pub(crate) fn search(&self, query: &str) -> Vec<usize>
    {
        let lowered: String = query.to_lowercase();
        let words: Vec<&str> = lowered.split_whitespace().collect();
        (0..self.m_entries.len())
            .filter(|index|
            {
                let entry: &Entry = &self.m_entries[*index];

                words.iter().all(|word| match word.strip_prefix('@')
                {
                    Some(owner) => self.owned(entry, owner),
                    None => entry.m_search.contains(word),
                })
            })
            .collect()
    }

    fn owned(&self, entry: &Entry, owner: &str) -> bool
    {
        entry.m_namespace.contains(owner)
            || self.m_mods.get(&entry.m_namespace).is_some_and(|name| name.contains(owner))
    }

    // outputs of crafting recipes the held items cover right now, smelting needs a furnace and is left out
    pub(crate) fn craftable(&self, held: &[(Key, i32)]) -> Vec<Key>
    {
        let mut outputs: Vec<Key> = self
            .m_recipes
            .iter()
            .filter(|recipe| !matches!(recipe.shape, RecipeShape::Smelting { .. }) && covers(held, &inputs(recipe)))
            .map(|recipe| Key::of(&recipe.output))
            .collect();
        outputs.sort_by_key(|key| (key.m_id, key.m_damage));
        outputs.dedup();
        outputs
    }

    fn damages(&self, key: Key) -> impl Iterator<Item = Key> + '_
    {
        self.m_entries.iter().map(|entry| entry.m_key).filter(move |listed| key.accepts(*listed))
    }
}

// item and block tags holding the item
fn tags(id: i32) -> BTreeSet<Identifier>
{
    let Some(item) = nameOf(RegistryKind::Item, id)
    else
    {
        return BTreeSet::new();
    };

    let mut tags: BTreeSet<Identifier> = tagsOf(RegistryKind::Item, &item).into_iter().collect();
    // the item form of a block shares its numeric id and its name
    if let Some(block) = nameOf(RegistryKind::Block, id).filter(|block| *block == item)
    {
        tags.extend(tagsOf(RegistryKind::Block, &block));
    }

    tags
}

// tag paths read as words on their own lines so no search word spans two tags
fn tagWords(id: i32) -> String
{
    tags(id).iter().map(|tag| format!("\n{}", tag.path().replace(['_', '/'], " "))).collect()
}

// the shown name of every namespace with listed items, asking the host once per namespace
fn names(entries: &[Entry]) -> HashMap<String, String>
{
    let mut names: HashMap<String, String> = HashMap::new();

    for entry in entries.iter().filter(|entry| !entry.m_namespace.is_empty())
    {
        names.entry(entry.m_namespace.clone()).or_insert_with(|| shown(&entry.m_namespace));
    }

    names
}

fn shown(namespace: &str) -> String
{
    let name: String = modName(namespace);
    if name.is_empty()
    {
        namespace.to_owned()
    }
    else
    {
        name
    }
}

// one tooltip line per item id
fn origins(entries: &[Entry], names: &HashMap<String, String>) -> HashMap<Key, String>
{
    entries
        .iter()
        .filter_map(|entry|
        {
            names.get(&entry.m_namespace).map(|name| (entry.m_key.origin(), format!("{ORIGIN_STYLE}{name}")))
        })
        .collect()
}

fn members(tag: &Identifier) -> Vec<Key>
{
    let name: String = tag.to_string();
    let mut ids: BTreeSet<Identifier> = tagValues(RegistryKind::Item, &name).into_iter().collect();
    ids.extend(tagValues(RegistryKind::Block, &name));

    let mut keys: Vec<Key> = ids
        .iter()
        .filter_map(|id| ItemRef::Named(id.clone()).id().ok())
        .map(|id| Key { m_id: id, m_damage: ANY_DAMAGE })
        .collect();
    keys.dedup();
    keys
}

// greedy, exact damages first so a wildcard ingredient never takes the one stack an exact ingredient needs
pub(crate) fn covers(held: &[(Key, i32)], needed: &[Key]) -> bool
{
    let mut left: Vec<(Key, i32)> = held.to_vec();
    let mut ordered: Vec<Key> = needed.to_vec();
    ordered.sort_by_key(|key| key.wildcard());

    ordered.iter().all(|ingredient|
    {
        match left.iter_mut().find(|(have, count)| *count > 0 && ingredient.accepts(*have))
        {
            Some((_, count)) =>
            {
                *count -= 1;
                true
            }

            None => false,
        }
    })
}

const CRAFTING: &str = "crafting";
const SMELTING: &str = "smelting";

fn slotsAccept(slots: &[MachineSlot], key: Key) -> bool
{
    slots.iter().flat_map(|slot| slot.stacks.iter()).any(|stack| Key::of(stack).accepts(key))
}

fn station(view: &MachineView, key: Key) -> bool
{
    view.workstations.iter().any(|stack| Key::of(stack).m_id == key.m_id)
}
