use b173_api::prelude::*;
use b173_api::world::itemSlot;
use std::cell::Cell;

const BLANK: &str = "blank_disc";
const BURNED: &str = "burned_disc";
const BURNED_SPRITE: &str = "discs:item/burned_disc";
// recipe stack damage that takes every damage value of an item
const ANY_DAMAGE: i32 = -1;
const SCREEN: &str = "burn";
const BURN: &str = "burn";
const PLAY: &str = "play";
const SONG: &str = "discs:song";
const PROGRESS: &str = "discs:burning";
const JUKEBOX: &str = "minecraft:jukebox";
const EMPTY_JUKEBOX: i32 = 0;
const INVENTORY_SLOTS: i32 = 36;
const MAX_LINK: usize = 512;
const SECONDS_PER_MINUTE: i64 = 60;
const TICKS_PER_SECOND: i64 = 20;
const BYTES_PER_MEGABYTE: i64 = 1024 * 1024;

mod config
{
    pub const MINUTES: &str = "burn.max_minutes";
    pub const MEGABYTES: &str = "burn.max_megabytes";
    pub const DEFAULT_MINUTES: i64 = 10;
    pub const DEFAULT_MEGABYTES: i64 = 20;
    pub const MOST_MINUTES: i64 = 60;
    pub const MOST_MEGABYTES: i64 = 100;
}

mod keys
{
    pub const BACKSPACE: i32 = 14;
    pub const ENTER: i32 = 28;
    // lwjgl types control v as this character
    pub const PASTE: char = '\u{16}';
}

mod layout
{
    pub const WIDTH: i32 = 220;
    pub const HEIGHT: i32 = 92;
    pub const TITLE_Y: i32 = 8;
    pub const FIELD_X: i32 = 10;
    pub const FIELD_Y: i32 = 26;
    pub const FIELD_WIDTH: i32 = 200;
    pub const FIELD_HEIGHT: i32 = 16;
    pub const TEXT_INSET: i32 = 4;
    pub const HINT_Y: i32 = 46;
    pub const BUTTON_Y: i32 = 62;
    pub const BUTTON_WIDTH: i32 = 96;
    pub const BUTTON_HEIGHT: i32 = 20;
    pub const CANCEL_X: i32 = 114;
    // the caret blinks on and off every six ticks as in vanilla text fields
    pub const BLINK_TICKS: i32 = 6;
}

mod color
{
    pub const TITLE: u32 = 0x404040;
    pub const HINT: u32 = 0x707070;
    pub const BORDER: u32 = 0xFFA0A0A0;
    pub const FIELD: u32 = 0xFF000000;
    pub const TEXT: u32 = 0xE0E0E0;
}

mod button
{
    pub const BURN: i32 = 0;
    pub const CANCEL: i32 = 1;
}

// what a burned disc holds, kept as a component on its stack
#[derive(Serialize, Deserialize, Default)]
struct Burned
{
    hash: String,
    title: String,
    seconds: i32,
}

#[derive(Serialize, Deserialize)]
struct Started
{
    world: i32,
    pos: BlockPos,
    song: Song,
}

// the one import a server runs at a time, the player it is for and how long it has run
#[derive(Clone, Copy)]
struct Burn
{
    m_job: i32,
    m_player: i32,
    m_ticks: i64,
}

thread_local!
{
    static BURNING: Cell<Option<Burn>> = const { Cell::new(None) };
}

struct BlankDisc;

#[item_behavior]
impl ItemBehavior for BlankDisc
{
    fn onRightClick(&self, world: World, player: Player, _stack: ItemStack) -> Use
    {
        if world.isAuthority()
            && let Err(error) = player.openScreen(SCREEN, None, Vec::new())
        {
            warn(&format!("burn screen did not open: {error}"));
        }

        Use::Pass
    }

    // the disc being burned counts the seconds in its name so the player sees the burn still runs
    fn name(&self, _stack: ItemStack) -> Option<String>
    {
        let seconds: Option<i64> = stackComponent(StackRef::Hooked, PROGRESS);
        seconds.map(|seconds| {
            let (minutes, rest): (i64, i64) = (seconds / SECONDS_PER_MINUTE, seconds % SECONDS_PER_MINUTE);
            format!("{} {minutes}:{rest:02}", translate("item.discs.blank_disc.burning"))
        })
    }
}

struct BurnedDisc;

