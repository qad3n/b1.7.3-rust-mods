use b173_api::prelude::*;

pub(crate) struct Setup
{
    pub(crate) m_latency: i32,
    pub(crate) m_minReceived: i32,
    pub(crate) m_maxReceived: i32,
    pub(crate) m_minActivation: i32,
    pub(crate) m_maxStored: i32,
    pub(crate) m_loss: Option<(i32, i32)>,
}

impl Setup
{
    pub(crate) fn provider(&self) -> Provider
    {
        let provider: Provider = Provider::new(
            self.m_latency,
            self.m_minReceived,
            self.m_maxReceived,
            self.m_minActivation,
            self.m_maxStored,
        );
        match self.m_loss
        {
            Some((loss, regularity)) => provider.perdition(loss, regularity),
            None => provider,
        }
    }
}

// one minecraft joule is ten base units
pub(crate) const MJ: &str = "buildcraft:mj";
const MJ_NAME: &str = "mj";
const MJ_WORTH: i64 = 10;

pub(crate) const FRAMEWORK: &str = "power.framework";
pub(crate) const CONTINUOUS: &str = "current.continuous";
pub(crate) const PNEUMATIC: &str = "pneumatic";
pub(crate) const REDSTONE: &str = "redstone";

const DEFAULT_LOSS: i32 = 1;
const DEFAULT_LOSS_REGULARITY: i32 = 100;

pub(crate) fn kind() -> Identifier { Identifier::parse(MJ).expect("the mj kind is a valid identifier") }

pub(crate) fn redstone() -> bool { configValue(FRAMEWORK) == REDSTONE }

#[derive(Serialize, Deserialize, Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Tracker
{
    m_last: i64,
}

impl Tracker
{
    pub(crate) fn due(&mut self, now: i64, delay: i64) -> bool
    {
        if now < self.m_last
        {
            self.m_last = now;
            return false;
        }

        if self.m_last + delay > now
        {
            return false;
        }

        self.m_last = now;
        true
    }

    pub(crate) fn mark(&mut self, now: i64) { self.m_last = now; }
}

#[derive(Serialize, Deserialize, Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Provider
{
    pub(crate) m_latency: i32,
    pub(crate) m_minReceived: i32,
    pub(crate) m_maxReceived: i32,
    pub(crate) m_maxStored: i32,
    pub(crate) m_minActivation: i32,
    pub(crate) m_stored: i32,
    m_loss: i32,
    m_lossRegularity: i32,
    pub(crate) m_work: Tracker,
    m_lossTracker: Tracker,
    m_lastPower: bool,
    m_redstone: bool,
}

impl Provider
{
    pub(crate) fn new(latency: i32, minReceived: i32, maxReceived: i32, minActivation: i32, maxStored: i32) -> Self
    {
        let mut provider: Provider = Provider
        {
            m_loss: DEFAULT_LOSS,
            m_lossRegularity: DEFAULT_LOSS_REGULARITY,
            m_redstone: redstone(),
            ..Provider::default()
        };

        if provider.m_redstone
        {
            provider.m_loss = 0;
            provider.m_lossRegularity = 0;
        }

        provider.configure(latency, minReceived, maxReceived, minActivation, maxStored);
        provider
    }

    pub(crate) fn configure(
        &mut self,
        latency: i32,
        minReceived: i32,
        maxReceived: i32,
        minActivation: i32,
        maxStored: i32,
    )
    {
        self.m_latency = latency;
        self.m_minReceived = minReceived;
        self.m_maxReceived = maxReceived;
        self.m_maxStored = maxStored;
        self.m_minActivation = minActivation;

        if self.m_redstone
        {
            self.m_minActivation = 0;
            self.m_stored = 1;
        }
        else
        {
            self.m_latency = 0;
        }
    }

    // the redstone framework ignores perdition
    pub(crate) fn perdition(mut self, loss: i32, regularity: i32) -> Self
    {
        if !self.m_redstone
        {
            self.m_loss = loss;
            self.m_lossRegularity = regularity;
        }

        self
    }

    fn ready(&mut self, world: World, pos: BlockPos) -> bool
    {
        if !self.m_redstone
        {
            return true;
        }

        let powered: bool = world.isPowered(pos);
        if configValue(CONTINUOUS) == true.to_string()
        {
            return powered;
        }

        if powered == self.m_lastPower
        {
            return false;
        }

        self.m_lastPower = powered;
        powered
    }

    pub(crate) fn update(&mut self, world: World, pos: BlockPos) -> bool
    {
        if !self.ready(world, pos)
        {
            return false;
        }

        self.m_stored >= self.m_minActivation
            && (self.m_latency == 0 || self.m_work.due(world.time(), i64::from(self.m_latency)))
    }

    pub(crate) fn decay(&mut self, world: World)
    {
        if self.m_loss > 0 && self.m_lossTracker.due(world.time(), i64::from(self.m_lossRegularity))
        {
            self.m_stored = (self.m_stored - self.m_loss).max(0);
        }
    }

    pub(crate) fn useEnergy(&mut self, min: i32, max: i32, take: bool) -> i32
    {
        if self.m_redstone
        {
            return min;
        }

        if self.m_stored < min
        {
            return 0;
        }

        let used: i32 = self.m_stored.min(max);
        if take
        {
            self.m_stored -= used;
        }

        used
    }

    pub(crate) fn receive(&mut self, amount: i32) { self.m_stored = (self.m_stored + amount).min(self.m_maxStored); }

    pub(crate) fn demand(&self) -> Option<EnergyDemand>
    {
        if self.m_redstone
        {
            return None;
        }

        Some(EnergyDemand { kind: kind(), min: i64::from(self.m_minReceived), max: i64::from(self.m_maxReceived) })
    }

    pub(crate) fn take(&mut self, amount: i64, simulate: bool) -> i64
    {
        if self.m_redstone || amount <= 0
        {
            return 0;
        }

        let room: i64 = i64::from(self.m_maxStored) - i64::from(self.m_stored);
        let taken: i32 = amount.min(room).max(0) as i32;
        if !simulate
        {
            self.receive(taken);
        }

        i64::from(taken)
    }
}

pub(crate) fn register(ctx: &mut RegisterCtx) -> Result<()>
{
    ctx.energy().register(MJ_NAME, Energy::new("MJ", MJ_WORTH))?;
    Ok(())
}