#[item_behavior]
impl ItemBehavior for BurnedDisc
{
    // as ItemRecord.onItemUse the disc goes into an empty jukebox and every player near it hears the song from its start
    fn onUseOnBlock(&self, world: World, player: Player, _stack: ItemStack, pos: BlockPos, _face: i32) -> Use
    {
        let empty: bool = world.is(pos, JUKEBOX) && world.meta(pos) == EMPTY_JUKEBOX;
        if !empty || !world.isAuthority()
        {
            return Use::Pass;
        }

        let burned: Burned = stackComponent(StackRef::Held { player: player.id }, SONG);
        if burned.hash.is_empty()
        {
            return Use::Pass;
        }

        if let Err(error) = insertHeld(world, pos, player)
        {
            warn(&format!("disc did not go in: {error}"));
            return Use::Pass;
        }

        let song: Song = Song { hash: burned.hash, title: burned.title, start: world.time() };
        if let Err(error) =
            send(PLAY, Target::Tracking(world.dimension, pos), &Started { world: world.dimension, pos, song })
        {
            warn(&format!("song did not reach the players: {error}"));
        }

        Use::Done(None)
    }

    // damage one to nine picks a record look and discs burned before that keep damage zero and their own look
    fn icon(&self, damage: i32) -> i32
    {
        let sprite: String =
            match usize::try_from(damage.saturating_sub(1)).ok().and_then(|index| super::DISCS.get(index))
            {
                Some(disc) => super::sprite(disc),
                None => BURNED_SPRITE.to_owned(),
            };
        itemSlot(&sprite).unwrap_or(0)
    }

    // the song title names the disc and a disc without one keeps the item name
    fn name(&self, _stack: ItemStack) -> Option<String>
    {
        let burned: Burned = stackComponent(StackRef::Hooked, SONG);
        (!burned.title.is_empty()).then_some(burned.title)
    }
}

// the same song always gets the same record look
fn look(hash: &str) -> i32
{
    const STEP: u32 = 31;

    let mixed: u32 = hash.bytes().fold(0, |sum, byte| sum.wrapping_mul(STEP).wrapping_add(u32::from(byte)));
    let looks: u32 = super::DISCS.len() as u32;
    (mixed % looks) as i32 + 1
}

#[derive(Default)]
struct BurnScreen
{
    m_link: String,
    m_ticks: i32,
}

impl BurnScreen
{
    // the end of a long link stays in view as it is typed
    fn shown(&self) -> &str
    {
        let room: i32 = layout::FIELD_WIDTH - layout::TEXT_INSET * 2;
        let mut start: usize = 0;
        while textWidth(&self.m_link[start..]) > room
        {
            start += self.m_link[start..].chars().next().map_or(1, char::len_utf8);
        }
        &self.m_link[start..]
    }

    fn add(&mut self, text: &str)
    {
        for character in text.chars().filter(|character| !character.is_control())
        {
            if self.m_link.len() + character.len_utf8() > MAX_LINK
            {
                return;
            }
            self.m_link.push(character);
        }
    }

    fn submit(&mut self)
    {
        let link: String = self.m_link.trim().to_owned();
        if link.is_empty()
        {
            return;
        }

        if let Err(error) = send(BURN, Target::Server, &link)
        {
            warn(&format!("burn request was not sent: {error}"));
        }

        if let Some(player) = localPlayer()
        {
            player.closeScreen();
        }
    }
}

impl Screen for BurnScreen
{
    fn init(&mut self, _width: i32, _height: i32, _pos: Option<BlockPos>, _data: &[u8]) { *self = Self::default(); }

    fn draw(&mut self, draw: &mut Draw, _mouse: [i32; 2], _partial: f32)
    {
        draw.panel(0, 0, layout::WIDTH, layout::HEIGHT);

        // centered always draws a shadow and container titles draw flat
        let title: String = translate("gui.discs.burn.title");
        draw.text((layout::WIDTH - textWidth(&title)) / 2, layout::TITLE_Y, &title, color::TITLE);

        let (x, y, width, height): (i32, i32, i32, i32) =
            (layout::FIELD_X, layout::FIELD_Y, layout::FIELD_WIDTH, layout::FIELD_HEIGHT);
        draw.rect(x - 1, y - 1, width + 2, height + 2, color::BORDER);
        draw.rect(x, y, width, height, color::FIELD);

        let caret: &str = if self.m_ticks / layout::BLINK_TICKS % 2 == 0
        {
            "_"
        }
        else
        {
            ""
        };
        let textY: i32 = y + (height - layout::TEXT_INSET * 2) / 2;
        draw.shadowed(x + layout::TEXT_INSET, textY, &format!("{}{caret}", self.shown()), color::TEXT);

        draw.text(layout::FIELD_X, layout::HINT_Y, &translate("gui.discs.burn.hint"), color::HINT);
        draw.button(
            button::BURN,
            layout::FIELD_X,
            layout::BUTTON_Y,
            layout::BUTTON_WIDTH,
            layout::BUTTON_HEIGHT,
            &translate("gui.discs.burn.done"),
        );
        draw.button(
            button::CANCEL,
            layout::CANCEL_X,
            layout::BUTTON_Y,
            layout::BUTTON_WIDTH,
            layout::BUTTON_HEIGHT,
            &translate("gui.cancel"),
        );
    }

    fn button(&mut self, id: i32)
    {
        match id
        {
            button::BURN => self.submit(),
            button::CANCEL =>
            {
                if let Some(player) = localPlayer()
                {
                    player.closeScreen();
                }
            }
            _ =>
            {}
        }
    }

    fn key(&mut self, character: char, key: i32)
    {
        match (character, key)
        {
            (keys::PASTE, _) => self.add(&clipboard().unwrap_or_default()),
            (_, keys::BACKSPACE) =>
            {
                self.m_link.pop();
            }
            (_, keys::ENTER) => self.submit(),
            _ => self.add(&character.to_string()),
        }
    }

    fn tick(&mut self) { self.m_ticks += 1; }
}

fn blankSlot(player: Player) -> Option<i32>
{
    (0..INVENTORY_SLOTS).find(|slot| player.slot(*slot).is_some_and(|stack| stack.item.is(BLANK)))
}

// the blank disc that shows the burn in its name
fn marked(player: Player) -> Option<i32>
{
    (0..INVENTORY_SLOTS).find(|slot| {
        let at: StackRef = StackRef::Inventory { player: player.id, slot: *slot };
        let blank: bool = player.slot(*slot).is_some_and(|stack| stack.item.is(BLANK));
        blank && stackComponent::<Option<i64>>(at, PROGRESS).is_some()
    })
}

fn mark(at: StackRef, seconds: i64)
{
    if let Err(error) = setStackComponent(at, PROGRESS, &Some(seconds))
    {
        warn(&format!("burn progress not shown: {error}"));
    }
}

// a component cannot be taken off a stack so a disc left marked goes back to a fresh blank
fn clear(player: Player)
{
    while let Some(slot) = marked(player)
    {
        if let Err(error) = player.setSlot(slot, Some(ItemStack::of(BLANK, 1)))
        {
            warn(&format!("burn mark not cleared: {error}"));
            return;
        }
    }
}

// the disc in hand when it is blank as the burn screen opens from it and otherwise the first blank
fn chosen(player: Player, slot: i32) -> StackRef
{
    if player.held().is_some_and(|stack| stack.item.is(BLANK))
    {
        StackRef::Held { player: player.id }
    }
    else
    {
        StackRef::Inventory { player: player.id, slot }
    }
}

// a player asked to burn a link, the server downloads it once nothing else is burning
fn requested(link: String, player: Player)
{
    let link: &str = link.trim();
    if link.is_empty() || link.len() > MAX_LINK
    {
        return;
    }

    let Some(slot) = blankSlot(player)
    else
    {
        player.chat(&translate("chat.discs.no_blank"));
        return;
    };

    if BURNING.get().is_some()
    {
        player.chat(&translate("chat.discs.busy"));
        return;
    }

    let limit: MediaLimit = MediaLimit {
        seconds: (Config.getInt(config::MINUTES) * SECONDS_PER_MINUTE) as i32,
        bytes: Config.getInt(config::MEGABYTES) * BYTES_PER_MEGABYTE,
    };

    clear(player);

    match importMedia(link, limit)
    {
        Ok(job) =>
        {
            BURNING.set(Some(Burn { m_job: job, m_player: player.id, m_ticks: 0 }));
            mark(chosen(player, slot), 0);
            player.chat(&translate("chat.discs.burning"));
        }
        Err(error) => player.chat(&format!("{} {error}", translate("chat.discs.failed"))),
    }
}

fn tick()
{
    let Some(mut burn) = BURNING.get()
    else
    {
        return;
    };

    let player: Player = Player { id: burn.m_player };
    match mediaStatus(burn.m_job)
    {
        MediaStatus::Running =>
        {
            burn.m_ticks += 1;
            BURNING.set(Some(burn));
            count(player, burn.m_ticks);
            return;
        }
        MediaStatus::Done(info) => finish(player, info),
        MediaStatus::Failed(reason) =>
        {
            clear(player);
            player.chat(&format!("{} {reason}", translate("chat.discs.failed")));
        }
        MediaStatus::Unknown => clear(player),
    }

    BURNING.set(None);
}

// the marked disc counts up once a second wherever the player moved it
fn count(player: Player, ticks: i64)
{
    if ticks % TICKS_PER_SECOND != 0
    {
        return;
    }

    if let Some(slot) = marked(player)
    {
        mark(StackRef::Inventory { player: player.id, slot }, ticks / TICKS_PER_SECOND);
    }
}

// the marked disc becomes the burned one or the first blank when the player let that one go
fn finish(player: Player, info: MediaInfo)
{
    let Some(slot) = marked(player).or_else(|| blankSlot(player))
    else
    {
        player.chat(&translate("chat.discs.no_blank"));
        return;
    };

    let burned: Burned = Burned { hash: info.hash, title: info.title, seconds: info.seconds };
    let title: String = burned.title.clone();
    let disc: ItemStack = ItemStack::of(BURNED, 1).withDamage(look(&burned.hash));
    let written: Result<()> = player
        .setSlot(slot, Some(disc))
        .and_then(|()| setStackComponent(StackRef::Inventory { player: player.id, slot }, SONG, &burned));

    match written
    {
        Ok(()) => player.chat(&format!("{} {title}", translate("chat.discs.burned"))),
        Err(error) => warn(&format!("burned disc not given: {error}")),
    }
}

// a burn that ended while its player was away left the disc marked
fn login(event: &mut Event)
{
    let Some(player) = event.player()
    else
    {
        return;
    };

    if event.world().is_some_and(World::isAuthority)
    {
        clear(player);
    }
}

fn started(message: Started, _player: Player)
{
    if let Err(error) = playSong(World { dimension: message.world }, message.pos, message.song)
    {
        warn(&format!("song did not start: {error}"));
    }
}

pub(crate) fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    ctx.config().options(vec![
        Setting::int(config::MINUTES, config::DEFAULT_MINUTES, 1..=config::MOST_MINUTES)
            .label("Longest Song (minutes)"),
        Setting::int(config::MEGABYTES, config::DEFAULT_MEGABYTES, 1..=config::MOST_MEGABYTES)
            .label("Largest Song (MB)"),
    ])?;

    // synced so a multiplayer client can name the disc by its song
    ctx.components().register(SONG, true)?;
    ctx.components().register(PROGRESS, true)?;

    ctx.items()
        .register(BLANK, ItemSpecBuilder::new().texture("discs:item/blank_disc").maxStack(1).behavior(BlankDisc))?;
    ctx.items().register(
        BURNED,
        ItemSpecBuilder::new().texture(BURNED_SPRITE).maxStack(1).tag(super::DISC_TAG).behavior(BurnedDisc),
    )?;

    ctx.recipes()
        .shaped(BLANK, ItemStack::of(BLANK, 1))
        .rows(&[" C ", "CFC", " C "])
        .key('C', "minecraft:coal")
        .key('F', "minecraft:flint")
        .build()?;
    // a burned disc of any look wipes back to blank
    ctx.recipes().shapeless(
        "wipe_disc",
        ItemStack::of(BLANK, 1),
        &[ItemStack::of(BURNED, 1).withDamage(ANY_DAMAGE)],
    )?;

    ctx.screens().register(SCREEN, ScreenBuilder::new("", layout::WIDTH, layout::HEIGHT), BurnScreen::default())?;
    ctx.channels().register::<String>(BURN, Direction::ToServer, requested)?;
    ctx.channels().register::<Started>(PLAY, Direction::ToClient, started)?;
    ctx.events().on::<TickPost>(Priority::Normal, |_| tick())?;
    ctx.events().on::<PlayerLogin>(Priority::Normal, login)
}
